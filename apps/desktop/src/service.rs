//! The always-on part: a local DNS resolver that applies the blocklist, a
//! heartbeat that keeps the 7-day clocks honest, and a small control port
//! the `pity` command talks to.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use pity_core::dns::{self, Action};
use pity_core::state::write_atomic;
use pity_core::{Blocklist, State};

use crate::config::{Config, LIST_MIN_DOMAINS, LIST_URL};
use crate::upstream::{self, read_frame};

/// More lookups than this at once are dropped (the app simply retries),
/// so a flood can never exhaust memory or threads.
const MAX_IN_FLIGHT: usize = 512;
const HEARTBEAT: Duration = Duration::from_secs(60);
const LIST_REFRESH_SECS: u64 = 24 * 60 * 60;

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub struct Engine {
    cfg: Config,
    list: RwLock<Arc<Blocklist>>,
    state: Mutex<State>,
    in_flight: AtomicUsize,
}

impl Engine {
    pub fn start(cfg: Config) -> std::io::Result<Arc<Engine>> {
        std::fs::create_dir_all(&cfg.state_dir)?;
        let text = std::fs::read_to_string(cfg.state_file()).unwrap_or_default();
        let state = State::load(&text, now());
        let eng = Arc::new(Engine {
            cfg,
            list: RwLock::new(Arc::new(Blocklist::new())),
            state: Mutex::new(state),
            in_flight: AtomicUsize::new(0),
        });
        eng.rebuild();
        eng.save();
        Ok(eng)
    }

    /// Bind every socket first, so a failure is reported before we run.
    pub fn run(self: &Arc<Self>) -> std::io::Result<()> {
        let mut bound = 0;
        for addr in self.cfg.dns.clone() {
            match (UdpSocket::bind(addr), TcpListener::bind(addr)) {
                (Ok(u), Ok(t)) => {
                    bound += 1;
                    let (e1, e2) = (self.clone(), self.clone());
                    thread::spawn(move || e1.serve_udp(u));
                    thread::spawn(move || e2.serve_tcp(t));
                    eprintln!("pity: answering DNS on {addr}");
                }
                (Err(e), _) | (_, Err(e)) => eprintln!("pity: cannot listen on {addr}: {e}"),
            }
        }
        if bound == 0 {
            return Err(std::io::Error::other("no DNS address could be opened"));
        }
        let control = TcpListener::bind(self.cfg.control)?;
        let e = self.clone();
        thread::spawn(move || e.serve_control(control));
        let e = self.clone();
        thread::spawn(move || e.refresh_list_if_due());
        loop {
            thread::sleep(HEARTBEAT);
            self.heartbeat();
        }
    }

    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn may_remove(&self) -> bool {
        self.state.lock().unwrap().lock.may_remove()
    }

    fn heartbeat(&self) {
        let freed = self.state.lock().unwrap().tick(now());
        self.save();
        if freed {
            self.rebuild();
        }
        self.refresh_list_if_due();
    }

    fn save(&self) {
        let text = self.state.lock().unwrap().save();
        if let Err(e) = write_atomic(&self.cfg.state_file(), &text) {
            eprintln!("pity: cannot save state: {e}");
        }
    }

    /// Public list (downloaded copy if healthy, else the one shipped with
    /// the app) plus the household's own sites.
    fn rebuild(&self) {
        let mut list = [self.cfg.downloaded_list(), self.cfg.bundled_list.clone()]
            .iter()
            .filter_map(|p| std::fs::read_to_string(p).ok())
            .map(|t| Blocklist::from_text(&t))
            .find(|l| l.len() >= LIST_MIN_DOMAINS)
            .unwrap_or_default();
        self.state.lock().unwrap().custom.apply_to(&mut list);
        eprintln!("pity: {} names blocked", list.len());
        *self.list.write().unwrap() = Arc::new(list);
    }

    /// Fetch the newest public list once a day with the system's own curl
    /// (built into Windows 10+ and every desktop Linux). A list that looks
    /// wrong is thrown away; the old one keeps working.
    fn refresh_list_if_due(&self) {
        let path = self.cfg.downloaded_list();
        let age = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .map_or(u64::MAX, |d| d.as_secs());
        if age < LIST_REFRESH_SECS || std::env::var_os("PITY_NO_UPDATE").is_some() {
            return;
        }
        let tmp = path.with_extension("download");
        let ok = std::process::Command::new("curl")
            .args(["-fsSL", "--max-time", "120", "--max-filesize", "30000000", "-o"])
            .arg(&tmp)
            .arg(LIST_URL)
            .status()
            .is_ok_and(|s| s.success());
        let text = if ok { std::fs::read_to_string(&tmp).unwrap_or_default() } else { String::new() };
        let _ = std::fs::remove_file(&tmp);
        if Blocklist::from_text(&text).len() >= LIST_MIN_DOMAINS && write_atomic(&path, &text).is_ok() {
            self.rebuild();
        } else if let Ok(f) = std::fs::File::options().append(true).open(&path) {
            // Keep the old copy, try again tomorrow rather than every minute.
            let _ = f.set_modified(SystemTime::now());
        }
    }

    /// The answer for one query, or None to stay silent.
    /// If no resolver answers, say so at once ("server failure") rather
    /// than leave the app waiting for a timeout.
    pub fn answer(&self, query: &[u8], tcp: bool) -> Option<Vec<u8>> {
        self.resolve(query, tcp).or_else(|| dns::servfail(query))
    }

    fn resolve(&self, query: &[u8], tcp: bool) -> Option<Vec<u8>> {
        let list = self.list.read().unwrap().clone();
        match dns::handle(&list, query) {
            Action::Reply(r) => Some(r),
            Action::Drop => None,
            Action::Forward => upstream::ask(&self.cfg.upstream, query, tcp),
            Action::ResolveInstead(target) => {
                let q = dns::rewrite_query(query, target)?;
                let reply = upstream::ask(&self.cfg.upstream, &q, tcp)?;
                dns::answer_from(query, &reply)
            }
        }
    }

    fn try_enter(&self) -> bool {
        if self.in_flight.fetch_add(1, Ordering::AcqRel) >= MAX_IN_FLIGHT {
            self.in_flight.fetch_sub(1, Ordering::AcqRel);
            return false;
        }
        true
    }

    fn leave(&self) {
        self.in_flight.fetch_sub(1, Ordering::AcqRel);
    }

    fn serve_udp(self: Arc<Self>, sock: UdpSocket) {
        let mut buf = [0u8; 4096];
        loop {
            let Ok((n, from)) = sock.recv_from(&mut buf) else { continue };
            if !self.try_enter() {
                continue;
            }
            let (eng, query) = (self.clone(), buf[..n].to_vec());
            let Ok(sock) = sock.try_clone() else {
                self.leave();
                continue;
            };
            thread::spawn(move || {
                if let Some(reply) = eng.answer(&query, false) {
                    let _ = sock.send_to(&reply, from);
                }
                eng.leave();
            });
        }
    }

    fn serve_tcp(self: Arc<Self>, listener: TcpListener) {
        for conn in listener.incoming().flatten() {
            if !self.try_enter() {
                continue;
            }
            let eng = self.clone();
            thread::spawn(move || {
                let _ = eng.tcp_session(conn);
                eng.leave();
            });
        }
    }

    fn tcp_session(&self, mut conn: TcpStream) -> std::io::Result<()> {
        conn.set_read_timeout(Some(Duration::from_secs(10)))?;
        while let Some(query) = read_frame(&mut conn)? {
            let Some(reply) = self.answer(&query, true) else { return Ok(()) };
            let mut out = (reply.len() as u16).to_be_bytes().to_vec();
            out.extend_from_slice(&reply);
            conn.write_all(&out)?;
        }
        Ok(())
    }

    fn serve_control(self: Arc<Self>, listener: TcpListener) {
        for conn in listener.incoming().flatten() {
            let eng = self.clone();
            thread::spawn(move || {
                let _ = eng.control_session(conn);
            });
        }
    }

    fn control_session(&self, conn: TcpStream) -> std::io::Result<()> {
        conn.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut line = String::new();
        BufReader::new(conn.try_clone()?).take_line(&mut line)?;
        let reply = self.command(line.trim());
        (&conn).write_all(reply.as_bytes())
    }

    /// One command from the `pity` tool. Reply: first line ok, wait or err.
    pub fn command(&self, line: &str) -> String {
        let names = self.list.read().unwrap().len();
        let r = self.state.lock().unwrap().command(line, now(), names);
        if r.changed {
            self.save();
        }
        if r.list_changed {
            self.rebuild();
        }
        format!("{}\n{}", r.outcome.word(), r.text)
    }
}

/// Read one line, at most 64 KiB, so a bad client cannot exhaust memory.
trait TakeLine {
    fn take_line(&mut self, out: &mut String) -> std::io::Result<usize>;
}

impl<R: BufRead> TakeLine for R {
    fn take_line(&mut self, out: &mut String) -> std::io::Result<usize> {
        use std::io::Read;
        self.take(64 * 1024).read_line(out)
    }
}

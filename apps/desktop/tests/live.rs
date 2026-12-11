//! Runs the real `pity` service on spare ports against a fake upstream
//! resolver, then checks real DNS packets and the real command line.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output};
use std::thread;
use std::time::Duration;

use pity_core::dns::{query_for, TYPE_A};

const BIN: &str = env!("CARGO_BIN_EXE_pity");

/// Answers every A question with 1.2.3.4, and the SafeSearch name with
/// Google's real SafeSearch address, so we can tell the two apart.
fn fake_upstream() -> SocketAddr {
    let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = udp.local_addr().unwrap();
    let tcp = TcpListener::bind(addr).unwrap();
    thread::spawn(move || {
        let mut buf = [0u8; 512];
        while let Ok((n, from)) = udp.recv_from(&mut buf) {
            let _ = udp.send_to(&fake_answer(&buf[..n]), from);
        }
    });
    thread::spawn(move || {
        for mut c in tcp.incoming().flatten() {
            let mut len = [0u8; 2];
            if c.read_exact(&mut len).is_err() {
                continue;
            }
            let mut q = vec![0u8; u16::from_be_bytes(len) as usize];
            c.read_exact(&mut q).unwrap();
            let a = fake_answer(&q);
            let mut out = (a.len() as u16).to_be_bytes().to_vec();
            out.extend_from_slice(&a);
            let _ = c.write_all(&out);
        }
    });
    addr
}

fn fake_answer(q: &[u8]) -> Vec<u8> {
    let parsed = pity_core::dns::parse_query(q).unwrap();
    let ip = if parsed.name == "forcesafesearch.google.com" { [216, 239, 38, 120] } else { [1, 2, 3, 4] };
    let end = q.len(); // our test queries carry nothing after the question
    let mut a = q[..2].to_vec();
    a.extend_from_slice(&[0x81, 0x80, 0, 1, 0, 1, 0, 0, 0, 0]);
    a.extend_from_slice(&q[12..end]);
    a.extend_from_slice(&[0xC0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4]);
    a.extend_from_slice(&ip);
    a
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

struct Svc {
    child: Child,
    dns: SocketAddr,
    env: Vec<(String, String)>,
}

impl Drop for Svc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start(dir: &Path, upstream: SocketAddr, dns_port: u16, ctl_port: u16) -> Svc {
    let dns: SocketAddr = format!("127.0.0.1:{dns_port}").parse().unwrap();
    let env = vec![
        ("PITY_DNS_ADDR".into(), dns.to_string()),
        ("PITY_CONTROL_ADDR".into(), format!("127.0.0.1:{ctl_port}")),
        ("PITY_UPSTREAM".into(), upstream.to_string()),
        ("PITY_STATE_DIR".into(), dir.join("state").to_string_lossy().into_owned()),
        ("PITY_BUNDLED_LIST".into(), dir.join("list.txt").to_string_lossy().into_owned()),
        ("PITY_NO_UPDATE".into(), "1".into()),
    ];
    let mut child = Command::new(BIN).arg("serve").envs(env.iter().cloned()).spawn().unwrap();
    for _ in 0..100 {
        if TcpStream::connect(format!("127.0.0.1:{ctl_port}")).is_ok() {
            return Svc { child, dns, env };
        }
        thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("service did not start");
}

impl Svc {
    fn cli(&self, args: &[&str]) -> Output {
        Command::new(BIN).args(args).envs(self.env.iter().cloned()).output().unwrap()
    }

    /// The first answer's address (None if no answer), and the rcode.
    fn ask(&self, name: &str) -> (Option<[u8; 4]>, u8) {
        let s = UdpSocket::bind("127.0.0.1:0").unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        s.send_to(&query_for(0x4242, name, TYPE_A), self.dns).unwrap();
        let mut buf = [0u8; 512];
        let n = s.recv(&mut buf).unwrap();
        read_answer(&buf[..n])
    }

    fn ask_tcp(&self, name: &str) -> (Option<[u8; 4]>, u8) {
        let mut s = TcpStream::connect(self.dns).unwrap();
        let q = query_for(7, name, TYPE_A);
        let mut out = (q.len() as u16).to_be_bytes().to_vec();
        out.extend_from_slice(&q);
        s.write_all(&out).unwrap();
        let mut len = [0u8; 2];
        s.read_exact(&mut len).unwrap();
        let mut r = vec![0u8; u16::from_be_bytes(len) as usize];
        s.read_exact(&mut r).unwrap();
        read_answer(&r)
    }
}

fn read_answer(r: &[u8]) -> (Option<[u8; 4]>, u8) {
    let rcode = r[3] & 0x0F;
    let an = u16::from_be_bytes([r[6], r[7]]);
    if an == 0 {
        return (None, rcode);
    }
    // Our replies and the fake's: one question, then the first answer ends in 4 address bytes.
    let a: [u8; 4] = r[r.len() - 4..].try_into().unwrap();
    let owner_ptr = &r[r.len() - 16..r.len() - 14];
    assert_eq!(owner_ptr, &[0xC0, 12], "answer must be owned by the asked name");
    (Some(a), rcode)
}

fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pity-live-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    // A list big enough to be accepted (the service ignores suspiciously small lists).
    let mut list = String::from("0.0.0.0 badsite.test\n");
    for i in 0..20_000 {
        list.push_str(&format!("0.0.0.0 filler{i}.test\n"));
    }
    std::fs::write(d.join("list.txt"), list).unwrap();
    d
}

#[test]
fn filters_real_packets_and_keeps_the_promise() {
    let dir = temp_dir("main");
    let up = fake_upstream();
    let (dns_port, ctl_port) = (free_port(), free_port());
    let svc = start(&dir, up, dns_port, ctl_port);

    // Allowed names reach the real resolver.
    assert_eq!(svc.ask("example.com"), (Some([1, 2, 3, 4]), 0));
    // Listed names and every subdomain get 0.0.0.0, over UDP and TCP.
    assert_eq!(svc.ask("badsite.test"), (Some([0, 0, 0, 0]), 0));
    assert_eq!(svc.ask("cdn.www.badsite.test"), (Some([0, 0, 0, 0]), 0));
    assert_eq!(svc.ask_tcp("badsite.test"), (Some([0, 0, 0, 0]), 0));
    assert_eq!(svc.ask_tcp("example.com"), (Some([1, 2, 3, 4]), 0));
    // Search engines are answered with their SafeSearch address.
    assert_eq!(svc.ask("www.google.com"), (Some([216, 239, 38, 120]), 0));
    // Firefox's canary says "no such name", so Firefox keeps using us.
    assert_eq!(svc.ask("use-application-dns.net"), (None, 3));

    // Adding sites by hand is instant, for every app.
    let out = svc.cli(&["add", "https://www.mysite.example/page,", "other.example", "nonsense!!"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("mysite.example") && text.contains("nonsense!!"), "{text}");
    assert_eq!(svc.ask("mysite.example"), (Some([0, 0, 0, 0]), 0));
    assert_eq!(svc.ask("img.other.example"), (Some([0, 0, 0, 0]), 0));

    // Unblocking one of your own sites waits 7 days; it stays blocked now.
    let out = svc.cli(&["unblock", "mysite.example"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("7 more days"));
    assert_eq!(svc.ask("mysite.example"), (Some([0, 0, 0, 0]), 0));

    // An uninstall attempt is refused with the day's words, and starts the wait.
    let out = svc.cli(&["may-remove"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("Day 0 of 7") && text.contains("Breathe"), "{text}");
    let status = String::from_utf8_lossy(&svc.cli(&["status"]).stdout).to_string();
    assert!(status.contains("Waiting: day 0 of 7"), "{status}");

    // Staying clears it.
    assert!(svc.cli(&["stay"]).status.success());
    let status = String::from_utf8_lossy(&svc.cli(&["status"]).stdout).to_string();
    assert!(status.contains("Guarding"), "{status}");

    // Restart: everything was saved.
    drop(svc);
    let svc = start(&dir, up, dns_port, ctl_port);
    assert_eq!(svc.ask("other.example"), (Some([0, 0, 0, 0]), 0));
    let list = String::from_utf8_lossy(&svc.cli(&["list"]).stdout).to_string();
    assert!(list.contains("mysite.example\tunblocks in 7 day(s)"), "{list}");
    drop(svc);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn uninstall_stays_locked_when_the_service_is_down() {
    let dir = temp_dir("down");
    let out = Command::new(BIN)
        .arg("may-remove")
        .env("PITY_CONTROL_ADDR", format!("127.0.0.1:{}", free_port()))
        .env("PITY_STATE_DIR", dir.join("missing"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("not running") && !text.contains("start now"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unknown_words_show_help() {
    let out = Command::new(BIN).arg("frobnicate").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stdout).contains("pity add"));
}

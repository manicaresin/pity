//! `pity`: one small program that is both the background service and the
//! command people type.
//!
//!   pity add <sites>     block more sites for every user (instant)
//!   pity list            your own sites and their state
//!   pity unblock <site>  start the 7-day wait for one of your sites
//!   pity keep <site>     cancel that wait
//!   pity remove          ask to remove Pitypleasure (starts the 7-day wait)
//!   pity stay            stay protected and clear the wait
//!   pity status          what is happening now
//!   pity may-remove      used by the uninstaller; exit code 0 only after 7 days
//!   pity serve           run the service in the foreground (systemd, tests)

mod config;
mod service;
mod upstream;
#[cfg(windows)]
mod winsvc;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::ExitCode;
use std::time::Duration;

use config::Config;
use pity_core::State;

const HELP: &str = "Pitypleasure: blocks adult sites for every user and every app on this computer.

  pity add <sites>     block more sites for everyone (instant)
  pity list            show your own sites
  pity unblock <site>  unblock one of your sites after a 7-day wait
  pity keep <site>     cancel that wait
  pity remove          ask to remove Pitypleasure (starts a 7-day wait)
  pity stay            stay protected and clear the wait
  pity status          show what is happening now
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    let rest = args.get(1..).unwrap_or_default().join(" ");
    match cmd {
        "serve" => serve(),
        #[cfg(windows)]
        "service" => winsvc::run(),
        "may-remove" => may_remove(),
        "version" | "--version" | "-V" => {
            println!("pity {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "status" | "list" | "remove" | "stay" => send(cmd),
        "add" | "unblock" | "keep" if !rest.trim().is_empty() => send(&format!("{cmd} {rest}")),
        _ => {
            print!("{HELP}");
            if cmd == "help" || cmd == "--help" || cmd == "-h" {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
    }
}

fn serve() -> ExitCode {
    let eng = match service::Engine::start(Config::load()) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("pity: cannot start: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = eng.run() {
        eprintln!("pity: {e}");
    }
    ExitCode::FAILURE
}

/// Talk to the running service. Prints the reply; exit 0 for ok, 1 otherwise.
fn send(line: &str) -> ExitCode {
    match request(line) {
        Some(reply) => {
            let (head, body) = reply.split_once('\n').unwrap_or((&reply, ""));
            print!("{body}");
            print!("{}", hint(line, head));
            if head == "ok" {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        None => {
            eprintln!("The Pitypleasure service is not answering. It restarts by itself; try again in a moment.");
            ExitCode::FAILURE
        }
    }
}

fn request(line: &str) -> Option<String> {
    let addr = Config::load().control;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(2)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    s.write_all(format!("{line}\n").as_bytes()).ok()?;
    let mut reply = String::new();
    s.read_to_string(&mut reply).ok()?;
    (!reply.is_empty()).then_some(reply)
}

/// What to type next, for the command line only (the apps show buttons).
fn hint(line: &str, head: &str) -> String {
    let (cmd, arg) = line.split_once(' ').unwrap_or((line, ""));
    match (cmd, head) {
        ("remove", "wait") => "To stay protected and clear the wait: pity stay\n".into(),
        ("unblock", "wait") => format!("Changed your mind? pity keep {}\n", arg.trim()),
        _ => String::new(),
    }
}

/// The uninstallers call this. Each attempt counts as asking to remove, so
/// the 7-day wait starts on the first try and the words of the day are shown.
/// If the service is down, the saved state decides: damage never unlocks.
fn may_remove() -> ExitCode {
    if let Some(reply) = request("uninstall-attempt") {
        let (head, body) = reply.split_once('\n').unwrap_or((&reply, ""));
        print!("{body}");
        print!("{}", hint("remove", head));
        return if head == "ok" { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }
    let cfg = Config::load();
    let text = std::fs::read_to_string(cfg.state_file()).unwrap_or_default();
    let st = State::load(&text, service::now());
    if st.lock.may_remove() {
        println!("{}", pity_core::solace::for_day(7));
        ExitCode::SUCCESS
    } else if st.lock.phase == pity_core::Phase::Guarding {
        println!("The Pitypleasure service is not running right now, so the 7-day wait could not start.");
        println!("It restarts by itself. Please try again in a minute.");
        ExitCode::FAILURE
    } else {
        print!("{}{}", st.waiting_words(), hint("remove", "wait"));
        ExitCode::FAILURE
    }
}

//! Everything Pitypleasure remembers on a device, in one small text file:
//! the 7-day removal lock and the household's own blocked sites.
//! Every app (desktop service, Android, Apple) reads and writes this format.

use crate::custom::{parse_sites, CustomList};
use crate::lock::{Lock, Phase};
use crate::solace;

#[derive(Debug, PartialEq, Eq)]
pub struct State {
    pub lock: Lock,
    pub custom: CustomList,
}

impl State {
    pub fn new(now: u64) -> Self {
        Self { lock: Lock::new(now), custom: CustomList::new() }
    }

    /// First line: the lock. Then one line per custom site.
    pub fn save(&self) -> String {
        format!("{}\n{}", self.lock.save(), self.custom.save())
    }

    /// A missing or damaged file loads as "guarding, nothing custom":
    /// damage can never unlock removal.
    pub fn load(text: &str, now: u64) -> Self {
        let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
        Self { lock: Lock::load(first, now), custom: CustomList::load(rest, now) }
    }

    /// Heartbeat: advances both clocks. Returns true if a custom site was
    /// released, so the caller rebuilds its blocklist.
    pub fn tick(&mut self, now: u64) -> bool {
        self.lock.tick(now);
        !self.custom.tick(now).is_empty()
    }
}

/// How a command ended: done, refused for now (the 7-day wait), or not understood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Ok,
    Wait,
    Err,
}

impl Outcome {
    pub fn word(self) -> &'static str {
        match self {
            Outcome::Ok => "ok",
            Outcome::Wait => "wait",
            Outcome::Err => "err",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    pub outcome: Outcome,
    /// Words for the person, the same on every platform.
    pub text: String,
    /// True when the caller must rebuild its blocklist.
    pub list_changed: bool,
    /// True when the caller must save the state.
    pub changed: bool,
}

fn reply(outcome: Outcome, text: String) -> Reply {
    Reply { outcome, text, list_changed: false, changed: true }
}

impl State {
    /// One command, the same language on every platform:
    /// `status`, `list`, `add <sites>`, `unblock <site>`, `keep <site>`,
    /// `remove` (or `uninstall-attempt`), `stay`, `tick`.
    /// `names` is the size of the live blocklist, shown by `status`.
    pub fn command(&mut self, line: &str, now: u64, names: usize) -> Reply {
        let (cmd, arg) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        let freed = self.tick(now);
        let first_site = || parse_sites(arg).sites.into_iter().next().unwrap_or_default();
        let mut r = match cmd {
            "tick" => Reply { outcome: Outcome::Ok, text: String::new(), list_changed: false, changed: true },
            "status" => reply(Outcome::Ok, self.describe(names)),
            "list" => {
                let mut out = String::new();
                for (d, days) in self.custom.entries() {
                    match days {
                        None => out.push_str(&format!("{d}\tblocked\n")),
                        Some(n) => out.push_str(&format!("{d}\tunblocks in {n} day(s)\n")),
                    }
                }
                reply(Outcome::Ok, out)
            }
            "add" => {
                let parsed = self.custom.add(arg);
                let mut text = format!("Blocked for every user: {}\n", join(&parsed.sites));
                if !parsed.rejected.is_empty() {
                    text.push_str(&format!("Not web addresses, skipped: {}\n", join(&parsed.rejected)));
                }
                let outcome = if parsed.sites.is_empty() { Outcome::Err } else { Outcome::Ok };
                Reply { outcome, text, list_changed: !parsed.sites.is_empty(), changed: true }
            }
            "unblock" => {
                let d = first_site();
                if self.custom.request_unblock(&d, now) {
                    reply(Outcome::Wait, format!("{d} stays blocked for 7 more days, then it opens by itself.\n"))
                } else {
                    reply(
                        Outcome::Err,
                        format!(
                            "{d} is not on your own list. Sites from the public list cannot be unblocked one by one.\n"
                        ),
                    )
                }
            }
            "keep" => {
                let d = first_site();
                self.custom.keep(&d);
                reply(Outcome::Ok, format!("{d} stays blocked. Good choice.\n"))
            }
            "remove" | "uninstall-attempt" => {
                self.lock.request_removal(now);
                if self.lock.may_remove() {
                    reply(Outcome::Ok, format!("{}\n", solace::for_day(7)))
                } else {
                    reply(Outcome::Wait, self.waiting_words())
                }
            }
            "stay" => {
                self.lock.stay(now);
                reply(Outcome::Ok, "Thank you for staying. The wait is cleared, and I'm still here, quietly.\n".into())
            }
            _ => {
                Reply { outcome: Outcome::Err, text: "Unknown command.\n".into(), list_changed: false, changed: false }
            }
        };
        r.list_changed |= freed;
        r
    }

    /// The words of the day while removal is waiting.
    pub fn waiting_words(&self) -> String {
        let days = self.lock.days_waited();
        let hours = self.lock.seconds_left().div_ceil(3600);
        format!(
            "Day {days} of 7. {}\n\nRemoval unlocks in about {hours} hour(s) of this device being on.\n",
            solace::for_day(days)
        )
    }

    pub fn describe(&self, names: usize) -> String {
        let phase = match self.lock.phase {
            Phase::Guarding => "Guarding. Removal has not been requested.".to_string(),
            Phase::Waiting { .. } => format!("Waiting: day {} of 7 before removal unlocks.", self.lock.days_waited()),
            Phase::Released => "Seven days passed. Removal is unlocked.".to_string(),
        };
        format!("Pitypleasure is on.\n{phase}\nNames blocked: {names}\nYour own sites: {}\n", self.custom.len())
    }
}

fn join(v: &[String]) -> String {
    if v.is_empty() {
        "(nothing)".into()
    } else {
        v.join(", ")
    }
}

/// Save atomically: write a temporary file, then rename over the old one,
/// so a crash or power cut mid-write never leaves a half-written state.
pub fn write_atomic(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lock::DAY_SECS;

    #[test]
    fn commands_keep_the_promise() {
        let t = 1_800_000_000;
        let mut s = State::new(t);
        let r = s.command("add https://www.a-example.com/x, nope!!", t, 0);
        assert_eq!((r.outcome, r.list_changed), (Outcome::Ok, true));
        assert!(r.text.contains("a-example.com") && r.text.contains("nope!!"));
        assert_eq!(s.command("add !!", t, 0).outcome, Outcome::Err);
        assert_eq!(s.command("unblock a-example.com", t, 0).outcome, Outcome::Wait);
        assert_eq!(s.command("unblock other.com", t, 0).outcome, Outcome::Err);
        let r = s.command("remove", t, 0);
        assert_eq!(r.outcome, Outcome::Wait);
        assert!(r.text.starts_with("Day 0 of 7"));
        // Heartbeats every 8 hours for 7 days: removal and the unblock both complete.
        let mut now = t;
        while now < t + 7 * DAY_SECS {
            now += 8 * 3600;
            s.command("tick", now, 0);
        }
        assert!(s.lock.may_remove());
        assert!(s.command("list", now, 0).text.is_empty(), "the site was released");
        assert_eq!(s.command("uninstall-attempt", now, 0).outcome, Outcome::Ok);
        s.command("stay", now, 0);
        assert!(s.command("status", now, 5).text.contains("Guarding"));
        assert_eq!(s.command("bogus", now, 0).outcome, Outcome::Err);
    }

    #[test]
    fn roundtrip_and_fail_safe() {
        let t = 1_800_000_000;
        let mut s = State::new(t);
        s.lock.request_removal(t);
        s.custom.add("a-example.com b-example.com");
        s.custom.request_unblock("b-example.com", t);
        s.tick(t + 3600);
        assert_eq!(State::load(&s.save(), t), s);
        let broken = State::load("garbage\nc-example.com\n", t);
        assert_eq!(broken.lock.phase, Phase::Guarding);
        assert_eq!(broken.custom.len(), 1);
        assert_eq!(State::load("", t).lock.phase, Phase::Guarding);
    }

    #[test]
    fn atomic_write_replaces_file() {
        let dir = std::env::temp_dir().join(format!("pity-state-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("state.txt");
        write_atomic(&p, "one").unwrap();
        write_atomic(&p, "two").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "two");
        assert!(!p.with_extension("tmp").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}

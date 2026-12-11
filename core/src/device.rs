//! The engine as the phone apps use it: everything kept in one folder
//! (`state.txt` and `blocklist.txt`), opened once, then asked about names
//! and given commands. Android and iPhone/iPad wrap this in a few lines.

use std::path::{Path, PathBuf};

use crate::blocklist::{Blocklist, Verdict};
use crate::state::{write_atomic, Reply, State};

/// A downloaded list smaller than this is treated as broken and ignored.
pub const LIST_MIN_DOMAINS: usize = 20_000;

pub struct Device {
    dir: PathBuf,
    list: Blocklist,
    pub state: State,
}

impl Device {
    /// Open the folder. Missing or damaged files load safely: protection on.
    pub fn open(dir: &Path, now: u64) -> Self {
        let text = std::fs::read_to_string(dir.join("state.txt")).unwrap_or_default();
        let mut d = Device { dir: dir.to_path_buf(), list: Blocklist::new(), state: State::load(&text, now) };
        d.rebuild();
        d
    }

    pub fn rebuild(&mut self) {
        let text = std::fs::read_to_string(self.dir.join("blocklist.txt")).unwrap_or_default();
        let mut list = Blocklist::from_text(&text);
        self.state.custom.apply_to(&mut list);
        self.list = list;
    }

    pub fn list(&self) -> &Blocklist {
        &self.list
    }

    pub fn decide(&self, host: &str) -> Verdict {
        self.list.decide(host)
    }

    pub fn save(&self) -> std::io::Result<()> {
        write_atomic(&self.dir.join("state.txt"), &self.state.save())
    }

    /// Same command language as the desktop `pity` tool; saves and rebuilds as needed.
    pub fn command(&mut self, line: &str, now: u64) -> Reply {
        let r = self.state.command(line, now, self.list.len());
        if r.changed {
            let _ = self.save();
        }
        if r.list_changed {
            self.rebuild();
        }
        r
    }

    /// A freshly downloaded public list. Kept only if it looks healthy.
    pub fn accept_list(&mut self, text: &str) -> bool {
        if Blocklist::from_text(text).len() < LIST_MIN_DOMAINS {
            return false;
        }
        if write_atomic(&self.dir.join("blocklist.txt"), text).is_err() {
            return false;
        }
        self.rebuild();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_survives_reopen_and_rejects_tiny_lists() {
        let dir = std::env::temp_dir().join(format!("pity-device-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let t = 1_800_000_000;
        let mut d = Device::open(&dir, t);
        assert_eq!(d.decide("site-a.example"), Verdict::Allow);
        assert!(!d.accept_list("0.0.0.0 tiny.example\n"));
        let big: String = (0..LIST_MIN_DOMAINS).map(|i| format!("0.0.0.0 x{i}.example\n")).collect();
        assert!(d.accept_list(&big));
        d.command("add site-a.example", t);
        d.command("remove", t);
        let d = Device::open(&dir, t + 60);
        assert_eq!(d.decide("www.site-a.example"), Verdict::Block);
        assert_eq!(d.decide("x7.example"), Verdict::Block);
        assert!(d.state.lock.days_waited() == 0 && !d.state.lock.may_remove());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

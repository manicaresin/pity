//! Sites the household adds by hand, on top of the public lists.
//!
//! The list lives in one system-wide file (owned by the protected service,
//! e.g. C:\ProgramData, /Library/Application Support, /var/lib), so every
//! user account on the device is covered, including accounts made later.
//! Because blocking happens at the name lookup, it applies to every browser
//! and every app alike.
//!
//! Adding is instant. Unblocking follows the same 7-day promise as removing
//! the app, otherwise "unblock this one site" would be an easy back door.

use std::collections::BTreeMap;

use crate::blocklist::{normalize, Blocklist};
use crate::lock::Lock;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    /// Clean domains, in the order typed, without duplicates.
    pub sites: Vec<String>,
    /// Pieces that are not web addresses, shown back to the person.
    pub rejected: Vec<String>,
}

/// Accepts one or many entries separated by spaces, commas, semicolons or
/// new lines. Each may be a full link (`https://www.site.com/page?x=1`),
/// a bare domain, or a wildcard (`*.site.com`). `www.` is dropped so the
/// whole site is blocked, not just its front door.
pub fn parse_sites(input: &str) -> Parsed {
    let mut out = Parsed::default();
    for piece in input.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        if piece.is_empty() {
            continue;
        }
        match to_domain(piece) {
            Some(d) if !out.sites.contains(&d) => out.sites.push(d),
            Some(_) => {}
            None => out.rejected.push(piece.to_string()),
        }
    }
    out
}

fn to_domain(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    if let Some(i) = s.find("://") {
        s = &s[i + 3..];
    }
    s = s.split(['/', '?', '#']).next()?;
    if let Some(i) = s.rfind('@') {
        s = &s[i + 1..];
    }
    s = s.split(':').next()?;
    s = s.trim_start_matches("*.");
    let d = normalize(s)?;
    let d = d.strip_prefix("www.").map(str::to_string).unwrap_or(d);
    let all_numeric = d.split('.').all(|l| l.bytes().all(|b| b.is_ascii_digit()));
    (d.contains('.') && !all_numeric).then_some(d)
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CustomList {
    /// Domain → None while blocked, Some(lock) while an unblock is waiting.
    sites: BTreeMap<String, Option<Lock>>,
}

impl CustomList {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add whatever the person typed. Re-adding a site that was waiting to
    /// be unblocked cancels that wait. Returns what was understood.
    pub fn add(&mut self, input: &str) -> Parsed {
        let parsed = parse_sites(input);
        for d in &parsed.sites {
            self.sites.insert(d.clone(), None);
        }
        parsed
    }

    /// Start the 7-day wait for one site. The site stays blocked meanwhile.
    pub fn request_unblock(&mut self, domain: &str, now: u64) -> bool {
        match self.sites.get_mut(domain) {
            Some(slot @ None) => {
                let mut lock = Lock::new(now);
                lock.request_removal(now);
                *slot = Some(lock);
                true
            }
            Some(Some(_)) => true,
            None => false,
        }
    }

    /// The person changed their mind: keep it blocked, clear the wait.
    pub fn keep(&mut self, domain: &str) {
        if let Some(slot) = self.sites.get_mut(domain) {
            *slot = None;
        }
    }

    /// Service heartbeat. Returns the sites whose 7 days are complete;
    /// they leave the list and the caller rebuilds its Blocklist.
    pub fn tick(&mut self, now: u64) -> Vec<String> {
        let mut freed = Vec::new();
        for (d, slot) in self.sites.iter_mut() {
            if let Some(lock) = slot {
                lock.tick(now);
                if lock.may_remove() {
                    freed.push(d.clone());
                }
            }
        }
        for d in &freed {
            self.sites.remove(d);
        }
        freed
    }

    /// Every site is blocked until its wait is over, waiting ones included.
    pub fn apply_to(&self, list: &mut Blocklist) {
        for d in self.sites.keys() {
            list.insert(d);
        }
    }

    /// (domain, days left before unblock; None if simply blocked)
    pub fn entries(&self) -> impl Iterator<Item = (&str, Option<u64>)> {
        self.sites
            .iter()
            .map(|(d, s)| (d.as_str(), s.as_ref().map(|l| l.seconds_left().div_ceil(crate::lock::DAY_SECS))))
    }

    pub fn len(&self) -> usize {
        self.sites.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sites.is_empty()
    }

    /// One line per site: `domain` or `domain<TAB>lock-state`.
    pub fn save(&self) -> String {
        self.sites
            .iter()
            .map(|(d, s)| match s {
                None => format!("{d}\n"),
                Some(l) => format!("{d}\t{}\n", l.save()),
            })
            .collect()
    }

    /// Unreadable lines are kept as plain blocks: damage never unblocks.
    pub fn load(text: &str, now: u64) -> Self {
        let mut list = Self::new();
        for line in text.lines() {
            let (d, lock) = match line.split_once('\t') {
                Some((d, l)) => (d, Some(Lock::load(l, now))),
                None => (line, None),
            };
            if let Some(d) = to_domain(d) {
                let lock = lock.filter(|l| !matches!(l.phase, crate::lock::Phase::Guarding));
                list.sites.insert(d, lock);
            }
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lock::{COOLDOWN_SECS, DAY_SECS};
    const T0: u64 = 1_800_000_000;

    #[test]
    fn understands_links_lists_and_wildcards() {
        let p = parse_sites(
            "https://www.Site-One.com/watch?v=1, site-two.net\n*.three.org; \
             http://user@four.io:8080/x  site-two.net  nonsense  192.168.1.1",
        );
        assert_eq!(p.sites, ["site-one.com", "site-two.net", "three.org", "four.io"]);
        assert_eq!(p.rejected, ["nonsense", "192.168.1.1"]);
    }

    #[test]
    fn added_sites_block_subdomains_for_everyone() {
        let mut c = CustomList::new();
        c.add("forum-example.com");
        let mut b = Blocklist::new();
        c.apply_to(&mut b);
        assert!(b.contains("www.forum-example.com"));
        assert!(b.contains("img.cdn.forum-example.com"));
    }

    #[test]
    fn unblocking_waits_seven_days_and_readding_cancels() {
        let mut c = CustomList::new();
        c.add("a-example.com b-example.com");
        assert!(c.request_unblock("a-example.com", T0));
        assert!(!c.request_unblock("not-listed.com", T0));
        let mut t = T0;
        while t < T0 + COOLDOWN_SECS - DAY_SECS {
            t += 3600;
            assert!(c.tick(t).is_empty(), "nothing frees before day 7");
        }
        assert_eq!(c.entries().find(|e| e.0 == "a-example.com").unwrap().1, Some(1));
        let mut b = Blocklist::new();
        c.apply_to(&mut b);
        assert!(b.contains("a-example.com"), "still blocked while waiting");
        c.add("a-example.com"); // changed their mind
        assert_eq!(c.entries().find(|e| e.0 == "a-example.com").unwrap().1, None);
        c.request_unblock("b-example.com", t);
        let mut freed = vec![];
        while freed.is_empty() {
            t += 3600;
            freed = c.tick(t);
        }
        assert_eq!(freed, ["b-example.com"]);
        assert_eq!(c.len(), 1);
    }

    #[test]
    fn save_load_roundtrip_and_damage_keeps_blocking() {
        let mut c = CustomList::new();
        c.add("a-example.com b-example.com");
        c.request_unblock("b-example.com", T0);
        c.tick(T0 + 3600);
        assert_eq!(CustomList::load(&c.save(), T0), c);
        let d = CustomList::load("c-example.com\tgarbage\n", T0);
        assert_eq!(d.entries().next(), Some(("c-example.com", None)));
    }
}

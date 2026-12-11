//! Which names to block, rewrite to SafeSearch, or answer "does not exist".
//!
//! Matching is by domain suffix: blocking `example.com` also blocks
//! `www.example.com` and `cdn.video.example.com`. A lookup walks at most
//! one hash probe per label, so cost does not grow with list size.

use std::collections::HashSet;

/// What the resolver should do with a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Resolve normally.
    Allow,
    /// Answer with an unroutable address (0.0.0.0 / ::).
    Block,
    /// Resolve this other name instead (SafeSearch endpoints).
    Rewrite(&'static str),
    /// Answer "no such domain". Used for the Firefox DoH canary,
    /// which tells Firefox to keep using the system resolver.
    NxDomain,
}

/// Public DNS-over-HTTPS resolvers. If a browser talks to these directly,
/// it skips our filter, so their names are blocked.
const DOH_RESOLVERS: &[&str] = &[
    "dns.google",
    "dns.google.com",
    "cloudflare-dns.com",
    "mozilla.cloudflare-dns.com",
    "one.one.one.one",
    "dns.quad9.net",
    "doh.opendns.com",
    "dns.nextdns.io",
    "doh.cleanbrowsing.org",
    "dns.adguard-dns.com",
];

/// "No such name" for these turns encrypted bypasses off, as their makers document:
/// Mozilla's canary turns Firefox's DoH off; Apple's mask names turn iCloud
/// Private Relay off (Safari would otherwise skip the filter).
const NXDOMAIN_NAMES: &[&str] = &["use-application-dns.net", "mask.icloud.com", "mask-h2.icloud.com"];

pub struct Blocklist {
    domains: HashSet<String>,
}

impl Blocklist {
    pub fn new() -> Self {
        Self { domains: HashSet::new() }
    }

    /// Accepts hosts-file lines (`0.0.0.0 example.com`), plain domain
    /// lines (`example.com`), and adblock-style lines (`||example.com^`).
    /// Comments (`#`, `!`) and junk lines are skipped.
    pub fn from_text(text: &str) -> Self {
        let mut list = Self::new();
        list.extend_from_text(text);
        list
    }

    pub fn extend_from_text(&mut self, text: &str) {
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() || line.starts_with('!') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let first = parts.next().unwrap_or("");
            let raw = match parts.next() {
                Some(second) => second, // hosts format: IP then name
                None => first,
            };
            let raw = raw.trim_start_matches("||").trim_end_matches('^');
            if let Some(name) = normalize(raw) {
                if name != "localhost" && name.contains('.') {
                    self.domains.insert(name);
                }
            }
        }
    }

    pub fn insert(&mut self, domain: &str) {
        if let Some(d) = normalize(domain) {
            self.domains.insert(d);
        }
    }

    pub fn len(&self) -> usize {
        self.domains.len()
    }

    pub fn is_empty(&self) -> bool {
        self.domains.is_empty()
    }

    /// True if the name or any parent domain is on the list.
    pub fn contains(&self, host: &str) -> bool {
        let Some(host) = normalize(host) else { return false };
        let mut rest = host.as_str();
        loop {
            if self.domains.contains(rest) {
                return true;
            }
            match rest.find('.') {
                Some(i) => rest = &rest[i + 1..],
                None => return false,
            }
        }
    }

    /// The full decision for one DNS name, in priority order.
    pub fn decide(&self, host: &str) -> Verdict {
        let Some(h) = normalize(host) else { return Verdict::Allow };
        if NXDOMAIN_NAMES.contains(&h.as_str()) {
            return Verdict::NxDomain;
        }
        if DOH_RESOLVERS.contains(&h.as_str()) {
            return Verdict::Block;
        }
        if let Some(target) = safe_search(&h) {
            return Verdict::Rewrite(target);
        }
        if self.contains(&h) {
            return Verdict::Block;
        }
        Verdict::Allow
    }
}

impl Default for Blocklist {
    fn default() -> Self {
        Self::new()
    }
}

/// Lowercase, drop a trailing dot, reject anything that is not a DNS name.
pub(crate) fn normalize(s: &str) -> Option<String> {
    let s = s.trim().trim_end_matches('.').to_ascii_lowercase();
    if s.is_empty() || s.len() > 253 {
        return None;
    }
    let ok = s.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    });
    ok.then_some(s)
}

/// Search engines publish names that force SafeSearch for every query
/// sent through them. Pointing their main hosts at these names is the
/// method the engines themselves document for schools and families.
fn safe_search(h: &str) -> Option<&'static str> {
    match h {
        "www.bing.com" | "bing.com" => Some("strict.bing.com"),
        "duckduckgo.com" | "www.duckduckgo.com" => Some("safe.duckduckgo.com"),
        "www.youtube.com"
        | "youtube.com"
        | "m.youtube.com"
        | "youtubei.googleapis.com"
        | "youtube.googleapis.com"
        | "www.youtube-nocookie.com" => Some("restrict.youtube.com"),
        _ if is_google_search(h) => Some("forcesafesearch.google.com"),
        _ => None,
    }
}

/// `google.com`, `www.google.com`, `www.google.co.uk`, `google.de`, ...
fn is_google_search(h: &str) -> bool {
    let h = h.strip_prefix("www.").unwrap_or(h);
    let Some(tld) = h.strip_prefix("google.") else { return false };
    // Country forms: com, de, co.uk, com.au. Not subdomains like mail.google.com.
    !tld.is_empty() && tld.split('.').count() <= 2 && tld.split('.').all(|p| p.len() <= 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> Blocklist {
        Blocklist::from_text(
            "# sample\n0.0.0.0 adult-example.com\n127.0.0.1 www.nsfw-example.net # trailing\n\
             ||tube-example.org^\nplain-example.xxx\n0.0.0.0 localhost\n! adblock comment\n",
        )
    }

    #[test]
    fn parses_all_formats_and_skips_junk() {
        assert_eq!(list().len(), 4);
    }

    #[test]
    fn blocks_subdomains_not_lookalikes() {
        let l = list();
        assert!(l.contains("adult-example.com"));
        assert!(l.contains("cdn.video.ADULT-example.com."));
        assert!(!l.contains("notadult-example.com"));
        assert!(!l.contains("example.com"));
        assert!(!l.contains("nsfw-example.net")); // only www. was listed
    }

    #[test]
    fn decision_order() {
        let l = list();
        assert_eq!(l.decide("use-application-dns.net"), Verdict::NxDomain);
        assert_eq!(l.decide("mask-h2.icloud.com"), Verdict::NxDomain);
        assert_eq!(l.decide("www.icloud.com"), Verdict::Allow);
        assert_eq!(l.decide("dns.google"), Verdict::Block);
        assert_eq!(l.decide("www.google.co.uk"), Verdict::Rewrite("forcesafesearch.google.com"));
        assert_eq!(l.decide("www.youtube.com"), Verdict::Rewrite("restrict.youtube.com"));
        assert_eq!(l.decide("mail.google.com"), Verdict::Allow);
        assert_eq!(l.decide("tube-example.org"), Verdict::Block);
        assert_eq!(l.decide("wikipedia.org"), Verdict::Allow);
    }
}

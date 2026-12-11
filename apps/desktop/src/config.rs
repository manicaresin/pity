//! Where things live on each system. Every value can be overridden with an
//! environment variable so the tests can run the real service unprivileged.

use std::net::SocketAddr;
use std::path::PathBuf;

pub const CONTROL_DEFAULT: &str = "127.0.0.1:47811";

/// Cloudflare for Families: a second, independent adult-content filter
/// behind ours. Plain DNS on port 53, IPv4 and IPv6.
pub const UPSTREAM_DEFAULT: &str = "1.1.1.3:53,1.0.0.3:53";

/// The public list refreshed once a day (StevenBlack, MIT licence).
pub const LIST_URL: &str = "https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts";

pub use pity_core::device::LIST_MIN_DOMAINS;

pub struct Config {
    pub dns: Vec<SocketAddr>,
    pub control: SocketAddr,
    pub upstream: Vec<SocketAddr>,
    pub state_dir: PathBuf,
    pub bundled_list: PathBuf,
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| default.to_string())
}

pub fn addrs(list: &str) -> Vec<SocketAddr> {
    list.split([',', ' ', '\n']).filter_map(|s| s.trim().parse().ok()).collect()
}

impl Config {
    pub fn load() -> Self {
        let (dns, state, bundled) = defaults();
        // An admin may point the service at another filtering resolver in
        // one plain file (one ip:port per line).
        let upstream_file = state_file_dir(&state).join("upstream");
        let upstream_text = std::fs::read_to_string(upstream_file).unwrap_or_default();
        let mut upstream = addrs(&env_or("PITY_UPSTREAM", ""));
        if upstream.is_empty() {
            upstream = addrs(&upstream_text);
        }
        if upstream.is_empty() {
            upstream = addrs(UPSTREAM_DEFAULT);
        }
        Config {
            dns: addrs(&env_or("PITY_DNS_ADDR", dns)),
            control: env_or("PITY_CONTROL_ADDR", CONTROL_DEFAULT).parse().expect("control address"),
            upstream,
            state_dir: PathBuf::from(env_or("PITY_STATE_DIR", &state)),
            bundled_list: PathBuf::from(env_or("PITY_BUNDLED_LIST", &bundled)),
        }
    }

    pub fn state_file(&self) -> PathBuf {
        self.state_dir.join("state.txt")
    }

    pub fn downloaded_list(&self) -> PathBuf {
        self.state_dir.join("blocklist.txt")
    }
}

/// Where an admin may put the `upstream` file.
fn state_file_dir(state: &str) -> PathBuf {
    if cfg!(any(windows, target_os = "macos")) {
        PathBuf::from(state)
    } else {
        PathBuf::from("/etc/pitypleasure")
    }
}

#[cfg(target_os = "macos")]
fn defaults() -> (&'static str, String, String) {
    // pf sends every port-53 lookup on this Mac to 5395.
    (
        "127.0.0.1:5395,[::1]:5395",
        "/Library/Application Support/Pitypleasure/state".into(),
        "/Library/Application Support/Pitypleasure/blocklist.txt".into(),
    )
}

#[cfg(all(unix, not(target_os = "macos")))]
fn defaults() -> (&'static str, String, String) {
    // nftables sends every port-53 lookup on this machine to 5395.
    ("127.0.0.1:5395,[::1]:5395", "/var/lib/pitypleasure".into(), "/usr/share/pitypleasure/blocklist.txt".into())
}

#[cfg(windows)]
fn defaults() -> (&'static str, String, String) {
    // Every network adapter's DNS server is set to 127.0.0.1 / ::1.
    let data = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
    (
        "127.0.0.1:53,[::1]:53",
        format!(r"{data}\Pitypleasure"),
        exe_dir.join("blocklist.txt").to_string_lossy().into_owned(),
    )
}

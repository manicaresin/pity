//! pity-core: the one engine every Pitypleasure app shares.
//!
//! - `blocklist`: decide per DNS name (block, SafeSearch, allow).
//! - `dns`: read queries and write blocking answers on the wire.
//! - `lock`: the 7-day cooling-off promise, resistant to clock changes.
//! - `solace`: the caring words shown while someone waits.
//! - `custom`: sites the household adds; adding is instant, removing waits 7 days.
//! - `state`: the lock and custom sites saved together, shared by every app.
//! - `ip`: IPv4/UDP framing for the Android VPN interface.
//!
//! No dependencies and no network code: platform layers own the sockets,
//! so this crate builds unchanged for Windows, macOS, Linux, Android and iOS.

pub mod blocklist;
pub mod custom;
pub mod device;
pub mod dns;
pub mod ip;
pub mod lock;
pub mod solace;
pub mod state;

pub use blocklist::{Blocklist, Verdict};
pub use custom::CustomList;
pub use device::Device;
pub use lock::{Lock, Phase};
pub use state::{Outcome, Reply, State};

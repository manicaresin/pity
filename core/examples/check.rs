//! Try the engine: cargo run --example check -- www.google.com adult-example.com
use pity_core::{solace, Blocklist, Lock};

fn main() {
    let list = Blocklist::from_text("0.0.0.0 adult-example.com\n||tube-example.org^\n");
    for name in std::env::args().skip(1) {
        println!("{name:32} -> {:?}", list.decide(&name));
    }

    // Simulate someone asking to remove the app and waiting it out.
    let t0 = 1_800_000_000;
    let mut lock = Lock::new(t0);
    lock.request_removal(t0);
    let mut shown = u32::MAX;
    let mut t = t0;
    while !lock.may_remove() {
        if lock.days_waited() != shown {
            shown = lock.days_waited();
            println!("\nDay {shown}: {}", solace::for_day(shown));
        }
        t += 60;
        lock.tick(t);
    }
    println!("\nDay 7: {}\nRemoval unlocked after {} heartbeats.", solace::for_day(7), (t - t0) / 60);
}

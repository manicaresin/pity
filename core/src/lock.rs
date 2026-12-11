//! The 7-day promise.
//!
//! Removing Pitypleasure is never forbidden; it is delayed. The person
//! asks to remove it, and the removal unlocks only after seven days of
//! waiting. Choosing "stay" at any point resets the wait.
//!
//! Time is credited by heartbeats from the protected service, not read
//! from the wall clock once. Each heartbeat credits at most `MAX_GAP_SECS`,
//! and a clock set backwards credits nothing. So moving the clock a week
//! ahead buys at most a few hours, and normal sleep or reboots still count.
//!
//! Honest limit: an administrator who is determined can always remove
//! software from their own machine (for example by reinstalling the OS).
//! This lock is built to outlast a hard moment, not to fight the owner.

pub const DAY_SECS: u64 = 24 * 60 * 60;
pub const COOLDOWN_SECS: u64 = 7 * DAY_SECS;
/// The most one heartbeat may credit. Covers a night of sleep.
pub const MAX_GAP_SECS: u64 = 10 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Normal: blocking on, removal refused with care.
    Guarding,
    /// The person asked to remove it; seconds credited so far.
    Waiting { credited: u64 },
    /// Seven days passed; the uninstaller may run.
    Released,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lock {
    pub phase: Phase,
    last_seen: u64,
}

impl Lock {
    pub fn new(now: u64) -> Self {
        Self { phase: Phase::Guarding, last_seen: now }
    }

    /// The person pressed "remove". Starts the wait; asking again does not restart it.
    pub fn request_removal(&mut self, now: u64) {
        self.tick(now);
        if self.phase == Phase::Guarding {
            self.phase = Phase::Waiting { credited: 0 };
        }
    }

    /// The person chose to stay. Back to guarding, the wait is cleared.
    pub fn stay(&mut self, now: u64) {
        self.tick(now);
        self.phase = Phase::Guarding;
    }

    /// Called by the service on every heartbeat (about once a minute).
    pub fn tick(&mut self, now: u64) {
        let gap = now.saturating_sub(self.last_seen).min(MAX_GAP_SECS);
        // Only move forward: a clock set backwards must not lower last_seen,
        // or setting it back then forward again would be credited twice.
        self.last_seen = self.last_seen.max(now);
        if let Phase::Waiting { credited } = self.phase {
            let credited = credited + gap;
            self.phase = if credited >= COOLDOWN_SECS {
                Phase::Released
            } else {
                Phase::Waiting { credited }
            };
        }
    }

    pub fn may_remove(&self) -> bool {
        self.phase == Phase::Released
    }

    /// Whole days waited so far, 0..=7.
    pub fn days_waited(&self) -> u32 {
        match self.phase {
            Phase::Guarding => 0,
            Phase::Waiting { credited } => (credited / DAY_SECS) as u32,
            Phase::Released => 7,
        }
    }

    pub fn seconds_left(&self) -> u64 {
        match self.phase {
            Phase::Guarding => COOLDOWN_SECS,
            Phase::Waiting { credited } => COOLDOWN_SECS - credited,
            Phase::Released => 0,
        }
    }

    /// One-line form saved in an admin-only file by the service.
    pub fn save(&self) -> String {
        match self.phase {
            Phase::Guarding => format!("v1 guarding 0 {}", self.last_seen),
            Phase::Waiting { credited } => format!("v1 waiting {credited} {}", self.last_seen),
            Phase::Released => format!("v1 released 0 {}", self.last_seen),
        }
    }

    /// A missing or damaged file loads as Guarding: failure keeps protection on.
    pub fn load(s: &str, now: u64) -> Self {
        let p: Vec<&str> = s.split_whitespace().collect();
        let num = |i: usize| p.get(i).and_then(|x| x.parse::<u64>().ok());
        match (p.first(), p.get(1), num(2), num(3)) {
            (Some(&"v1"), Some(&"waiting"), Some(c), Some(t)) if c < COOLDOWN_SECS => {
                Self { phase: Phase::Waiting { credited: c }, last_seen: t }
            }
            (Some(&"v1"), Some(&"released"), Some(_), Some(t)) => {
                Self { phase: Phase::Released, last_seen: t }
            }
            (Some(&"v1"), Some(&"guarding"), Some(_), Some(t)) => {
                Self { phase: Phase::Guarding, last_seen: t }
            }
            _ => Self::new(now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T0: u64 = 1_800_000_000;

    #[test]
    fn seven_days_of_heartbeats_release() {
        let mut l = Lock::new(T0);
        l.request_removal(T0);
        let mut t = T0;
        while t < T0 + COOLDOWN_SECS - 60 {
            t += 60;
            l.tick(t);
        }
        assert!(!l.may_remove(), "one minute short must still be locked");
        l.tick(t + 60);
        assert!(l.may_remove());
        assert_eq!(l.days_waited(), 7);
    }

    #[test]
    fn jumping_the_clock_a_week_buys_at_most_ten_hours() {
        let mut l = Lock::new(T0);
        l.request_removal(T0);
        l.tick(T0 + COOLDOWN_SECS + 1);
        assert!(!l.may_remove());
        assert_eq!(l.seconds_left(), COOLDOWN_SECS - MAX_GAP_SECS);
    }

    #[test]
    fn clock_back_then_forward_is_not_counted_twice() {
        let mut l = Lock::new(T0);
        l.request_removal(T0);
        l.tick(T0 + 3600); // +1h real
        l.tick(T0); // set back
        l.tick(T0 + 3600); // forward to where we were
        assert_eq!(l.seconds_left(), COOLDOWN_SECS - 3600);
    }

    #[test]
    fn overnight_sleep_counts() {
        let mut l = Lock::new(T0);
        l.request_removal(T0);
        l.tick(T0 + 8 * 3600);
        assert_eq!(l.seconds_left(), COOLDOWN_SECS - 8 * 3600);
    }

    #[test]
    fn stay_resets_and_repeat_request_does_not_restart() {
        let mut l = Lock::new(T0);
        l.request_removal(T0);
        l.tick(T0 + DAY_SECS / 3);
        l.tick(T0 + 2 * DAY_SECS / 3);
        l.tick(T0 + DAY_SECS);
        l.request_removal(T0 + DAY_SECS); // pressing again keeps progress
        assert_eq!(l.days_waited(), 1);
        l.stay(T0 + DAY_SECS);
        assert_eq!(l.phase, Phase::Guarding);
        assert_eq!(l.days_waited(), 0);
    }

    #[test]
    fn save_load_roundtrip_and_damage_fails_safe() {
        let mut l = Lock::new(T0);
        l.request_removal(T0);
        l.tick(T0 + 5000);
        assert_eq!(Lock::load(&l.save(), T0), l);
        assert_eq!(Lock::load("garbage", T0).phase, Phase::Guarding);
        assert_eq!(Lock::load("v1 waiting 999999999 1", T0).phase, Phase::Guarding);
    }
}

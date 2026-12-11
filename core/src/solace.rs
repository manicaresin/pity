//! Words shown when the person asks to remove Pitypleasure.
//! One message for each day of the wait. No shame, no lectures.
//! The landing page shows these same lines in its demo.

pub const MESSAGES: [&str; 8] = [
    // Day 0: the moment of asking
    "It's okay. Wanting this right now doesn't make you weak. It makes you human. \
     The feeling is strongest at the start, and it passes. Breathe slowly with me for one minute. \
     Your 7 days start now, and you can choose to stay at any moment.",
    // Day 1
    "One day. You've already carried this feeling longer than it wanted you to. \
     Drink some water, step outside, text someone you like. I'm still here.",
    // Day 2
    "Two days. Your mind is learning that the urge comes and goes on its own. \
     You don't have to fight it, only let it pass by like weather.",
    // Day 3
    "Three days. Notice what tends to come before the urge: tired, lonely, bored, stressed. \
     Those needs are real. They deserve real care: sleep, food, a friend, a walk.",
    // Day 4
    "Four days. If you slipped somewhere along the way, nothing is ruined. \
     You are not starting from zero; you are starting from experience.",
    // Day 5
    "Five days. Look how far you've come. The person who installed me wanted this freedom. \
     That person is still you.",
    // Day 6
    "Six days. Tomorrow you may remove me if you still want to. Whatever you choose, \
     you proved something this week: you can wait, and the wave does pass.",
    // Day 7
    "Seven days. The choice is yours now, fully. If you'd like to stay protected, \
     I'll keep guarding quietly. If you go, go gently, and know you can come back any time.",
];

/// Message for the whole days waited so far (clamped to 0..=7).
pub fn for_day(days: u32) -> &'static str {
    MESSAGES[days.min(7) as usize]
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_day_has_words_and_clamps() {
        assert!(super::MESSAGES.iter().all(|m| m.len() > 40));
        assert_eq!(super::for_day(99), super::MESSAGES[7]);
    }
}

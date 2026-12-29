//! The Beastmaster's Inner Compass: instinctual skills, the job's axes and its familiar's Trick, paired within 7 s of each
//! other for more damage.
//!
//! Its rules are the actions' and statuses' own texts (7.56) and what players have read off the client's gauge
//! (FFXIVClientStructs' BeastmasterGauge, pull request 1947; the Console Games Wiki and Icy Veins for the multipliers). No
//! capture has any of it: Bob's (65d51be7, 2026-12-29) ends at level 4, and the first pair can be made at 8.

use std::time::{Duration, Instant};

/// Volant 1, Rampant 2, Durant 3, Eldritch 4, clockwise; then what an intentional combo leaves, Sunstrider 5 and Moonstalker
/// 6 (the gauge's numbers.)
pub const ELDRITCH: u8 = 4;
pub const SUNSTRIDER: u8 = 5;
pub const MOONSTALKER: u8 = 6;
/// The gauge's state while a combo is made and no other can be.
pub const WAVERING: u8 = 7;

/// An affinity's status is 4594 and its number (4595 Volant Heart to 4598 Eldritch Heart, 4599 Sunstrider, 4600
/// Moonstalker.)
pub const HEARTS: u16 = 4594;
/// Wavering Heart, "unable to perform combos with your familiar".
pub const WAVERING_HEART: u16 = 4643;

/// How long an affinity waits for its pair (the actions' text.)
pub const WINDOW: Duration = Duration::from_secs(7);
/// How long Wavering Heart lasts, the combo's hit at its end (2.22-2.23 s, measured by the gauge's author.)
pub const WAVERS_FOR: Duration = Duration::from_millis(2220);

/// The combos' own actions, which deal their damage: 44910 to 44913 by the affinity that completed one, then the two
/// intentional ones and Universality.
const INSTINCTUAL: u32 = 44909;
pub const INTENTIONAL_SUNSTRIDER: u32 = 44914;
pub const INTENTIONAL_MOONSTALKER: u32 = 44915;
pub const UNIVERSALITY: u32 = 44916;

/// A combo made: its action, what it leaves (Sunstrider, Moonstalker or nothing), and how many times the completing
/// skill's potency it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Combo {
    pub action: u32,
    pub leaves: u8,
    pub multiplier: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Instinct {
    /// The affinity held, till when.
    held: Option<(u8, Instant)>,
    /// Combos in a row, and till when the next one still counts.
    chain: u8,
    chain_until: Option<Instant>,
    wavering_until: Option<Instant>,
}

impl Instinct {
    /// The affinity held now (0 for none.)
    pub fn affinity(&self, now: Instant) -> u8 {
        self.held
            .filter(|(_, until)| now < *until)
            .map_or(0, |(affinity, _)| affinity)
    }

    pub fn is_wavering(&self, now: Instant) -> bool {
        self.wavering_until.is_some_and(|until| now < until)
    }

    pub fn chain(&self, now: Instant) -> u8 {
        if self.chain_until.is_some_and(|until| now < until) {
            self.chain
        } else {
            0
        }
    }

    /// An instinctual skill of this affinity (5 and 6 for the 250 TP axes) is used: the combo it completes, or nothing
    /// and its own affinity is held. While Wavering Heart lasts it does neither.
    pub fn used(&mut self, affinity: u8, now: Instant) -> Option<Combo> {
        if self.is_wavering(now) {
            return None;
        }
        let held = self.affinity(now);
        if held == 0 {
            self.held = Some((affinity, now + WINDOW));
            return None;
        }
        // Universality: Sunstrider and Moonstalker, one on the other.
        let (action, leaves, kind) = if held >= SUNSTRIDER && affinity >= SUNSTRIDER {
            if held == affinity {
                (Self::intentional(affinity), affinity, 1.5)
            } else {
                (UNIVERSALITY, 0, 2.0)
            }
        } else if held <= ELDRITCH && affinity <= ELDRITCH && affinity == held % ELDRITCH + 1 {
            // The next one clockwise: Sunstrider from Volant and Durant, Moonstalker from Rampant and Eldritch.
            let leaves = if held % 2 == 1 {
                SUNSTRIDER
            } else {
                MOONSTALKER
            };
            (Self::intentional(leaves), leaves, 1.5)
        } else if affinity >= SUNSTRIDER {
            (Self::intentional(affinity), affinity, 1.5)
        } else {
            (INSTINCTUAL + affinity as u32, 0, 1.2)
        };
        self.chain = self.chain(now).saturating_add(1);
        self.held = None;
        self.wavering_until = Some(now + WAVERS_FOR);
        self.chain_until = Some(now + WAVERS_FOR + WINDOW);
        // One combo as it is, each in a row after it half as much again, up to three times at the fifth.
        let in_a_row = 1.0 + 0.5 * (self.chain.min(5) - 1) as f32;
        if action == UNIVERSALITY {
            // It ends them.
            self.chain_until = Some(now + WAVERS_FOR);
        }
        Some(Combo {
            action,
            leaves,
            multiplier: kind * in_a_row,
        })
    }

    fn intentional(leaves: u8) -> u32 {
        if leaves == SUNSTRIDER {
            INTENTIONAL_SUNSTRIDER
        } else {
            INTENTIONAL_MOONSTALKER
        }
    }

    /// The combo's hit landed on someone still standing: what it leaves is held.
    pub fn landed(&mut self, leaves: u8, now: Instant) {
        if leaves != 0 {
            self.held = Some((leaves, now + WINDOW));
        }
    }

    /// The gauge's bytes: the state, the affinity, the combos in a row.
    pub fn gauge(&self, now: Instant) -> [i16; 3] {
        let affinity = self.affinity(now) as i16;
        let state = if self.is_wavering(now) {
            WAVERING as i16
        } else {
            affinity
        };
        [state, affinity, self.chain(now) as i16]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The actions' texts: Rampant under Volant Heart and Eldritch under Durant complete Sunstrider, Durant under Rampant
    /// and Volant under Eldritch Moonstalker; any other pair is an instinctual combo of the one that completes it.
    #[test]
    fn pairs() {
        let now = Instant::now();
        let pair = |first: u8, second: u8| {
            let mut instinct = Instinct::default();
            assert_eq!(instinct.used(first, now), None);
            instinct.used(second, now + Duration::from_secs(3)).unwrap()
        };
        assert_eq!(pair(1, 2).action, INTENTIONAL_SUNSTRIDER);
        assert_eq!(pair(3, 4).action, INTENTIONAL_SUNSTRIDER);
        assert_eq!(pair(2, 3).action, INTENTIONAL_MOONSTALKER);
        assert_eq!(pair(4, 1).action, INTENTIONAL_MOONSTALKER);
        assert_eq!(pair(2, 1).action, 44910);
        assert_eq!(pair(1, 3).action, 44912);
        assert_eq!(pair(1, 3).leaves, 0);
        assert_eq!(pair(5, 6).action, UNIVERSALITY);
        assert_eq!(pair(1, 2).multiplier, 1.5);
        assert_eq!(pair(5, 6).multiplier, 2.0);
    }

    #[test]
    fn a_pair_has_seven_seconds() {
        let now = Instant::now();
        let mut instinct = Instinct::default();
        instinct.used(1, now);
        assert_eq!(instinct.gauge(now), [1, 1, 0]);
        let late = now + Duration::from_millis(7001);
        assert_eq!(instinct.gauge(late), [0, 0, 0]);
        assert_eq!(instinct.used(2, late), None);
        assert_eq!(instinct.affinity(late), 2);
    }

    #[test]
    fn combos_in_a_row() {
        let mut now = Instant::now();
        let mut instinct = Instinct::default();
        instinct.used(1, now);
        let mut done = Vec::new();
        for (affinity, leaves) in [(2u8, 5u8), (1, 0)] {
            now += Duration::from_secs(1);
            let combo = instinct.used(affinity, now).unwrap();
            assert_eq!(combo.leaves, leaves);
            assert_eq!(instinct.gauge(now)[0], 7);
            // Nothing while the heart wavers.
            assert_eq!(instinct.used(3, now + Duration::from_secs(1)), None);
            now += WAVERS_FOR;
            instinct.landed(combo.leaves, now);
            done.push(combo.multiplier);
        }
        assert_eq!(done, [1.5, 1.2 * 1.5]);
        assert_eq!(instinct.gauge(now), [0, 0, 2]);
    }
}

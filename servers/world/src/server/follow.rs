//! Following a player the way they walked: the one piece for whoever walks behind a player (a quest's escort,
//! `server/escort.rs`, first.)
//!
//! A follower keeps its own breadcrumbs of its leader's way, dropped as the leader walks and **used up as it passes
//! them**, so it only ever goes forward along that way: to the oldest crumb it hasn't reached, then the next, and at
//! last to the leader, no nearer than it stops from them. Ground the leader crossed is ground the client let them
//! cross, so neither the navmesh nor the zone's collision is asked: where those have holes or walls players don't
//! (the gate west of the Hawthorne Hut, the Praetorium's walkway, Castrum Meridianum's first boss room) a planned
//! path stops, and a follower in its leader's footsteps doesn't.
//!
//! Why its own crumbs and not the nearest of the leader's footsteps each tick: Kuplo Kopp went back and forth between
//! (-495.2, 76.2) and (-492.5, 77.3) twice a second for as long as Bob watched (his mark of 2026-12-04; 32 ActorMoves
//! alternating in the server's capture), Bob 18 yalms on. Bob had walked that stretch both ways, and from each end the
//! nearest footstep was one of the other pass, going the other way.
//!
//! Party bots have this from before, in `party_bot.rs` (`Instance::footsteps`, `along_the_trail`, a path kept until
//! it's re-aimed): they plan on the navmesh first and take their leader's way where that fails. They aren't on this
//! module yet.

use std::collections::VecDeque;

use glam::Vec3A;

/// A crumb every this many yalms of the leader's way, and how many are kept (280 yalms; the oldest go first.)
pub const CRUMB_EVERY: f32 = 0.7;
pub const CRUMBS: usize = 400;
/// A crumb this near is reached; and the follower standing this near a later crumb skips the way round to it (its
/// leader came back past where it is.)
const REACHED: f32 = 0.01;
const ALREADY_THERE: f32 = 1.0;
/// It walks in steps this long, so it stops the moment it's near enough.
const STEP: f32 = 0.05;

fn flat(a: Vec3A, b: Vec3A) -> f32 {
    ((a.x - b.x).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

/// A leader's way, as far as its follower hasn't walked it yet (oldest first.)
#[derive(Debug, Clone, Default)]
pub struct Breadcrumbs {
    crumbs: VecDeque<Vec3A>,
}

impl Breadcrumbs {
    /// The leader is here now: a crumb, once they're `CRUMB_EVERY` on from the last.
    pub fn leader_at(&mut self, leader: Vec3A) {
        if self
            .crumbs
            .back()
            .is_none_or(|last| last.distance(leader) >= CRUMB_EVERY)
        {
            self.crumbs.push_back(leader);
            while self.crumbs.len() > CRUMBS {
                self.crumbs.pop_front();
            }
        }
    }

    /// The follower is with its leader: nothing of their way is left to walk.
    pub fn clear(&mut self) {
        self.crumbs.clear();
    }

    pub fn len(&self) -> usize {
        self.crumbs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.crumbs.is_empty()
    }

    /// The follower's step from `here`: `reach` yalms along the crumbs and then to `leader`, stopping `stops_at`
    /// yalms from them. Where it gets to, and how it faces if it moved. The crumbs it passes are used up.
    pub fn step(
        &mut self,
        here: Vec3A,
        leader: Vec3A,
        reach: f32,
        stops_at: f32,
    ) -> (Vec3A, Option<f32>) {
        // Its leader came back past where it stands: on from there, not round the way they went.
        if let Some(last_near) = self
            .crumbs
            .iter()
            .rposition(|crumb| flat(*crumb, here) <= ALREADY_THERE)
        {
            self.crumbs.drain(..=last_near);
        }
        let mut at = here;
        let mut facing = None;
        let mut left = reach;
        loop {
            if left <= 0.0 || flat(at, leader) <= stops_at {
                break;
            }
            let to = self.crumbs.front().copied().unwrap_or(leader);
            let gap = flat(at, to);
            if gap <= REACHED {
                if self.crumbs.pop_front().is_none() {
                    break;
                }
                continue;
            }
            let step = gap.min(STEP).min(left);
            let next = at + (to - at) * (step / gap);
            facing = Some((next.x - at.x).atan2(next.z - at.z));
            at = next;
            left -= step;
        }
        (at, facing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walked(crumbs: &mut Breadcrumbs, from: Vec3A, to: Vec3A) {
        let steps = (from.distance(to) / 0.35).ceil() as usize;
        for step in 0..=steps {
            crumbs.leader_at(from.lerp(to, step as f32 / steps as f32));
        }
    }

    /// Bob's mark of 2026-12-04 (quest 1190): Kuplo Kopp between (-495.2, 76.2) and (-492.5, 77.3) twice a second,
    /// Bob at (-474.9, 5.0, 83.0). Bob had walked that stretch out, back and out again.
    #[test]
    fn a_way_walked_both_ways_is_followed_forward() {
        let (a, b) = (Vec3A::new(-500.0, 8.2, 74.1), Vec3A::new(-486.0, 7.0, 80.0));
        let bob = Vec3A::new(-474.9, 5.0, 83.0);
        let mut crumbs = Breadcrumbs::default();
        // The follower stays at the start while its leader goes out, comes back half way and goes on.
        let mut here = a;
        walked(&mut crumbs, a, b);
        walked(&mut crumbs, b, a.lerp(b, 0.4));
        walked(&mut crumbs, a.lerp(b, 0.4), b);
        walked(&mut crumbs, b, bob);
        let mut last_gap = flat(here, bob);
        let mut ticks = 0;
        // Half-second ticks at 6 yalms a second: it never goes back the way it came by more than the doubled
        // stretch, and it gets there.
        while flat(here, bob) > 2.81 {
            let (to, facing) = crumbs.step(here, bob, 3.0, 2.8);
            assert!(facing.is_some(), "it stood at {here}");
            here = to;
            ticks += 1;
            assert!(ticks < 40, "still walking at {here}");
            last_gap = last_gap.min(flat(here, bob));
        }
        assert!((2.6..=2.81).contains(&flat(here, bob)));
        // The stretch its leader doubled back over was cut short: straight on at the turn, not out, back and out
        // (26 yalms out to Bob; under 30 walked, where the whole way round is 43.)
        assert!(ticks <= 10, "{ticks} ticks");
        // There: nothing more, and no step.
        assert_eq!(crumbs.step(here, bob, 3.0, 2.8), (here, None));
    }

    /// Bob's mark of 2026-12-03: the gate, where the navmesh has nothing. From beside their way to it and along it.
    #[test]
    fn from_beside_the_way_onto_it() {
        let mut crumbs = Breadcrumbs::default();
        walked(
            &mut crumbs,
            Vec3A::new(-534.0, 12.0, 66.9),
            Vec3A::new(-525.9, 11.2, 66.9),
        );
        let leader = Vec3A::new(-525.9, 11.2, 66.9);
        let mut here = Vec3A::new(-532.58, 11.95, 65.41);
        for _ in 0..4 {
            here = crumbs.step(here, leader, 3.0, 2.8).0;
        }
        assert!((here.z - 66.9).abs() < 0.2, "{here}");
        assert!((2.6..=2.81).contains(&flat(here, leader)), "{here}");
    }

    #[test]
    fn crumbs_are_kept_to_a_count() {
        let mut crumbs = Breadcrumbs::default();
        walked(&mut crumbs, Vec3A::ZERO, Vec3A::new(600.0, 0.0, 0.0));
        assert_eq!(crumbs.len(), CRUMBS);
        // Standing still drops none.
        let mut still = Breadcrumbs::default();
        for _ in 0..10 {
            still.leader_at(Vec3A::ONE);
        }
        assert_eq!(still.len(), 1);
    }
}

//! Where an NPC should stand in a fight, beyond reaching its target (the director's `keep_near` and `stand_behind`.)
//!
//! A support stays near the tank (and the player), but not directly behind the tank: with a smaller health pool it has
//! to keep out of cones and cleaves, so its place is usually behind the enemy the tank is fighting. A ranged sub-DPS
//! like Papalymo stays near both the one tanking and the player. See `docs/src/fork/combat.md` ("Placement").

use std::collections::HashMap;

use glam::Vec3A;
use kawari::common::ObjectId;

/// How close (in yalms) to its spot an NPC has to be to count as there.
pub const SPOT_TOLERANCE: f32 = 2.5;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placement {
    /// Stay within `within` yalms of every one of these (it heads back to the middle of them when it isn't.)
    pub anchors: Vec<ObjectId>,
    pub within: f32,
    /// Stand behind the enemy this actor (usually the tank) is fighting, this many yalms beyond it.
    pub behind: Option<(ObjectId, f32)>,
    /// A tank: stand on the far side of its own target from these (the party), this many yalms off it, so the
    /// enemy faces away from them and its cones and cleaves miss them.
    pub opposite: Option<(Vec<ObjectId>, f32)>,
    /// ...but in a boss fight, where the bots take their places round whoever holds the boss, its tank stays on its side
    /// of it, and goes round (never through it) only when one of those (the players) is in front of it.
    pub holds_its_side: bool,
    /// A spot of its own in a boss fight (`boss_fight_spot`): it goes there and stays, whoever else moves, and its
    /// chases stop there too. Its party bot keeps it while its target is in reach from it (`keeps_spot`) and picks
    /// another when not.
    pub hold: Option<Vec3A>,
}

/// Half the width of what's in front of a boss, in degrees: the cones they have for whoever holds them are 120 wide
/// (Titan's Rock Buster and Mountain Buster, Ifrit's, Garuda's: `action_areas.json`), and most have no cast to get out of.
pub const FRONT_DEGREES: f32 = 60.0;
/// A spot is taken only this much further round than that, and kept till it's within `FRONT_KEEPS` of it: the tank's small
/// steps don't send everyone off to new ones.
pub const FRONT_TAKES: f32 = 8.0;
pub const FRONT_KEEPS: f32 = 4.0;
/// Someone this near a boss's middle is under it: where it turns next is anyone's guess.
const UNDER: f32 = 1.0;

/// What's in front of a boss: towards whoever holds it, where its cones go. Only they stand there. Retail's fifteen Rock
/// Busters and ten Mountain Busters' hits in Bob's captures 4e6e5a6c and c7913fc7 were all on tanks; in his run of 2027-01-01
/// 22 of 40 were on the rest, whom a Mountain Buster kills (seven deaths of nine.)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Front {
    pub at: Vec3A,
    /// The way it goes, as a rotation.
    pub way: f32,
    /// Who holds it.
    pub holder: ObjectId,
}

impl Front {
    /// Of a boss at `at` turned `rotation`, held by `holder` at `held_from`: the way to them, or the way it's turned with
    /// them under it.
    pub fn of(at: Vec3A, rotation: f32, holder: ObjectId, held_from: Vec3A) -> Self {
        let way = if flat(at, held_from) < UNDER {
            rotation
        } else {
            (held_from.x - at.x).atan2(held_from.z - at.z)
        };
        Self { at, way, holder }
    }

    /// Whether `point` is in it, or within `clear` degrees of its side, or under the boss.
    pub fn holds(&self, point: Vec3A, clear: f32) -> bool {
        if flat(self.at, point) < UNDER {
            return true;
        }
        let off = (point.x - self.at.x).atan2(point.z - self.at.z) - self.way;
        off.sin().atan2(off.cos()).abs().to_degrees() < FRONT_DEGREES + clear
    }
}

/// A tank moves round to the far side only when the party is less than this far round from it (degrees, seen from
/// the enemy: 180 is straight across.) Player tanks in Bob's Chronofoil capture of five Sastasha runs stood more than
/// 120 round about half the time (313 hits: 113 the median.)
pub const OPPOSITE_ENOUGH_DEGREES: f32 = 120.0;

/// How far inside `within` an NPC that strayed comes back to, and how far inside it a chase stops: the room between
/// the two keeps it from going back and forth at the edge. Sent back to the middle of its anchors and let chase to its
/// target again, a ranged party NPC ran up, attacked, walked back two steps and ran up again (Bob's Copperbell Mines
/// bundles of 2026-10-25.)
pub const RETURN_MARGIN: f32 = 3.0;

impl Placement {
    pub fn is_empty(&self) -> bool {
        self.anchors.is_empty()
            && self.behind.is_none()
            && self.opposite.is_none()
            && self.hold.is_none()
    }

    /// A tank's spot across its target (at `target`) from the party, if it isn't far enough round already.
    fn opposite_spot(
        &self,
        at: Vec3A,
        positions: &HashMap<ObjectId, Vec3A>,
        target: Vec3A,
    ) -> Option<Vec3A> {
        let (party, beyond) = self.opposite.as_ref()?;
        let members: Vec<Vec3A> = party
            .iter()
            .filter_map(|id| positions.get(id).copied())
            .collect();
        if self.holds_its_side {
            return its_side(at, target, *beyond, &members);
        }
        if members.is_empty() {
            return None;
        }
        let flat = |v: Vec3A| Vec3A::new(v.x, 0.0, v.z);
        let centre = members.iter().copied().sum::<Vec3A>() / members.len() as f32;
        let to_party = flat(centre - target).normalize_or_zero();
        let to_tank = flat(at - target).normalize_or_zero();
        if to_party == Vec3A::ZERO {
            return None;
        }
        if to_tank != Vec3A::ZERO
            && to_party.dot(to_tank).clamp(-1.0, 1.0).acos().to_degrees() >= OPPOSITE_ENOUGH_DEGREES
        {
            return None;
        }
        let spot = target - to_party * *beyond;
        (Vec3A::distance(at, spot) > SPOT_TOLERANCE).then_some(spot)
    }

    /// The nearest point from `at` towards `middle` that's `RETURN_MARGIN` inside `within` of every anchor (the middle
    /// itself when none is, anchors far apart.)
    fn back_within(&self, at: Vec3A, middle: Vec3A, anchors: &[Vec3A]) -> Vec3A {
        let limit = (self.within - RETURN_MARGIN).max(0.0);
        let inside = |point: Vec3A| {
            anchors
                .iter()
                .all(|anchor| point.distance(*anchor) <= limit)
        };
        if !inside(middle) {
            return middle;
        }
        // The share of the way from `at` to the middle, the least that's inside.
        let (mut out, mut ok) = (0.0_f32, 1.0_f32);
        for _ in 0..20 {
            let mid = (out + ok) / 2.0;
            if inside(at.lerp(middle, mid)) {
                ok = mid;
            } else {
                out = mid;
            }
        }
        at.lerp(middle, ok)
    }

    /// Where a chase after a target at `target` should stop, so it doesn't take the NPC further than `RETURN_MARGIN`
    /// inside `within` of an anchor (it would only be sent back, and come again): the target itself if it's near
    /// enough, else the nearest point towards it that is.
    pub fn chase_goal(&self, target: Vec3A, positions: &HashMap<ObjectId, Vec3A>) -> Vec3A {
        let anchors: Vec<Vec3A> = self
            .anchors
            .iter()
            .filter_map(|anchor| positions.get(anchor).copied())
            .collect();
        if let Some(spot) = self.hold {
            return spot;
        }
        if anchors.is_empty() || self.within <= 0.0 {
            return target;
        }
        let limit = (self.within - RETURN_MARGIN).max(0.0);
        if anchors
            .iter()
            .all(|anchor| target.distance(*anchor) <= limit)
        {
            return target;
        }
        let middle = anchors.iter().copied().sum::<Vec3A>() / anchors.len() as f32;
        self.back_within(target, middle, &anchors)
    }

    /// Where the NPC at `at` has to go now, if anywhere: back to the middle of its anchors when it's strayed too far
    /// from any of them, else to its spot behind the tank's target, as long as that spot keeps it near its anchors and
    /// its own target (at `own_target`, `reach` yalms) is in reach from there.
    pub fn goal(
        &self,
        at: Vec3A,
        positions: &HashMap<ObjectId, Vec3A>,
        targets: &HashMap<ObjectId, ObjectId>,
        own_target: Option<Vec3A>,
        reach: f32,
    ) -> Option<Vec3A> {
        if let Some(spot) = self.hold {
            return (flat(at, spot) > SPOT_TOLERANCE).then_some(spot);
        }
        let anchors: Vec<Vec3A> = self
            .anchors
            .iter()
            .filter_map(|anchor| positions.get(anchor).copied())
            .collect();
        if !anchors.is_empty()
            && anchors
                .iter()
                .any(|anchor| Vec3A::distance(at, *anchor) > self.within)
        {
            let middle = anchors.iter().copied().sum::<Vec3A>() / anchors.len() as f32;
            return Some(self.back_within(at, middle, &anchors));
        }

        if self.opposite.is_some() {
            // Only a spot that keeps it near its anchors: a tank sent round to one beyond its limit from the player,
            // then back inside it, then round again, circled through its target every second and the enemy turned
            // with it, its cones and areas aimed wherever it had turned (Kottos, Bob's bundle of 2026-10-26.)
            let limit = (self.within - RETURN_MARGIN).max(0.0);
            return self
                .opposite_spot(at, positions, own_target?)
                .filter(|spot| anchors.iter().all(|anchor| spot.distance(*anchor) <= limit));
        }

        let (tank, beyond) = self.behind?;
        let tank_pos = *positions.get(&tank)?;
        let enemy_pos = *positions.get(targets.get(&tank)?)?;
        let direction = (enemy_pos - tank_pos).normalize_or_zero();
        if direction == Vec3A::ZERO {
            return None;
        }
        let spot = enemy_pos + direction * beyond;
        let keeps_near = anchors
            .iter()
            .all(|anchor| Vec3A::distance(spot, *anchor) <= self.within);
        let in_reach = own_target.is_none_or(|target| Vec3A::distance(spot, target) <= reach);
        (keeps_near && in_reach && Vec3A::distance(at, spot) > SPOT_TOLERANCE).then_some(spot)
    }
}

/// How far round from someone who'd be in front of the boss its tank goes (degrees.)
const ROUND_FROM: f32 = 100.0;

/// Where a boss's tank at `at` goes to (`Placement::holds_its_side`), if anywhere: out to `beyond` from its middle when
/// under it (warped onto it, or run through out of an attack: the boss turns any way with each of its steps, and its cones
/// with it; Titan's Mountain Buster from 0.8 and 1.2 yalms, five deaths in Bob's run of 2027-01-01, where retail's tanks were
/// 5.0 to 8.2 from his middle at each), and round when one of `others` is in front of it, the way that's shorter.
fn its_side(at: Vec3A, target: Vec3A, beyond: f32, others: &[Vec3A]) -> Option<Vec3A> {
    let bearing = |point: Vec3A| (point.x - target.x).atan2(point.z - target.z);
    let turn = |from: f32, to: f32| (to - from).sin().atan2((to - from).cos());
    let out = |way: f32| target + Vec3A::new(way.sin(), 0.0, way.cos()) * beyond;
    // Under it altogether: out on the far side from the first of them.
    let way = if flat(at, target) < UNDER {
        others
            .iter()
            .find(|other| flat(**other, target) >= UNDER)
            .map(|other| bearing(*other) + std::f32::consts::PI)?
    } else {
        bearing(at)
    };
    let in_front = others
        .iter()
        .filter(|other| flat(**other, target) >= UNDER)
        .map(|other| bearing(*other))
        .find(|other| turn(way, *other).abs().to_degrees() < FRONT_DEGREES + FRONT_KEEPS);
    if let Some(other) = in_front {
        let side = if turn(other, way) < 0.0 { -1.0 } else { 1.0 };
        return Some(out(other + side * ROUND_FROM.to_radians()));
    }
    (flat(at, target) < beyond - SPOT_TOLERANCE).then(|| out(way))
}

/// Across the ground only.
fn flat(a: Vec3A, b: Vec3A) -> f32 {
    Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length()
}

/// Where a party member stands to fight a boss in a boss fight: `beyond` yalms off the edge of what it fights (at
/// `target`, its hitbox `hitbox`, facing `facing`), `angle` degrees round from where that faces (0 in front, 180
/// behind), or the nearest that's `walkable` (round to either side by 20 degrees at a time, then nearer.) Retail's
/// party in Bob's Chronofoil captures (129 boss fights in ten dungeons and trials, a sample a second): ranged and
/// healers stood 9.5-11 yalms from the boss's middle (the median; 6-14 the middle half), off to its sides (the median
/// 90-115 degrees from its facing), melee 4-6 yalms, round its back flanks (players 125 degrees).
pub fn boss_fight_spot(
    target: Vec3A,
    facing: f32,
    hitbox: f32,
    angle: f32,
    beyond: f32,
    walkable: impl Fn(Vec3A) -> bool,
) -> Option<Vec3A> {
    for nearer in [1.0, 0.6] {
        for turn in [0.0, 20.0, -20.0, 40.0, -40.0, 60.0, -60.0, 80.0, -80.0] {
            let round = facing + (angle + turn).to_radians();
            let distance = hitbox + beyond * nearer;
            let spot = target + Vec3A::new(round.sin(), 0.0, round.cos()) * distance;
            if walkable(spot) {
                return Some(spot);
            }
        }
    }
    None
}

/// Whether a boss-fight spot (`boss_fight_spot`) still does: what it fights (at `target`) is no nearer than its own
/// edge and no further than `keep` yalms off, and in its reach (`reach`, from its middle) from there. Retail's ranged
/// and healers stood still three-quarters of a boss fight, and still half of the seconds the boss moved (Bob's
/// captures: they stepped out of attacks, but didn't walk after the boss as it was turned.)
pub fn keeps_spot(spot: Vec3A, target: Vec3A, hitbox: f32, keep: f32, reach: f32) -> bool {
    let distance = flat(spot, target);
    distance >= hitbox * 0.5 && distance <= (hitbox + keep).min(reach)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TANK: ObjectId = ObjectId(1);
    const ENEMY: ObjectId = ObjectId(2);
    const PLAYER: ObjectId = ObjectId(3);

    fn world() -> (HashMap<ObjectId, Vec3A>, HashMap<ObjectId, ObjectId>) {
        let positions = HashMap::from([
            (TANK, Vec3A::new(0.0, 0.0, 0.0)),
            (ENEMY, Vec3A::new(5.0, 0.0, 0.0)),
            (PLAYER, Vec3A::new(-3.0, 0.0, 0.0)),
        ]);
        (positions, HashMap::from([(TANK, ENEMY)]))
    }

    /// The tank goes round its target until the party is across from it, and stays put once it's far enough round.
    #[test]
    fn tank_across_from_the_party() {
        let positions = HashMap::from([
            (PLAYER, Vec3A::new(-3.0, 0.0, 0.0)),
            (ObjectId(4), Vec3A::new(-3.0, 0.0, 2.0)),
        ]);
        let placement = Placement {
            opposite: Some((vec![PLAYER, ObjectId(4)], 2.5)),
            ..Default::default()
        };
        let enemy = Vec3A::new(5.0, 0.0, 0.0);
        // On the party's side of the enemy: round to the far side, 2.5 yalms beyond it.
        let spot = placement
            .goal(
                Vec3A::new(3.0, 0.0, 0.0),
                &positions,
                &HashMap::new(),
                Some(enemy),
                3.0,
            )
            .unwrap();
        assert!(spot.x > enemy.x + 2.0, "{spot:?}");
        // Already straight across from the party: no move.
        let centre = Vec3A::new(-3.0, 0.0, 1.0);
        let across = enemy + (enemy - centre).normalize() * 2.5;
        assert!(
            placement
                .goal(across, &positions, &HashMap::new(), Some(enemy), 3.0)
                .is_none()
        );
    }

    #[test]
    fn behind_the_tanks_target() {
        let (positions, targets) = world();
        let placement = Placement {
            behind: Some((TANK, 6.0)),
            ..Default::default()
        };
        // The tank faces the enemy along +x, so the spot is 6 yalms past the enemy, out of its frontal cone.
        let goal = placement.goal(Vec3A::new(-5.0, 0.0, 0.0), &positions, &targets, None, 15.0);
        assert_eq!(goal, Some(Vec3A::new(11.0, 0.0, 0.0)));
        // Already there: nowhere to go.
        assert_eq!(
            placement.goal(Vec3A::new(10.0, 0.0, 1.0), &positions, &targets, None, 15.0),
            None
        );
        // Its own target out of reach from there: it doesn't go.
        let far = Some(Vec3A::new(-40.0, 0.0, 0.0));
        assert_eq!(
            placement.goal(Vec3A::new(-5.0, 0.0, 0.0), &positions, &targets, far, 15.0),
            None
        );
    }

    #[test]
    fn near_every_anchor() {
        let (positions, targets) = world();
        let placement = Placement {
            anchors: vec![TANK, PLAYER],
            within: 10.0,
            ..Default::default()
        };
        // Too far from the player (and the tank): back towards the middle of them, until it's `RETURN_MARGIN`
        // inside the limit of both (7 yalms from the player, at -3.)
        let goal = placement
            .goal(Vec3A::new(20.0, 0.0, 0.0), &positions, &targets, None, 15.0)
            .unwrap();
        assert!((goal.x - 4.0).abs() < 0.01, "{goal}");
        // A chase stops there too, rather than run off to be sent back.
        let chase = placement.chase_goal(Vec3A::new(20.0, 0.0, 0.0), &positions);
        assert!((chase.x - 4.0).abs() < 0.01, "{chase}");
        assert_eq!(
            placement.chase_goal(Vec3A::new(3.0, 0.0, 0.0), &positions),
            Vec3A::new(3.0, 0.0, 0.0)
        );
        // Close enough to both: stays.
        assert_eq!(
            placement.goal(Vec3A::new(2.0, 0.0, 0.0), &positions, &targets, None, 15.0),
            None
        );
        // A spot behind the enemy that would take it too far from the player isn't taken.
        let both = Placement {
            behind: Some((TANK, 6.0)),
            ..placement
        };
        assert_eq!(
            both.goal(Vec3A::new(2.0, 0.0, 0.0), &positions, &targets, None, 15.0),
            None
        );
    }

    /// A boss's tank: out from under it on its own side, round it from a player in front, else where it stands.
    #[test]
    fn a_tank_holds_its_side() {
        let boss = Vec3A::ZERO;
        let goal = |tank: [f32; 3], player: [f32; 3]| {
            Placement {
                opposite: Some((vec![PLAYER], 6.25)),
                holds_its_side: true,
                ..Default::default()
            }
            .goal(
                Vec3A::from_array(tank),
                &HashMap::from([(PLAYER, Vec3A::from_array(player))]),
                &HashMap::new(),
                Some(boss),
                8.0,
            )
        };
        // At his edge with the player behind him, or beside: it stays.
        assert_eq!(goal([0.0, 0.0, 6.0], [0.0, 0.0, -9.0]), None);
        assert_eq!(goal([0.0, 0.0, 6.0], [9.0, 0.0, 0.0]), None);
        // Under him (Titan over his Paladin at 207 s): straight out the way it's on.
        let out = goal([-0.9, 0.0, 1.2], [3.0, 0.0, -9.0]).unwrap();
        assert!(
            (flat(out, boss) - 6.25).abs() < 0.01 && out.x < 0.0 && out.z > 0.0,
            "{out}"
        );
        // The player before him with it: round to where they aren't.
        let round = goal([0.0, 0.0, 6.0], [2.0, 0.0, 6.0]).unwrap();
        assert!(!Front::of(boss, 0.0, TANK, round).holds(Vec3A::new(2.0, 0.0, 6.0), 0.0));
        assert!(round.x < 0.0, "{round}");
    }

    /// What's before a boss is for whoever holds it.
    #[test]
    fn in_front_of_a_boss() {
        let front = Front::of(Vec3A::ZERO, 3.0, TANK, Vec3A::new(0.0, 0.0, 6.0));
        assert!(front.holds(Vec3A::new(3.0, 0.0, 6.0), 0.0));
        assert!(!front.holds(Vec3A::new(9.0, 0.0, 1.0), 0.0));
        assert!(!front.holds(Vec3A::new(0.0, 0.0, -6.0), 8.0));
        assert!(front.holds(Vec3A::new(0.3, 0.0, -0.3), 0.0));
        // Its holder under it: the way it's turned.
        let under = Front::of(Vec3A::ZERO, 0.0, TANK, Vec3A::new(0.1, 0.0, -0.3));
        assert!(under.holds(Vec3A::new(0.0, 0.0, 6.0), 0.0));
    }

    /// A spot of its own: it goes there and stays, whatever its anchors, and its chases stop there.
    #[test]
    fn holding_a_spot() {
        let (positions, targets) = world();
        let spot = Vec3A::new(5.0, 0.0, 10.0);
        let placement = Placement {
            hold: Some(spot),
            anchors: vec![PLAYER],
            within: 1.0,
            ..Default::default()
        };
        assert!(!placement.is_empty());
        let far = Vec3A::new(20.0, 0.0, 0.0);
        assert_eq!(
            placement.goal(far, &positions, &targets, None, 15.0),
            Some(spot)
        );
        assert_eq!(placement.goal(spot, &positions, &targets, None, 15.0), None);
        assert_eq!(placement.chase_goal(far, &positions), spot);
    }

    /// Off to the boss's side, beyond its edge; round further where that isn't walkable; kept while the boss is in
    /// reach and not too far, given up when it isn't.
    #[test]
    fn a_spot_round_the_boss() {
        let boss = Vec3A::new(0.0, 0.0, 0.0);
        // Facing +z (rotation 0): 90 degrees round is +x.
        let spot = boss_fight_spot(boss, 0.0, 3.5, 90.0, 6.0, |_| true).unwrap();
        assert!((spot.x - 9.5).abs() < 0.01 && spot.z.abs() < 0.01, "{spot}");
        // +x not walkable: the next round is 20 degrees further.
        let spot = boss_fight_spot(boss, 0.0, 3.5, 90.0, 6.0, |at| at.z.abs() > 1.0).unwrap();
        assert!(
            (flat(spot, boss) - 9.5).abs() < 0.01 && spot.z.abs() > 1.0,
            "{spot}"
        );
        assert!(boss_fight_spot(boss, 0.0, 3.5, 90.0, 6.0, |_| false).is_none());

        let spot = Vec3A::new(9.5, 0.0, 0.0);
        assert!(keeps_spot(spot, boss, 3.5, 12.0, 18.5));
        // The boss turned and stepped a few yalms: kept.
        assert!(keeps_spot(
            spot,
            Vec3A::new(-3.0, 0.0, 4.0),
            3.5,
            12.0,
            18.5
        ));
        // Dragged off beyond `keep`, or onto the spot: a new one.
        assert!(!keeps_spot(
            spot,
            Vec3A::new(-9.0, 0.0, 0.0),
            3.5,
            12.0,
            18.5
        ));
        assert!(!keeps_spot(
            spot,
            Vec3A::new(9.0, 0.0, 0.0),
            3.5,
            12.0,
            18.5
        ));
    }
}

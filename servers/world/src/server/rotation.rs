//! Class rotations for NPCs (`Timeline::rotation`): which action an NPC uses next, by its class's rules.
//!
//! The mechanics are the Action sheet's (read at runtime through `GameData::get_action_mechanics`): whether an action
//! is on the GCD (CooldownGroup 58), its recast, and the action it follows in a combo (ActionCombo). The rotation adds
//! what retail's recordings show: the NPC's pace, priorities, how often it re-applies a damage-over-time, which action
//! follows a buff. See `docs/src/fork/combat.md` ("Class rotations").

use std::collections::HashMap;
use std::time::{Duration, Instant};

use kawari::common::{HealsBelow, ObjectId, Rotation, RotationAction};

/// The GCD's recast group in the Action sheet.
pub const GCD_GROUP: u8 = 58;
/// How long a combo stays open after its last step: 30 s since 7.0 (as for players.)
pub const COMBO_WINDOW: Duration = Duration::from_secs(30);
/// An ability isn't used straight after a GCD action, but this long after (weaving, as players do.)
pub const WEAVE_DELAY: Duration = Duration::from_millis(1000);
/// An NPC that has used nothing for this long is out of its fight: the next action begins a new one (`not_before`).
/// The slowest of retail's kits act every 12 s.
pub const FIGHT_OVER_AFTER: Duration = Duration::from_secs(20);

/// An NPC that has used nothing for this long begins its `Rotation::ring` again: X'rhun (The Crimson Duelist) went on where
/// he was 9.4, 9.6 and 10.1 s after his last action, and began again after 13.4 and 25.0 s (Bob's Chronofoil captures
/// 5f05f877 and df31880a); Axe in the Stone's marauder went on after 12.6 (0cafbf61.)
pub const RING_OVER_AFTER: Duration = Duration::from_secs(13);

/// What the Action sheet says about an action, as far as rotations go.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ActionMechanics {
    /// On the GCD (a weaponskill or spell), not an ability.
    pub gcd: bool,
    /// Its recast in seconds.
    pub recast: f32,
    /// The action it follows in a combo (0 for none.)
    pub combo_from: u32,
    /// It's a combo's step (it follows one, or one follows it): only these carry a combo on or break it, as retail's
    /// (a Gunbreaker's Gnashing Fang or Burst Strike between Brutal Shell and Solid Barrel leaves the combo be; retail's
    /// Gunbreakers at 80-89 in Bob's captures used Keen Edge 279 times, Brutal Shell 268 and Solid Barrel 253 with 123
    /// Gnashing Fangs, 75 Burst Strikes and 60 Sonic Breaks among them.)
    pub combo: bool,
}

/// Where an NPC is in its rotation.
#[derive(Debug, Clone, Default)]
pub struct RotationState {
    /// Its last GCD action and when.
    last_gcd: Option<(u32, Instant)>,
    /// The GCD action before that one and when.
    previous_gcd: Option<(u32, Instant)>,
    /// Its last combo step and the one before (`ActionMechanics::combo`): what the last one continues
    /// (`continues_combo`.)
    last_combo: Option<(u32, Instant)>,
    previous_combo: Option<(u32, Instant)>,
    /// When each action was last used.
    used: HashMap<u32, Instant>,
    /// When each action was last used on each target (for `refresh`.)
    used_on: HashMap<(u32, ObjectId), Instant>,
    /// A GCD action that has to come next (an entry's `then`.)
    next: Option<u32>,
    /// When this fight's first action was, and its latest (for `not_before`): a fight is over once the NPC has
    /// used nothing for `FIGHT_OVER_AFTER` (it gave up, was sent home, or the party fell.)
    began: Option<Instant>,
    latest: Option<Instant>,
    /// When it took someone on, while it's fighting (`in_battle`): what `first_uses` count from, and `not_before` till its
    /// first action.
    pulled: Option<Instant>,
    /// An ability was used since the last GCD action.
    weaved: bool,
    /// How many abilities since the last GCD action (party bots' rotation scripts weave up to two.)
    weaves: u8,
    /// When an entry with a `chance` last came due and wasn't used (it waits `every` again from then.) `choose` only
    /// looks, so this is the one thing it notes.
    passed: std::cell::RefCell<HashMap<u32, Instant>>,
    /// Each entry's `not_before` for this fight, drawn from its `first_uses` (by its action, or its slot's first.)
    drawn: std::cell::RefCell<HashMap<u32, f32>>,
    /// Where it is in its `Rotation::ring`: the step to come.
    ring_at: usize,
    /// The last thing it used was a step of its ring that `leads` to the next.
    led: bool,
    /// The one of its `Rotation::gaps` it waits after its last action, drawn as it used it.
    gap: Option<f32>,
}

/// What the NPC's situation is when it's choosing.
pub struct Situation {
    pub now: Instant,
    pub target: ObjectId,
    /// The target's and its own health, in %.
    pub target_hp: f32,
    pub self_hp: f32,
    /// The NPCs on its own side by BNpcBase, one of each (the lowest layout ID), for entries used `on_ally`.
    pub allies: HashMap<u32, ObjectId>,
    /// The living NPCs of its own side other than itself and their health in %, lowest layout ID first, for
    /// entries with `ally_hp_below`.
    pub side: Vec<(ObjectId, f32)>,
    /// One of those it's fighting, picked at random this turn, for entries `at_random_foe`.
    pub random_foe: Option<ObjectId>,
    /// The living players it isn't at war with and their health in %, for entries with `heals_below`.
    pub players: Vec<(ObjectId, f32)>,
    /// Itself.
    pub itself: ObjectId,
    /// The statuses it has, for a `Rotation::ring`'s steps with `unless`.
    pub statuses: Vec<u16>,
}

impl Situation {
    /// The most hurt of those a heal is for (`HealsBelow`), if anyone is hurt that much.
    fn most_hurt(&self, below: HealsBelow) -> Option<ObjectId> {
        let players = self
            .players
            .iter()
            .filter(|(_, health)| *health < below.players);
        let itself = (self.itself, self.self_hp);
        let side = std::iter::once(&itself)
            .chain(self.side.iter())
            .filter(|(_, health)| *health < below.side);
        players
            .chain(side)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(who, _)| *who)
    }

    /// Whom an entry is used on: its ally for one `on_ally`, the first hurt one for one with `ally_hp_below` (no one
    /// while none is that hurt), otherwise the NPC's target.
    pub fn target_for(&self, entry: &RotationAction) -> Option<ObjectId> {
        if entry.at_random_foe {
            return self.random_foe.or(Some(self.target));
        }
        if let Some(below) = entry.heals_below {
            return self.most_hurt(below);
        }
        if let Some(below) = entry.ally_hp_below {
            return self
                .side
                .iter()
                .find(|(_, health)| *health < below)
                .map(|(ally, _)| *ally);
        }
        match entry.on_ally {
            Some(base) => self.allies.get(&base).copied(),
            None => Some(self.target),
        }
    }
}

/// One of `members` by their `weight` (1 when not given), `roll` from 0 to 1.
pub fn pick_by_weight(members: &[&RotationAction], roll: f32) -> Option<u32> {
    let weight = |entry: &RotationAction| entry.weight.unwrap_or(1.0).max(0.0);
    let total: f32 = members.iter().map(|entry| weight(entry)).sum();
    let mut left = roll * total;
    for entry in members {
        left -= weight(entry);
        if left < 0.0 {
            return Some(entry.action);
        }
    }
    members.last().map(|entry| entry.action)
}

impl RotationState {
    /// The action to use now, if any.
    pub fn choose(
        &self,
        rotation: &Rotation,
        situation: &Situation,
        mechanics: &mut impl FnMut(u32) -> Option<ActionMechanics>,
    ) -> Option<u32> {
        let now = situation.now;
        let pace_seconds = self.gap.unwrap_or(rotation.pace);
        let pace = Duration::from_secs_f32(pace_seconds.max(0.5));
        if !rotation.ring.is_empty()
            && self
                .latest
                .is_some_and(|latest| now.duration_since(latest) < pace)
        {
            return None;
        }
        let gcd_ready = self
            .last_gcd
            .is_none_or(|(_, at)| now.duration_since(at) >= pace);
        // Abilities go between GCD actions: never before the first one (an NPC opens with a weaponskill or spell.)
        let can_weave = !self.weaved
            && self
                .last_gcd
                .is_some_and(|(_, at)| now.duration_since(at) >= WEAVE_DELAY);

        // A buff's follow-up comes first, as soon as the GCD allows.
        if let Some(next) = self.next {
            return gcd_ready.then_some(next);
        }
        // A kit with nothing on the GCD (NPC actions in no recast group, such as the corsair thaumaturges' Fire, 966)
        // isn't woven between GCD actions it doesn't have: each action goes when its own cooldown allows, at most
        // once per `pace`. Kept to the weaving rule, they never acted (Bob's bundle of 2026-10-22; retail cast Fire
        // every 3.1 s.)
        let no_gcd = !rotation
            .actions
            .iter()
            .any(|entry| mechanics(entry.action).is_some_and(|action| action.gcd));

        // (Nor before what a ring's step leads to.)
        let actions = if self.led {
            &[][..]
        } else {
            &rotation.actions[..]
        };
        for entry in actions {
            let Some(action) = mechanics(entry.action) else {
                continue;
            };
            // One used on an ally waits for that ally to be there.
            let Some(target) = situation.target_for(entry) else {
                continue;
            };
            if !no_gcd && (action.gcd && !gcd_ready || !action.gcd && !can_weave) {
                continue;
            }
            // Its own cooldown: `every`, or the recast for abilities and for GCD actions with a longer one.
            let cooldown = if no_gcd {
                Some(entry.every.unwrap_or(action.recast.max(pace_seconds)))
            } else {
                entry
                    .every
                    .or((!action.gcd || action.recast > pace_seconds).then_some(action.recast))
            };
            // Counted from the last use of it, or of any entry of its `slot`, or the last time it came due and its
            // `chance` passed it by.
            let last = rotation
                .actions
                .iter()
                .filter(|other| {
                    other.action == entry.action
                        || (entry.slot.is_some() && other.slot == entry.slot)
                })
                .filter_map(|other| self.used.get(&other.action))
                .chain(self.passed.borrow().get(&entry.action))
                .max()
                .copied();
            if let Some(cooldown) = cooldown
                && last.is_some_and(|at| {
                    now.duration_since(at) < Duration::from_secs_f32(cooldown.max(0.0))
                })
            {
                continue;
            }
            if let Some(refresh) = entry.refresh
                && self.used_on.get(&(entry.action, target)).is_some_and(|at| {
                    now.duration_since(*at) < Duration::from_secs_f32(refresh.max(0.0))
                })
            {
                continue;
            }
            // The next step of a combo only follows the step before it, when the NPC has that step at all: retail's
            // NPCs use a combo's later steps on their own when their kit lacks the step before (Underneath the
            // Sultantree's stranger: Rage of Halone, whose ActionCombo is Riot Blade, without Riot Blade.)
            if action.gcd
                && action.combo_from != 0
                && rotation
                    .actions
                    .iter()
                    .any(|other| other.action == action.combo_from)
            {
                let continues = self.last_gcd.is_some_and(|(last, at)| {
                    last == action.combo_from && now.duration_since(at) <= COMBO_WINDOW
                });
                if !continues {
                    continue;
                }
            }
            let age = if entry.first_uses.is_empty() {
                self.fight_age(now)
            } else {
                self.pull_age(now)
            };
            if self
                .wait_for(rotation, entry)
                .is_some_and(|seconds| age < Duration::from_secs_f32(seconds.max(0.0)))
            {
                continue;
            }
            if entry
                .target_hp_below
                .is_some_and(|below| situation.target_hp >= below)
            {
                continue;
            }
            if entry
                .self_hp_below
                .is_some_and(|below| situation.self_hp >= below)
            {
                continue;
            }
            if let Some(chance) = entry.chance
                && fastrand::f32() >= chance
            {
                self.passed.borrow_mut().insert(entry.action, now);
                continue;
            }
            // One of its slot's, at random by weight (those with someone to go on.)
            if entry.slot.is_some() {
                let members: Vec<&RotationAction> = rotation
                    .actions
                    .iter()
                    .filter(|other| {
                        // (Nor one whose own `not_before` hasn't come: The Crimson Duelist's imps' first is always 511.)
                        other.slot == entry.slot
                            && situation.target_for(other).is_some()
                            && other.not_before.is_none_or(|seconds| {
                                self.fight_age(now) >= Duration::from_secs_f32(seconds.max(0.0))
                            })
                    })
                    .collect();
                return Some(pick_by_weight(&members, fastrand::f32()).unwrap_or(entry.action));
            }
            return Some(entry.action);
        }
        self.ring_step(rotation, situation)
            .map(|at| rotation.ring[at].action)
    }

    /// The step of its `Rotation::ring` that comes next, those its statuses pass over left out.
    fn ring_step(&self, rotation: &Rotation, situation: &Situation) -> Option<usize> {
        let steps = rotation.ring.len();
        let from = if self
            .latest
            .is_some_and(|latest| situation.now.duration_since(latest) >= RING_OVER_AFTER)
        {
            0
        } else {
            self.ring_at
        };
        (0..steps).map(|step| (from + step) % steps).find(|at| {
            rotation.ring[*at]
                .unless
                .is_none_or(|status| !situation.statuses.contains(&status))
        })
    }

    /// Notes that `action` was the ring's next: the step after it comes then. (One of `actions` leaves it where it was.)
    fn note_ring(&mut self, rotation: &Rotation, action: u32, now: Instant) {
        let steps = rotation.ring.len();
        self.led = false;
        if steps == 0 || rotation.actions.iter().any(|entry| entry.action == action) {
            return;
        }
        if self
            .latest
            .is_some_and(|latest| now.duration_since(latest) >= RING_OVER_AFTER)
        {
            self.ring_at = 0;
        }
        if let Some(at) = (0..steps)
            .map(|step| (self.ring_at + step) % steps)
            .find(|at| rotation.ring[*at].action == action)
        {
            let step = &rotation.ring[at];
            self.led = step.leads;
            self.ring_at = if step.again.is_some_and(|chance| fastrand::f32() < chance) {
                0
            } else {
                (at + 1) % steps
            };
        }
    }

    /// How far into its fight `entry` waits: one of its `first_uses`, drawn once a fight (the same for its slot), or
    /// its `not_before`.
    pub fn wait_for(&self, rotation: &Rotation, entry: &RotationAction) -> Option<f32> {
        if entry.first_uses.is_empty() {
            return entry.not_before;
        }
        let key = entry
            .slot
            .as_ref()
            .and_then(|slot| {
                rotation
                    .actions
                    .iter()
                    .find(|other| other.slot.as_ref() == Some(slot))
            })
            .map_or(entry.action, |first| first.action);
        Some(
            *self
                .drawn
                .borrow_mut()
                .entry(key)
                .or_insert_with(|| fastrand::choice(&entry.first_uses).copied().unwrap_or(0.0)),
        )
    }

    /// Whether it's fighting someone, told every turn: the fight begins as it takes them on and is over as it gives up,
    /// and the next draws each `first_uses` again.
    pub fn in_battle(&mut self, fighting: bool, now: Instant) {
        if !fighting {
            self.pulled = None;
        } else if self.pulled.is_none() {
            self.pulled = Some(now);
            self.drawn.borrow_mut().clear();
        }
    }

    /// How old its fight is: the time since the first action of it, or since it took someone on till then. (An NPC whose
    /// every action waited for a time in its fight never used one, the fight only beginning with an action: 39 kinds, from
    /// Sastasha to Master Musosai's axes; Bob's run of 2026-12-29.)
    pub fn fight_age(&self, now: Instant) -> Duration {
        match (self.began, self.latest) {
            (Some(began), Some(latest)) if now.duration_since(latest) < FIGHT_OVER_AFTER => {
                now.duration_since(began)
            }
            _ => self.since_pull(now),
        }
    }

    /// The time since it took someone on (retail's first uses were measured from there), or since its first action where
    /// nobody says when that was.
    fn pull_age(&self, now: Instant) -> Duration {
        if self.pulled.is_some() {
            self.since_pull(now)
        } else {
            self.fight_age(now)
        }
    }

    fn since_pull(&self, now: Instant) -> Duration {
        self.pulled
            .map_or(Duration::ZERO, |pulled| now.duration_since(pulled))
    }

    /// When it last used `action`.
    pub fn used_at(&self, action: u32) -> Option<Instant> {
        self.used.get(&action).copied()
    }

    /// Its last GCD action and when.
    pub fn last_gcd(&self) -> Option<(u32, Instant)> {
        self.last_gcd
    }

    /// Abilities used since its last GCD action.
    pub fn weaves(&self) -> u8 {
        self.weaves
    }

    /// Its last combo step and when (GCD actions outside combos leave it be.)
    pub fn last_combo(&self) -> Option<(u32, Instant)> {
        self.last_combo
    }

    /// Whether its last combo step, `action`, carries on a combo from `combo_from` (the step before it, within
    /// `COMBO_WINDOW`), so it gets the step's combo potency as a player's would. The choice is noted (`record`) before
    /// the action goes off, so the step before is the combo step before the last.
    pub fn continues_combo(&self, action: u32, combo_from: u32, now: Instant) -> bool {
        combo_from != 0
            && self.last_combo.is_some_and(|(last, _)| last == action)
            && self.previous_combo.is_some_and(|(previous, at)| {
                previous == combo_from && now.duration_since(at) <= COMBO_WINDOW
            })
    }

    /// Notes that `action` was used on `target`.
    pub fn record(
        &mut self,
        rotation: &Rotation,
        action: u32,
        target: ObjectId,
        now: Instant,
        mechanics: Option<ActionMechanics>,
    ) {
        self.note_ring(rotation, action, now);
        if self
            .latest
            .is_none_or(|latest| now.duration_since(latest) >= FIGHT_OVER_AFTER)
        {
            self.began = Some(now);
            // A new fight: each `first_uses` is drawn again (as it took them on, when that's known.)
            if self.pulled.is_none() {
                self.drawn.borrow_mut().clear();
            }
        }
        // (Not for an ability between two of its weaponskills or spells: the wait is from one of those to the next.)
        let between = self.last_gcd.is_some() && mechanics.is_some_and(|m| !m.gcd);
        if !between || !rotation.ring.is_empty() {
            let own = rotation
                .actions
                .iter()
                .find(|entry| entry.action == action && !entry.gaps.is_empty())
                .map_or(&rotation.gaps, |entry| &entry.gaps);
            self.gap = fastrand::choice(own).copied();
        }
        self.latest = Some(now);
        self.used.insert(action, now);
        self.used_on.insert((action, target), now);
        let gcd = mechanics.is_some_and(|m| m.gcd);
        if gcd && mechanics.is_some_and(|m| m.combo) {
            self.previous_combo = self.last_combo;
            self.last_combo = Some((action, now));
        }
        if gcd {
            self.previous_gcd = self.last_gcd;
            self.last_gcd = Some((action, now));
            self.weaved = false;
            self.weaves = 0;
        } else {
            self.weaved = true;
            self.weaves = self.weaves.saturating_add(1);
        }
        // (What had to come next has, on the GCD or not: a kit with nothing on it would use its follow-up for ever, The
        // Reason Roaille's 535 after its 538.)
        if self.next == Some(action) {
            self.next = None;
        }
        if let Some(then) = rotation
            .actions
            .iter()
            .find(|entry| entry.action == action)
            .and_then(|entry| entry.then)
        {
            self.next = Some(then);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kawari::common::RotationAction;

    // A lancer, the way Miraudont fights: Life Surge (ability, 45 s) then Vorpal Thrust; Leg Sweep (ability, 20 s);
    // True Thrust -> Vorpal Thrust as the combo; a GCD every 3 s.
    const TRUE_THRUST: u32 = 75;
    const VORPAL_THRUST: u32 = 78;
    const LEG_SWEEP: u32 = 82;
    const LIFE_SURGE: u32 = 83;
    const THUNDER: u32 = 144;

    fn mechanics(action: u32) -> Option<ActionMechanics> {
        Some(match action {
            TRUE_THRUST => ActionMechanics {
                gcd: true,
                recast: 2.5,
                combo_from: 0,
                combo: true,
            },
            VORPAL_THRUST => ActionMechanics {
                gcd: true,
                recast: 2.5,
                combo_from: TRUE_THRUST,
                combo: true,
            },
            LEG_SWEEP => ActionMechanics {
                gcd: false,
                recast: 20.0,
                combo_from: 0,
                combo: false,
            },
            LIFE_SURGE => ActionMechanics {
                gcd: false,
                recast: 45.0,
                combo_from: 0,
                combo: false,
            },
            THUNDER => ActionMechanics {
                gcd: true,
                recast: 2.5,
                combo_from: 0,
                combo: false,
            },
            _ => return None,
        })
    }

    fn lancer() -> Rotation {
        Rotation {
            pace: 3.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![
                RotationAction {
                    action: LIFE_SURGE,
                    then: Some(VORPAL_THRUST),
                    ..Default::default()
                },
                RotationAction {
                    action: LEG_SWEEP,
                    ..Default::default()
                },
                RotationAction {
                    action: VORPAL_THRUST,
                    ..Default::default()
                },
                RotationAction {
                    action: TRUE_THRUST,
                    ..Default::default()
                },
            ],
        }
    }

    /// Runs the rotation for `seconds`, acting every half second like the server, and returns what it used when.
    fn simulate(rotation: &Rotation, seconds: u64) -> Vec<(f32, u32)> {
        let start = Instant::now();
        let mut state = RotationState::default();
        let mut used = Vec::new();
        for tick in 0..seconds * 2 {
            let now = start + Duration::from_millis(tick * 500);
            let situation = Situation {
                now,
                target: ObjectId(1),
                target_hp: 100.0,
                self_hp: 100.0,
                allies: HashMap::new(),
                side: Vec::new(),
                random_foe: None,
                players: Vec::new(),
                itself: ObjectId(0),
                statuses: Vec::new(),
            };
            if let Some(action) = state.choose(rotation, &situation, &mut mechanics) {
                state.record(rotation, action, ObjectId(1), now, mechanics(action));
                used.push((tick as f32 / 2.0, action));
            }
        }
        used
    }

    #[test]
    fn combo_follows_its_step_and_abilities_weave() {
        let used = simulate(&lancer(), 12);
        let actions: Vec<u32> = used.iter().map(|(_, a)| *a).collect();
        // True Thrust opens (Vorpal can't without it), then Life Surge and Leg Sweep are woven in a second after GCD
        // actions, and Life Surge's follow-up is Vorpal Thrust, which then can't repeat until True Thrust again.
        assert_eq!(actions[0], TRUE_THRUST);
        assert_eq!(actions[1], LIFE_SURGE);
        assert_eq!(actions[2], VORPAL_THRUST);
        assert!(actions.contains(&LEG_SWEEP));
        for pair in actions.windows(2) {
            assert!(!(pair[0] == VORPAL_THRUST && pair[1] == VORPAL_THRUST));
        }
        // GCD actions are 3 s apart.
        let gcds: Vec<f32> = used
            .iter()
            .filter(|(_, a)| mechanics(*a).unwrap().gcd)
            .map(|(t, _)| *t)
            .collect();
        for pair in gcds.windows(2) {
            assert!(pair[1] - pair[0] >= 3.0, "{gcds:?}");
        }
        // One ability between two GCD actions at most, and a second after the GCD.
        for (i, (t, a)) in used.iter().enumerate() {
            if !mechanics(*a).unwrap().gcd {
                let before = used[..i]
                    .iter()
                    .rev()
                    .find(|(_, b)| mechanics(*b).unwrap().gcd)
                    .unwrap();
                assert!(t - before.0 >= 1.0);
                assert!(mechanics(used[i - 1].1).unwrap().gcd);
            }
        }
    }

    #[test]
    fn a_combo_step_knows_it_continues_one() {
        let rotation = lancer();
        let start = Instant::now();
        let mut state = RotationState::default();
        state.record(
            &rotation,
            TRUE_THRUST,
            ObjectId(1),
            start,
            mechanics(TRUE_THRUST),
        );
        assert!(!state.continues_combo(TRUE_THRUST, 0, start));
        let later = start + Duration::from_secs(3);
        // An ability between doesn't break it.
        state.record(
            &rotation,
            LIFE_SURGE,
            ObjectId(1),
            later,
            mechanics(LIFE_SURGE),
        );
        state.record(
            &rotation,
            VORPAL_THRUST,
            ObjectId(1),
            later,
            mechanics(VORPAL_THRUST),
        );
        assert!(state.continues_combo(VORPAL_THRUST, TRUE_THRUST, later));
        // Too long after its step, it doesn't.
        let mut late = RotationState::default();
        late.record(
            &rotation,
            TRUE_THRUST,
            ObjectId(1),
            start,
            mechanics(TRUE_THRUST),
        );
        let much_later = start + COMBO_WINDOW + Duration::from_secs(1);
        late.record(
            &rotation,
            VORPAL_THRUST,
            ObjectId(1),
            much_later,
            mechanics(VORPAL_THRUST),
        );
        assert!(!late.continues_combo(VORPAL_THRUST, TRUE_THRUST, much_later));
    }

    #[test]
    fn combo_step_without_its_step_stands_alone() {
        // Without True Thrust in its kit, Vorpal Thrust is used on its own, every GCD.
        let rotation = Rotation {
            pace: 3.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![RotationAction {
                action: VORPAL_THRUST,
                ..Default::default()
            }],
        };
        let used = simulate(&rotation, 10);
        assert!(used.len() >= 3, "{used:?}");
        assert!(used.iter().all(|(_, a)| *a == VORPAL_THRUST));
    }

    #[test]
    fn a_kit_without_gcd_actions_still_acts() {
        // Only an ability (Leg Sweep, 20 s recast) and a 3 s pace: it's used every time its recast allows, from the
        // start, as the corsair thaumaturges' Fire (no recast group) is on retail.
        let rotation = Rotation {
            pace: 3.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![RotationAction {
                action: LEG_SWEEP,
                ..Default::default()
            }],
        };
        let used = simulate(&rotation, 45);
        let times: Vec<f32> = used.iter().map(|(t, _)| *t).collect();
        assert_eq!(times, vec![0.0, 20.0, 40.0], "{used:?}");
        // With `every`, that instead.
        let rotation = Rotation {
            pace: 3.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![RotationAction {
                action: LEG_SWEEP,
                every: Some(3.0),
                ..Default::default()
            }],
        };
        assert_eq!(simulate(&rotation, 10).len(), 4);
    }

    #[test]
    fn abilities_wait_for_their_recast() {
        let used = simulate(&lancer(), 60);
        let sweeps: Vec<f32> = used
            .iter()
            .filter(|(_, a)| *a == LEG_SWEEP)
            .map(|(t, _)| *t)
            .collect();
        assert!(sweeps.len() >= 2);
        for pair in sweeps.windows(2) {
            assert!(pair[1] - pair[0] >= 20.0);
        }
        let surges = used.iter().filter(|(_, a)| *a == LIFE_SURGE).count();
        assert_eq!(surges, 2); // at 0 and 45 s
    }

    #[test]
    fn refresh_waits_per_target_and_hp_conditions() {
        let rotation = Rotation {
            pace: 2.5,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![
                RotationAction {
                    action: THUNDER,
                    refresh: Some(18.0),
                    ..Default::default()
                },
                RotationAction {
                    action: TRUE_THRUST,
                    ..Default::default()
                },
            ],
        };
        let used = simulate(&rotation, 45);
        let thunders: Vec<f32> = used
            .iter()
            .filter(|(_, a)| *a == THUNDER)
            .map(|(t, _)| *t)
            .collect();
        // Re-applied on the first GCD slot (every 2.5 s) once 18 s have passed.
        assert_eq!(thunders, vec![0.0, 20.0, 40.0]);

        // A new target gets it straight away.
        let start = Instant::now();
        let mut state = RotationState::default();
        state.record(&rotation, THUNDER, ObjectId(1), start, mechanics(THUNDER));
        let later = start + Duration::from_secs(3);
        let on_other = Situation {
            now: later,
            target: ObjectId(2),
            target_hp: 100.0,
            self_hp: 100.0,
            allies: HashMap::new(),
            side: Vec::new(),
            random_foe: None,
            players: Vec::new(),
            itself: ObjectId(0),
            statuses: Vec::new(),
        };
        assert_eq!(
            state.choose(&rotation, &on_other, &mut mechanics),
            Some(THUNDER)
        );
        let on_same = Situation {
            now: later,
            target: ObjectId(1),
            target_hp: 100.0,
            self_hp: 100.0,
            allies: HashMap::new(),
            side: Vec::new(),
            random_foe: None,
            players: Vec::new(),
            itself: ObjectId(0),
            statuses: Vec::new(),
        };
        assert_eq!(
            state.choose(&rotation, &on_same, &mut mechanics),
            Some(TRUE_THRUST)
        );

        let finisher = Rotation {
            pace: 2.5,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![RotationAction {
                action: TRUE_THRUST,
                target_hp_below: Some(20.0),
                ..Default::default()
            }],
        };
        let state = RotationState::default();
        let healthy = Situation {
            now: start,
            target: ObjectId(1),
            target_hp: 50.0,
            self_hp: 100.0,
            allies: HashMap::new(),
            side: Vec::new(),
            random_foe: None,
            players: Vec::new(),
            itself: ObjectId(0),
            statuses: Vec::new(),
        };
        assert_eq!(state.choose(&finisher, &healthy, &mut mechanics), None);
        let low = Situation {
            now: start,
            target: ObjectId(1),
            target_hp: 10.0,
            self_hp: 100.0,
            allies: HashMap::new(),
            side: Vec::new(),
            random_foe: None,
            players: Vec::new(),
            itself: ObjectId(0),
            statuses: Vec::new(),
        };
        assert_eq!(
            state.choose(&finisher, &low, &mut mechanics),
            Some(TRUE_THRUST)
        );
    }
    #[test]
    fn a_heal_waits_for_its_time_and_an_ally_hurt_enough() {
        // Castrum Meridianum's BNpcBase 14574 and its heal (29178), three uses in five retail runs (Bob's Chronofoil
        // captures 9ba7d981, 6320ae56 and deea324c): begun 43.3 to 45.3 s after its first cast though allies were at
        // 6 to 8 % from 25 s, on allies at 9, 21 and 31 % (the last with another at 23 %: the lowest layout ID below
        // half, not the most hurt); the others stood at 59 % and more.
        // Thunder stands in for the heal: the test's mechanics know it as a spell.
        const HEAL: u32 = THUNDER;
        let rotation = Rotation {
            pace: 3.1,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![
                RotationAction {
                    action: HEAL,
                    ally_hp_below: Some(50.0),
                    not_before: Some(43.0),
                    every: Some(43.0),
                    ..Default::default()
                },
                RotationAction {
                    action: TRUE_THRUST,
                    ..Default::default()
                },
            ],
        };
        let start = Instant::now();
        let with = |after: f32, side: &[(u32, f32)]| Situation {
            now: start + Duration::from_secs_f32(after),
            target: ObjectId(1),
            target_hp: 100.0,
            self_hp: 100.0,
            allies: HashMap::new(),
            side: side.iter().map(|(id, hp)| (ObjectId(*id), *hp)).collect(),
            random_foe: None,
            players: Vec::new(),
            itself: ObjectId(0),
            statuses: Vec::new(),
        };
        let mut state = RotationState::default();
        // Its spell each turn (3.2 s apart here, clear of rounding), an ally at 7 % or not.
        let mut at = 0.0;
        while at < 43.0 {
            let situation = with(at, &[(7, 31.0), (8, 7.0)]);
            assert_eq!(
                state.choose(&rotation, &situation, &mut mechanics),
                Some(TRUE_THRUST),
                "at {at}"
            );
            state.record(
                &rotation,
                TRUE_THRUST,
                ObjectId(1),
                situation.now,
                mechanics(TRUE_THRUST),
            );
            at += 3.2;
        }
        // The next turn (past 43 s): nobody below half, so its spell is still what's chosen...
        let situation = with(at, &[(7, 59.0), (8, 50.0)]);
        assert_eq!(
            state.choose(&rotation, &situation, &mut mechanics),
            Some(TRUE_THRUST)
        );
        assert_eq!(situation.target_for(&rotation.actions[0]), None);
        // ...and with two below, the heal on the first of them, not the most hurt.
        let situation = with(at, &[(6, 80.0), (7, 31.0), (8, 23.0)]);
        assert_eq!(
            state.choose(&rotation, &situation, &mut mechanics),
            Some(HEAL)
        );
        assert_eq!(
            situation.target_for(&rotation.actions[0]),
            Some(ObjectId(7))
        );
        state.record(&rotation, HEAL, ObjectId(7), situation.now, mechanics(HEAL));
        // Not again in the 19 s retail's went on fighting with allies at 3 to 34 %.
        let situation = with(at + 18.6, &[(8, 3.0)]);
        assert_eq!(
            state.choose(&rotation, &situation, &mut mechanics),
            Some(TRUE_THRUST)
        );
        // A fight later (nothing used for FIGHT_OVER_AFTER, as after the party fell), the wait is from its start.
        let situation = with(at + 120.0, &[(8, 3.0)]);
        assert_eq!(state.fight_age(situation.now), Duration::ZERO);
        assert_eq!(
            state.choose(&rotation, &situation, &mut mechanics),
            Some(TRUE_THRUST)
        );
    }
    #[test]
    fn a_slot_is_one_turn_for_its_entries() {
        // Castrum Meridianum's 14578: 29181 or 29182 every 17.2 s, one of them each time (retail's five runs), between
        // its weaponskills. Two entries with an `every` of their own came twice as often.
        let rotation = Rotation {
            pace: 3.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![
                RotationAction {
                    action: LEG_SWEEP,
                    every: Some(17.0),
                    slot: Some("area".to_string()),
                    ..Default::default()
                },
                RotationAction {
                    action: LIFE_SURGE,
                    every: Some(17.0),
                    slot: Some("area".to_string()),
                    weight: Some(3.0),
                    ..Default::default()
                },
                RotationAction {
                    action: TRUE_THRUST,
                    ..Default::default()
                },
            ],
        };
        let used = simulate(&rotation, 69);
        let slot: Vec<f32> = used
            .iter()
            .filter(|(_, action)| *action != TRUE_THRUST)
            .map(|(at, _)| *at)
            .collect();
        // A turn every 17 s from the first weave, never two in one.
        assert_eq!(slot.len(), 4, "{used:?}");
        assert!(slot.windows(2).all(|pair| pair[1] - pair[0] >= 17.0));
        // By weight: 1 to 3.
        let only = |action| RotationAction {
            action,
            weight: Some(if action == LIFE_SURGE { 3.0 } else { 1.0 }),
            ..Default::default()
        };
        let (sweep, surge) = (only(LEG_SWEEP), only(LIFE_SURGE));
        assert_eq!(pick_by_weight(&[&sweep, &surge], 0.2), Some(LEG_SWEEP));
        assert_eq!(pick_by_weight(&[&sweep, &surge], 0.3), Some(LIFE_SURGE));
        assert_eq!(pick_by_weight(&[&sweep, &surge], 0.99), Some(LIFE_SURGE));
    }

    #[test]
    fn first_uses_vary_from_npc_to_npc_and_fight_to_fight() {
        // Castrum Meridianum's 14570 first cast 29171 anywhere from 14 to 43 s in (five retail runs); each NPC draws
        // one of retail's times each fight, not all the same second.
        let rotation = Rotation {
            pace: 3.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![
                RotationAction {
                    action: LEG_SWEEP,
                    every: Some(73.0),
                    first_uses: vec![14.0, 26.0, 40.0],
                    ..Default::default()
                },
                RotationAction {
                    action: TRUE_THRUST,
                    ..Default::default()
                },
            ],
        };
        let mut firsts = std::collections::BTreeSet::new();
        for _ in 0..40 {
            let first = simulate(&rotation, 60)
                .iter()
                .find(|(_, action)| *action == LEG_SWEEP)
                .map(|(at, _)| *at)
                .unwrap();
            // Its first weave once the drawn time has come (the fight counts from its first action at 0.)
            assert!(
                [14.0, 26.0, 40.0]
                    .iter()
                    .any(|t| first >= *t && first < t + 3.5),
                "{first}"
            );
            firsts.insert(first as u32);
        }
        assert!(
            firsts.len() > 1,
            "every NPC began at the same second: {firsts:?}"
        );
        // The same NPC keeps its draw through the fight, and a slot shares one.
        let state = RotationState::default();
        let slotted = RotationAction {
            slot: Some("area".to_string()),
            ..rotation.actions[0].clone()
        };
        let other = RotationAction {
            action: LIFE_SURGE,
            ..slotted.clone()
        };
        let both = Rotation {
            pace: 3.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![slotted.clone(), other.clone()],
        };
        let drawn = state.wait_for(&both, &slotted);
        for _ in 0..10 {
            assert_eq!(state.wait_for(&both, &slotted), drawn);
            assert_eq!(state.wait_for(&both, &other), drawn);
        }
        // Without `first_uses`, its `not_before`.
        let plain = RotationAction {
            not_before: Some(43.0),
            ..Default::default()
        };
        assert_eq!(state.wait_for(&both, &plain), Some(43.0));
    }

    /// Master Musosai's axes have two actions, 720 and 474, one turn between them, first used 4.8 to 8.7 s after the pull.
    /// In Bob's run of 2026-12-29 neither axe used either in 14 s: the fight began with an action, and the only ones waited
    /// for the fight.
    #[test]
    fn what_all_waits_for_the_fight_begins_from_the_pull() {
        let entry = |action| RotationAction {
            action,
            every: Some(10.6),
            slot: Some("axe".to_string()),
            first_uses: vec![4.8, 7.0, 8.7],
            ..Default::default()
        };
        let rotation = Rotation {
            pace: 2.5,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![entry(LEG_SWEEP), entry(LIFE_SURGE)],
        };
        let start = Instant::now();
        let mut state = RotationState::default();
        let mut used = Vec::new();
        for tick in 0..120u64 {
            let now = start + Duration::from_millis(tick * 500);
            // It stands about for 5 s first, which counts for nothing.
            state.in_battle(tick >= 10, now);
            if tick < 10 {
                continue;
            }
            let situation = Situation {
                now,
                target: ObjectId(1),
                target_hp: 100.0,
                self_hp: 100.0,
                allies: HashMap::new(),
                side: Vec::new(),
                random_foe: None,
                players: Vec::new(),
                itself: ObjectId(0),
                statuses: Vec::new(),
            };
            if let Some(action) = state.choose(&rotation, &situation, &mut mechanics) {
                state.record(&rotation, action, ObjectId(1), now, mechanics(action));
                used.push(tick as f32 / 2.0 - 5.0);
            }
        }
        assert!((4.8..=9.5).contains(&used[0]), "{used:?}");
        assert!(used.len() >= 4, "{used:?}");
        assert!(
            used.windows(2).all(|pair| pair[1] - pair[0] >= 10.6),
            "{used:?}"
        );
    }

    #[test]
    fn a_chance_passed_by_waits_its_every_again() {
        // Castrum Meridianum's 14577 and 29175: about half of them cast it once in a fight. When the roll passes it by,
        // it waits `every` as if it had been used.
        let never = Rotation {
            pace: 3.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![
                RotationAction {
                    action: LEG_SWEEP,
                    every: Some(50.0),
                    chance: Some(0.0),
                    ..Default::default()
                },
                RotationAction {
                    action: TRUE_THRUST,
                    ..Default::default()
                },
            ],
        };
        assert!(
            simulate(&never, 120)
                .iter()
                .all(|(_, action)| *action == TRUE_THRUST)
        );
        let always = Rotation {
            actions: vec![
                RotationAction {
                    chance: Some(1.0),
                    ..never.actions[0].clone()
                },
                never.actions[1].clone(),
            ],
            ..never
        };
        let sweeps = simulate(&always, 120)
            .iter()
            .filter(|(_, action)| *action == LEG_SWEEP)
            .count();
        assert_eq!(sweeps, 3);
        // Passed by now, it isn't due again for `every`.
        let state = RotationState::default();
        let start = Instant::now();
        let situation = |now| Situation {
            now,
            target: ObjectId(1),
            target_hp: 100.0,
            self_hp: 100.0,
            allies: HashMap::new(),
            side: Vec::new(),
            random_foe: None,
            players: Vec::new(),
            itself: ObjectId(0),
            statuses: Vec::new(),
        };
        let passed = Rotation {
            pace: 3.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![never.actions[0].clone()],
        };
        assert_eq!(
            state.choose(&passed, &situation(start), &mut mechanics),
            None
        );
        let mut certain = passed.clone();
        certain.actions[0].chance = Some(1.0);
        assert_eq!(
            state.choose(
                &certain,
                &situation(start + Duration::from_secs(30)),
                &mut mechanics
            ),
            None
        );
        assert_eq!(
            state.choose(
                &certain,
                &situation(start + Duration::from_secs(51)),
                &mut mechanics
            ),
            Some(LEG_SWEEP)
        );
    }

    #[test]
    fn a_bombardment_goes_on_one_of_those_it_fights() {
        // Castrum Meridianum's BNpcBase 14572 and its 29176: once, 43.3 to 46.4 s into its fight, on the spot one of
        // the party stood on, the tank's or another's (nine uses in five retail runs; Bob's mark of 2026-11-20.)
        let entry = RotationAction {
            action: THUNDER,
            at_random_foe: true,
            not_before: Some(43.0),
            ..Default::default()
        };
        let mut situation = Situation {
            now: Instant::now(),
            target: ObjectId(1),
            target_hp: 100.0,
            self_hp: 100.0,
            allies: HashMap::new(),
            side: Vec::new(),
            random_foe: Some(ObjectId(7)),
            players: Vec::new(),
            itself: ObjectId(0),
            statuses: Vec::new(),
        };
        assert_eq!(situation.target_for(&entry), Some(ObjectId(7)));
        // Nobody else picked (no one on its list yet): its target.
        situation.random_foe = None;
        assert_eq!(situation.target_for(&entry), Some(ObjectId(1)));
        // Any other entry goes on its target as before.
        situation.random_foe = Some(ObjectId(7));
        let plain = RotationAction {
            action: TRUE_THRUST,
            ..Default::default()
        };
        assert_eq!(situation.target_for(&plain), Some(ObjectId(1)));
    }

    #[test]
    fn on_ally_waits_for_the_ally_and_goes_on_it() {
        // The Akoman's drain on a yodomi (quest battle 17): first while one is out, otherwise its usual action.
        const YODOMI: u32 = 1710;
        let rotation = Rotation {
            pace: 2.5,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![
                RotationAction {
                    action: THUNDER,
                    on_ally: Some(YODOMI),
                    every: Some(26.0),
                    ..Default::default()
                },
                RotationAction {
                    action: TRUE_THRUST,
                    ..Default::default()
                },
            ],
        };
        let state = RotationState::default();
        let start = Instant::now();
        let alone = Situation {
            now: start,
            target: ObjectId(1),
            target_hp: 100.0,
            self_hp: 100.0,
            allies: HashMap::new(),
            side: Vec::new(),
            random_foe: None,
            players: Vec::new(),
            itself: ObjectId(0),
            statuses: Vec::new(),
        };
        assert_eq!(
            state.choose(&rotation, &alone, &mut mechanics),
            Some(TRUE_THRUST)
        );
        let with_yodomi = Situation {
            allies: HashMap::from([(YODOMI, ObjectId(7))]),
            side: Vec::new(),
            random_foe: None,
            players: Vec::new(),
            itself: ObjectId(0),
            statuses: Vec::new(),
            ..alone
        };
        assert_eq!(
            state.choose(&rotation, &with_yodomi, &mut mechanics),
            Some(THUNDER)
        );
        assert_eq!(
            with_yodomi.target_for(&rotation.actions[0]),
            Some(ObjectId(7))
        );
        assert_eq!(
            with_yodomi.target_for(&rotation.actions[1]),
            Some(ObjectId(1))
        );
    }

    /// The Reason Roaille's colossus (BNpcBase 3510): nothing of its on the GCD, one of its specials every 10.6 s, and
    /// 535 straight after each 538, once (it used 535 for ever.)
    #[test]
    fn a_follow_up_off_the_gcd_comes_once() {
        let off_the_gcd = |_| {
            Some(ActionMechanics {
                gcd: false,
                recast: 6.0,
                combo_from: 0,
                combo: false,
            })
        };
        let rotation = Rotation {
            pace: 2.0,
            ring: Vec::new(),
            gaps: Vec::new(),
            actions: vec![RotationAction {
                action: 538,
                every: Some(10.6),
                then: Some(535),
                ..Default::default()
            }],
        };
        let mut state = RotationState::default();
        let start = Instant::now();
        let mut used = Vec::new();
        for half_second in 0..44 {
            let situation = Situation {
                now: start + Duration::from_millis(500 * half_second),
                target: ObjectId(1),
                target_hp: 100.0,
                self_hp: 100.0,
                allies: HashMap::new(),
                side: Vec::new(),
                random_foe: None,
                players: Vec::new(),
                itself: ObjectId(0),
                statuses: Vec::new(),
            };
            let mut mechanics = off_the_gcd;
            if let Some(action) = state.choose(&rotation, &situation, &mut mechanics) {
                used.push(action);
                state.record(
                    &rotation,
                    action,
                    situation.target,
                    situation.now,
                    off_the_gcd(action),
                );
            }
        }
        assert_eq!(used, vec![538, 535, 538, 535]);
    }

    /// Axe in the Stone's conjurer (quest battle 25, BNpcBase 713), her timeline's own rotation: each wait between two
    /// spells is one of retail's (Bob's Chronofoil captures 0cafbf61 and e0ec7ded), not the same each time.
    #[test]
    fn gaps_are_retails_one_drawn_each_time() {
        let path = format!(
            "{}/../../resources/timelines/QB25Conjurer_713.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let timeline: kawari::common::Timeline =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let rotation = timeline.rotation.unwrap();
        let gcd = Some(ActionMechanics {
            gcd: true,
            recast: 2.5,
            ..Default::default()
        });
        let start = Instant::now();
        let mut state = RotationState::default();
        let (mut waits, mut last) = (Vec::new(), None);
        for tick in 0..2000 {
            let at = tick as f32 * 0.1;
            let now = start + Duration::from_secs_f32(at);
            let situation = Situation {
                now,
                target: ObjectId(9),
                target_hp: 100.0,
                self_hp: 100.0,
                allies: HashMap::new(),
                side: Vec::new(),
                random_foe: None,
                players: vec![(ObjectId(1), if last.is_none() { 60.0 } else { 100.0 })],
                itself: ObjectId(2),
                statuses: Vec::new(),
            };
            let Some(action) = state.choose(&rotation, &situation, &mut |_| gcd) else {
                continue;
            };
            // The player hurt: her Cure first.
            assert_eq!(action == 120, last.is_none(), "{at}");
            state.record(&rotation, action, ObjectId(9), now, gcd);
            if let Some(last) = last {
                waits.push(at - last);
            }
            last = Some(at);
        }
        for wait in &waits {
            assert!(
                rotation.gaps.iter().any(|gap| (gap - wait).abs() < 0.11),
                "{wait}"
            );
        }
        let spread = |from: f32, to: f32| waits.iter().any(|wait| (from..to).contains(wait));
        assert!(spread(3.0, 4.5) && spread(5.0, 6.5) && spread(7.0, 8.5));
    }

    /// The Crimson Duelist's X'rhun (quest battle 161, BNpcBase 6798), his timeline's own rotation: his eight in retail's
    /// order (Bob's Chronofoil capture 5f05f877 of 2026-12-27), his heal in between when someone's hurt, and the spell
    /// that gives him his Dualcast passed over when the heal gave it.
    #[test]
    fn a_ring_goes_round_in_its_order_with_heals_between() {
        let path = format!(
            "{}/../../resources/timelines/QB161Xrhun_6798.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let timeline: kawari::common::Timeline =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut rotation = timeline.rotation.unwrap();
        // (Never again from the start, here: `a_ring_begins_again_as_often_as_retails` has that.)
        rotation.ring.iter_mut().for_each(|step| step.again = None);
        let start = Instant::now();
        let player = ObjectId(1);
        let xrhun = ObjectId(2);
        let mut state = RotationState::default();
        let mut mechanics = |_: u32| Some(ActionMechanics::default());
        let mut turn = |at: f32, player_hp: f32, self_hp: f32, dualcast: bool| {
            let now = start + Duration::from_secs_f32(at);
            let situation = Situation {
                now,
                target: ObjectId(9),
                target_hp: 100.0,
                self_hp,
                allies: HashMap::new(),
                side: Vec::new(),
                random_foe: None,
                players: vec![(player, player_hp)],
                itself: xrhun,
                statuses: if dualcast { vec![1249] } else { Vec::new() },
            };
            let action = state.choose(&rotation, &situation, &mut mechanics)?;
            let on = rotation
                .actions
                .iter()
                .find(|entry| entry.action == action)
                .and_then(|entry| situation.target_for(entry))
                .unwrap_or(situation.target);
            state.record(&rotation, action, on, now, None);
            Some((action, on.0))
        };
        // Once round (his Dualcast on after each 7874.)
        for (at, action) in [
            (0.0, 7874),
            (4.1, 7875),
            (6.2, 7874),
            (10.2, 7876),
            (12.3, 7877),
            (14.4, 7878),
            (16.4, 7879),
            (18.5, 7880),
        ] {
            let dualcast = matches!(action, 7875 | 7876);
            assert_eq!(turn(at, 100.0, 100.0, dualcast), Some((action, 9)), "{at}");
        }
        // Not sooner than his pace.
        assert_eq!(turn(19.0, 100.0, 100.0, false), None);
        // At 61 % he fights on, and what 7874 makes instant comes next though the player is hurt by then.
        assert_eq!(turn(20.6, 61.0, 100.0, false), Some((7874, 9)));
        assert_eq!(turn(24.7, 53.8, 100.0, true), Some((7875, 9)));
        // Then a heal, and with its Dualcast 7876 at once, no 7874 first.
        assert_eq!(turn(26.8, 52.3, 100.0, false), Some((7882, 1)));
        assert_eq!(turn(30.9, 52.3, 100.0, true), Some((7876, 9)));
        assert_eq!(turn(35.0, 100.0, 47.5, false), Some((7882, 2)));
        assert_eq!(turn(39.1, 100.0, 53.5, true), Some((7877, 9)));
        assert_eq!(turn(45.2, 100.0, 53.5, false), Some((7878, 9)));
        // 9.6 s between two enemies and he goes on; 13.4 s and he begins again.
        assert_eq!(turn(54.8, 100.0, 100.0, false), Some((7879, 9)));
        assert_eq!(turn(68.2, 100.0, 100.0, false), Some((7874, 9)));
    }

    /// After his 7876 X'rhun begins again about three times in ten, and only then (8 of 28 in Bob's Chronofoil
    /// captures 5f05f877, df31880a and 60bb0f75.)
    #[test]
    fn a_ring_begins_again_as_often_as_retails() {
        let path = format!(
            "{}/../../resources/timelines/QB161Xrhun_6798.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let timeline: kawari::common::Timeline =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let rotation = timeline.rotation.unwrap();
        let start = Instant::now();
        let mut state = RotationState::default();
        let mut used = Vec::new();
        for turn in 0..8000 {
            let now = start + Duration::from_secs_f32(turn as f32 * 2.1);
            let situation = Situation {
                now,
                target: ObjectId(9),
                target_hp: 100.0,
                self_hp: 100.0,
                allies: HashMap::new(),
                side: Vec::new(),
                random_foe: None,
                players: Vec::new(),
                itself: ObjectId(2),
                statuses: Vec::new(),
            };
            let action = state
                .choose(&rotation, &situation, &mut |_| {
                    Some(ActionMechanics::default())
                })
                .unwrap();
            state.record(&rotation, action, situation.target, now, None);
            used.push(action);
        }
        let after = |action: u32| {
            used.windows(2)
                .filter(move |pair| pair[0] == action)
                .map(|pair| pair[1])
                .collect::<Vec<_>>()
        };
        let choices = after(7876);
        let again = choices.iter().filter(|next| **next == 7874).count();
        assert!(choices.iter().all(|next| [7874, 7877].contains(next)));
        let share = again as f32 / choices.len() as f32;
        assert!((0.22..0.38).contains(&share), "{share}");
        for (action, next) in [(7877, 7878), (7878, 7879), (7879, 7880), (7880, 7874)] {
            assert!(after(action).iter().all(|one| *one == next), "{action}");
        }
    }

    /// The Crimson Duelist's imps (BNpcBase 6785) wait by what they did: 8.0 s after a 510, 8.8 to 12.6 after a 511
    /// (Bob's Chronofoil captures 5f05f877, df31880a and 60bb0f75.)
    #[test]
    fn an_action_has_waits_of_its_own() {
        let path = format!(
            "{}/../../resources/timelines/QB161Imp_6785.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let timeline: kawari::common::Timeline =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let rotation = timeline.rotation.unwrap();
        let now = Instant::now();
        for _ in 0..50 {
            let mut state = RotationState::default();
            state.record(&rotation, 510, ObjectId(1), now, None);
            assert_eq!(state.gap, Some(8.0));
            state.record(&rotation, 511, ObjectId(1), now, None);
            assert!((8.8..=12.6).contains(&state.gap.unwrap()));
        }
    }
}

use std::collections::BTreeMap;

use serde_derive::{Deserialize, Serialize};

/// A JSON file that appends an existing (and usually empty) LGB.
///
/// These can only add gathering points for now.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct Timeline {
    /// Which action is used for the auto-attack. Index into the Action Excel sheet.
    pub autoattack_action_id: u32,
    /// Its auto-attack while it has a status, by status ID: retail's Shiva (the Akh Afah Amphitheatre (Hard)) swung
    /// 2459 while Frost Brand (527) was on her, 2463 with Frost Blade (526) and 2458 with neither, 21 of 21 (Bob's
    /// Chronofoil capture d47efb6a of 2026-12-24.)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub autoattacks_with: BTreeMap<u16, u32>,
    /// Whether the timeline always plays.
    pub timeline_always_plays: bool,
    /// The timeline points.
    pub timepoints: Vec<Timepoint>,
    /// The points' times count from the NPC's pull (its first target), to the half second, and each action is used
    /// when due whether its target is in reach or not, as retail's bosses keep their schedule: the Copperbell Mines'
    /// Kottos cast at 5.2, 15.3, 29.6 and 39.1 s from its pull in all three of Bob's runs, however long it stood
    /// before. Otherwise they count from its spawn in whole seconds, used only when in reach (upstream's.)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_pull: bool,
    /// With `from_pull`: after each timed action its clock stands still for one of these seconds, drawn at random, so all
    /// that follows comes that much later. Retail's NPCs wait a time of their own and then 2 s more or not: Master
    /// Musosai's Beroald (quest battle 157, BNpcBase 7852) used his 9502 9.3 s after his 9501 three times and 11.3 s nine
    /// times, and the next 9501 10.0 s after it three times and 12.05 three times (Bob's Chronofoil captures 5f05f877,
    /// df31880a and 60bb0f75 of 2026-12-27, four pulls); The Crimson Duelist's hound (6778) its 3245 7.0 or 9.1 s apart.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lingers: Vec<f32>,
    /// With `from_pull`: where on its clock a fight begins, in seconds, one of these drawn at random each fight (0 when
    /// there are none): the same hound used its 3245 three times, twice or once before its first 7873.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub starts: Vec<f32>,
    /// A series of actions (to play in sequence) on death.
    #[serde(default)]
    pub on_death: Vec<TimepointData>,
    /// How close (in yalms) this NPC gets to its target before attacking, e.g. further away for casters.
    #[serde(default = "default_attack_range")]
    pub attack_range: f32,
    /// How fast this NPC runs, in yalms a second, when that isn't the ordinary enemy's 6 (`npc_behavior`'s
    /// `NPC_RUN_SPEED`): retail's ActorMove speed byte, in tenths. Shiva's 12 (The Akh Afah Amphitheatre (Hard), 249 of
    /// 250 moves in Bob's Chronofoil captures d47efb6a, 0053823a and 6064cd09); most bosses' 9 or 6.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_speed: Option<f32>,
    /// How far off, in yalms, this NPC notices another NPC it is at war with, whichever way it faces, when that is further
    /// than any enemy notices (`npc_behavior`'s `AGGRO_RANGE`): retail's guards at FATE 466 (BNpcBase 1668) took on enemies
    /// that came within 30 to 32 yalms (seven of seven from their posts, Bob's Chronofoil capture d38c4cc8 of
    /// 2026-12-30), FATE 227's (1152) at 18 to 20 (four, e0ec7ded.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notices_at: Option<f32>,
    /// How much this NPC's auto-attack hits players for on retail, by its level (an average, before critical hits.)
    /// Its other actions hit for this times their potency / 100. Levels in between or beyond are scaled by how
    /// ordinary enemies' health grows. Without any, NPC damage is worked out from its stats instead.
    #[serde(default)]
    pub damage_to_players: BTreeMap<u8, f32>,
    /// What this NPC's actions did on retail, by action ID: the average damage (or healing, for a heal) to a player
    /// and to another NPC, as Kawari Recorder's recording of a duty shows it. When there's one for the action and the
    /// kind of target, the hit is scaled to it (then varied, missed, parried or critical like any NPC hit), whatever
    /// the action's script and the NPC's stats would give. This is how allies and enemies in quest battles hurt (and
    /// heal) each other the way they do on retail.
    #[serde(default)]
    pub recorded_amounts: BTreeMap<u32, RecordedAmount>,
    /// This NPC's hitbox radius in yalms (as Kawari Recorder reads it on retail.) Its area attacks reach this much
    /// further, since they're measured from the edge of its hitbox.
    #[serde(default)]
    pub hitbox_radius: f32,
    /// The animation lock retail's ActionEffect carried for each of this NPC's actions, by action ID (the same every
    /// use: Bob's Copperbell Mines captures, e.g. 2.1 for its bosses' attacks, 2.3 or 2.4 for some trash abilities, 1.1
    /// for the helpers' markers). Its auto-attack is 0.1 unless it's here (Leviathan's 1853: 2.1, all 107 in Bob's
    /// Chronofoil captures 1890bb0c, 2f153964 and a992d4c2); an action not here gets a player's lock.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub animation_locks: BTreeMap<u32, f32>,
    /// How this NPC fights with its class's actions, instead of (or as well as) fixed timepoints: see `Rotation`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<Rotation>,
    /// What this NPC shouts with its actions, by action ID: see `Shouts`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shouts: BTreeMap<u32, Shouts>,
    /// Where (x, y, z) this NPC fights from once pulled: it walks there and stays, turning to whom it fights and acting
    /// on them from there, its timeline's actions too, never chasing anyone. Retail's Magitek Vanguard F-1 (Castrum
    /// Meridianum's second boss) walked to its arena's middle in the 3 s after its pull and never moved again, every
    /// cast and auto-attack from there (Bob's Chronofoil capture 281f92fb); Kawari's chased the bots out of its arena
    /// (Bob's marks of 2026-11-22, "he needs to be in center of arena".) `questkit chronofoil --spots` finds the ones
    /// that did in the captures (walked to their arena's middle and held it) and fails where a timeline lacks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fights_from: Option<[f32; 3]>,
    /// This NPC never moves or turns: it fights from where it was put, facing where it was put. Retail's Proto Ultima
    /// arm units in the Praetorium (BNpcBase 14566) sent no ActorMove from their spawn to their fall, their 29185 and
    /// 29186 and auto-attacks all from there (Bob's Chronofoil capture 35e30205, all four); Kawari's walked about after
    /// the party (Bob's mark of 2026-11-26, "should stay in place").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fixed: bool,
    /// When this NPC auto-attacks, as retail's did, instead of every 3 s from its pull: see `AutoAttackClock`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_attack: Option<AutoAttackClock>,
    /// What this NPC does as its health runs out, before it dies: see `DyingAction`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dying_action: Option<DyingAction>,
    /// The action that is the end of it whenever it uses it: see `DyingAction`. (Killed before it, it dies as anyone.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends_with: Option<DyingAction>,
}

/// An action an NPC uses itself as its health runs out, its death coming after. Retail's Gyre Spumes (The Whorleater
/// (Hard), BNpcBase 2693) burst with 1871 the moment each fell, from itself: SetMode `[2, 2]`, the AoeEffect8 and SetMode
/// `[2, 2]` again in the same instant, then its death animation (ActorControl 14 and SetMode `[2, 0]`) 3.02 s later
/// (3.02 to 3.03, Defeated 2.08 s after that, as any death); 28 of 28 in Bob's Chronofoil captures 1890bb0c, 2f153964
/// and a992d4c2. Kawari's died at once and a hidden helper burst for it.
///
/// Or one it dies of whatever its health (`Timeline::ends_with`): SetMode `[2, 2]` with the ActionEffect, then the same
/// death. The Crimson Duelist's summoner (quest battle 161, BNpcBase 6782) at 84 % of his health 1.07 s after his 7871,
/// and what its hound spat (6784) 3.02 and 3.04 s after its 7872 (Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Default)]
pub struct DyingAction {
    pub action: u32,
    /// Seconds from the action to its death.
    pub death_after: f32,
}

/// An NPC's auto-attacks on retail's clock. Retail's Leviathan (The Whorleater (Hard), Bob's Chronofoil captures
/// 1890bb0c, 2f153964 and a992d4c2) swung at his tank 2.1 s after taking the party on and every 5.08 s after (41 of
/// 41 between two of them, 5.03 to 5.14 but for three), and his other actions put the next one off by their own time
/// (2.54 s after 2165, seven of seven; 11.0 after he came up with 1860); Kawari's swung every 3 s from 9 s in.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Default)]
pub struct AutoAttackClock {
    /// Seconds between two auto-attacks.
    pub every: f32,
    /// Seconds from taking someone on to the first (`every` when not given.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<f32>,
    /// Seconds from the first to the second, anywhere between these two (`every` when not given): retail's archers shoot the
    /// moment they take someone on, all together, and then each on a clock of its own. Master Musosai's four (quest battle
    /// 157) in four pulls: 0.18 to 3.0 s after the first, then every 3.03 s, sixteen of sixteen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second: Option<[f32; 2]>,
    /// Seconds from this NPC's use of an action (by ID, its effect) to its next auto-attack. Its other actions leave
    /// the clock as it was; a director that keeps a boss's specials on its own clock sets the next one itself
    /// (`director:auto_attack_in`.)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub after: BTreeMap<u32, f32>,
}

/// The lines an NPC shouts as it uses one of its actions, as retail sent them: ActorControl 73 `[line]` from the NPC,
/// in the same instant as the action's ActionEffect (Bob's Chronofoil captures: 26 actions of 22 BNpcBases, all the
/// quest battles' and Sastasha's). Retail's went through a list in order, one line per use, then said nothing: Into a
/// Copper Hell's pugilist said 1351 with its first Snap Punch and 1352 with its second in each of seven runs; Biggs
/// (657) said 1354, 2300 and 1355 with his first three uses of 21. The line is an index the client reads its text
/// from, so no game text is here.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Default)]
pub struct Shouts {
    /// The line for each use in turn (the first use's first); 0 says nothing that time (Garibald, BNpcBase 891, said
    /// his with his fifth Heavy Swing, in the one capture of it.)
    pub lines: Vec<u32>,
    /// The last line is said with every use after it too (Sastasha's captain said 1350 with every use of 1000.)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat_last: bool,
}

impl Shouts {
    /// The line said with the `nth` use (1 for the first), if any.
    pub fn line(&self, nth: u32) -> Option<u32> {
        let index = nth.checked_sub(1)? as usize;
        let line = match self.lines.get(index) {
            Some(line) => *line,
            None if self.repeat_last => *self.lines.last()?,
            None => 0,
        };
        (line != 0).then_some(line)
    }
}

/// A class rotation: which actions an NPC uses, in priority order, by the class's own rules. The mechanics come from
/// the Action sheet at runtime (whether an action is on the GCD, its recast, the action it follows in a combo), so an
/// entry is usually just an action ID; the rest is what retail's recordings show (`questkit battle` writes these.)
///
/// Each time the NPC can act, the first entry that's ready is used:
/// * a weaponskill or spell (CooldownGroup 58) when `pace` seconds have passed since its last one, only as the next
///   step of its combo (right after its ActionCombo, within 15 s) if it has one;
/// * an ability (off the GCD) once its recast (or `every`) has passed, at most one between two GCD actions;
/// * `refresh`: not again on the same target for that long (a damage-over-time or debuff, re-applied as it wears off);
/// * `then`: the GCD action that has to follow this one (Life Surge, then Vorpal Thrust);
/// * `target_hp_below` / `self_hp_below`: only then (in %);
/// * `not_before`: only once its fight is that old;
/// * `on_ally` / `ally_hp_below`: on one of its own side, while there is one.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct Rotation {
    /// Seconds between this NPC's weaponskills and spells. NPCs act far less often than players (retail's quest battle
    /// allies use one every 3-12 s); questkit reads it from a recording.
    #[serde(default = "default_pace")]
    pub pace: f32,
    pub actions: Vec<RotationAction>,
    /// The actions it goes through one after another, round and round, whatever their recasts (`pace` and its
    /// animation locks space them); `actions` come first, each by its own rules. The Crimson Duelist's X'rhun (quest
    /// battle 161, BNpcBase 6798): 7874, 7875, 7874, 7876, 7877, 7878, 7879, 7880 and again, his place kept over the
    /// 9.6 s between one enemy and the next and begun again after 13.4 s (Bob's Chronofoil capture 5f05f877 of
    /// 2026-12-27: 10 of the 11 times he came to the choice.)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ring: Vec<RingStep>,
    /// Retail's times from one of these to the next, in seconds: the NPC takes one at random each time, in place of
    /// `pace`. Retail's NPCs wait a time of their own and then as many times 2 s more as they please: Axe in the
    /// Stone's conjurer (quest battle 25, BNpcBase 713) began her spells 3.6, 5.6 or 7.6 s apart, its big megalocrabs
    /// (957) their 567 6.4 or 8.4 (Bob's Chronofoil captures 0cafbf61 and e0ec7ded.) Waits for someone to fight are
    /// left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gaps: Vec<f32>,
}

/// One step of a `Rotation::ring`.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Default)]
pub struct RingStep {
    pub action: u32,
    /// Passed over while it has this status: the spell a Red Mage casts for its Dualcast (1249) when another cast (a
    /// heal) has given it already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unless: Option<u16>,
    /// The step after it comes next whatever `Rotation::actions` say: the spell X'rhun's Dualcast makes instant, though
    /// the player stood at 53.8 % or he at 49.8 and his heal was ready (Bob's Chronofoil captures 5f05f877 and df31880a.)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub leads: bool,
    /// How often the ring begins again after it instead of going on: X'rhun after his 7876, 8 times of 28 in those two
    /// and 60bb0f75, which neither where he stood, anyone's health nor the mana explains.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again: Option<f32>,
}

/// Whom a heal is for: whoever is the most hurt of the players below `players` % of their health, and of its own side,
/// itself among them, below `side` %.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Copy, Default)]
pub struct HealsBelow {
    pub players: f32,
    pub side: f32,
}

fn default_pace() -> f32 {
    2.5
}

/// One entry of a `Rotation`.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Default)]
pub struct RotationAction {
    pub action: u32,
    /// Use it at most this often, in seconds (instead of its recast.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<f32>,
    /// Not again on the same target for this many seconds (its status's duration, less a little.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh: Option<f32>,
    /// The GCD action that must come next.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_hp_below: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub self_hp_below: Option<f32>,
    /// Use it on a living NPC of this BNpcBase on its own side (the lowest layout ID of them) instead of its target, and
    /// only while there is one: the Akoman's drain (1127) on the yodomi that feed it in quest battle 17 (Bob's
    /// Chronofoil capture df6f5af9.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_ally: Option<u32>,
    /// Use it on a living NPC of its own side (not itself) that's below this % of its health instead of its target
    /// (the lowest layout ID of them), and only while there is one. Castrum Meridianum's BNpcBase 14574 and its heal
    /// (29178), three uses in five retail runs: on allies at 9, 21 and 31 % of their health, the last with another
    /// at 23 % (so not the most hurt; each time the lowest layout ID of those below half), and none of the others,
    /// at 59 % and more (Bob's Chronofoil captures 9ba7d981, 6320ae56 and deea324c, 2026-11-17 to 19.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ally_hp_below: Option<f32>,
    /// Use it on whoever is hurt enough, the players and itself among them (`HealsBelow`), and only while someone is.
    /// X'rhun's 7882 (as `Rotation::ring`): on the player at 57, 53, 52, 52, 51, 43 and 31 % as it began and never as
    /// he chose with them at 58 % or more; on himself at 35 % and less, never at 47.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heals_below: Option<HealsBelow>,
    /// Not until its fight is this many seconds old (from its first action of it). The same heal began 43.3, 43.4
    /// and 45.3 s after the NPC's first cast, in the first of its spell's turns from 43 s on, though allies had been
    /// at 6 to 8 % from 25 s (the two that lived 42 and 45 s never used it.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_before: Option<f32>,
    /// On one of those it's fighting, at random (its enmity list), instead of its target: a ground area aimed where
    /// they stand as it begins. Castrum Meridianum's BNpcBase 14572 and its 29176 (a 2.7 s cast on a spot), nine uses
    /// in five retail runs, each on the spot a member of the party stood on (0.0 to 0.1 yalms off), the tank's or
    /// another's, 0.8 to 8.9 yalms from the caster (Bob's Chronofoil captures af05916c, 9ba7d981, 50e72631, 6320ae56
    /// and deea324c; Bob's mark of 2026-11-20: they should be "cannon bombardment", not at a set place.)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub at_random_foe: bool,
    /// Retail's first uses of it after the pull, in seconds (one per NPC that used it): each fight the NPC takes one of
    /// them at random as its `not_before`, so those of a kind don't all begin at the same second. Castrum Meridianum's
    /// 14570 first cast 29171 at 14.0, 16.2, 26.0, 33.4, 36.6, 37.6, 40.1 and 42.8 s in five retail runs (`questkit
    /// rates`); with one `not_before` (35, the median) every 14570 began it at 35 s (Bob, 2026-11-21: "can you have
    /// every caster of a kind vary like retail does").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub first_uses: Vec<f32>,
    /// Entries with the same `slot` are one turn between them: it comes every `every` (counted from the last use of
    /// any of them), and one of them is used then, at random by `weight`. Castrum Meridianum's BNpcBase 14578, 14663
    /// and 14664 cast 29181 or 29182 (29183 or 29184) every 17.2 s, which of the two at random (all five retail runs,
    /// `questkit rates`): with an `every` of its own each, both came, twice as often as retail's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot: Option<String>,
    /// How likely this entry of its `slot` is to be the one used (1 when not given.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<f32>,
    /// How likely it is to be used each time it comes due (0 to 1): when not, it waits `every` again as if it had been.
    /// Castrum Meridianum's packs of three 14577 cast 29175 once by one of the three in most runs (7 of 15 lives in
    /// five retail runs, `questkit rates`), not once by each.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chance: Option<f32>,
    /// What it uses on itself right before this one, in order, `LEAD_IN_EVERY` apart: a ninja's mudras before the
    /// ninjutsu they make. The Reason Roaille's three ninjas (BNpcBases 3512 and 3513): Jin, Chi and Ten (2263, 2261,
    /// 2259) then 9445, Chi and Ten then Katon (2266), Ten and Chi then Raiton (2267), 0.31 s from each to the next
    /// (Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of 2026-12-25.) For one with no cast.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lead_in: Vec<u32>,
    /// What it waits after this one, in place of its `Rotation::gaps`: The Crimson Duelist's imps (BNpcBase 6785) went on
    /// 8.0 s after their 510 (five of five) and 8.8 to 12.6 after their 511, a cast (Bob's Chronofoil captures 5f05f877,
    /// df31880a and 60bb0f75.)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gaps: Vec<f32>,
    /// Where the numbers came from (ignored by the server.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

/// Seconds from one of an entry's `lead_in` to the next, and from the last to the action itself.
pub const LEAD_IN_EVERY: f32 = 0.31;

/// See `Timeline::recorded_amounts`.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Default)]
pub struct RecordedAmount {
    /// The average amount against players.
    #[serde(default)]
    pub players: Option<f32>,
    /// The average amount against other NPCs.
    #[serde(default)]
    pub npcs: Option<f32>,
    /// The average against players by the NPC's level, for a kind met at several levels: the tainted earth sprite
    /// (BNpcBase 294) hit for 7 at level 5 in Trial by Earth and 20 at level 20 in Sylphie's Trials (Bob's Chronofoil
    /// capture b23b91ef). Its level's comes first, then `players`, then the nearest level's.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub players_by_level: BTreeMap<u8, f32>,
    /// The same against other NPCs, for a kind met at several levels: FATEs' guards (BNpcBase 1668) swung for 37 at level
    /// 30, 54 at 37 and 82 at 45 (Bob's captures.) Its level's comes first, then `npcs`, then the nearest level's.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub npcs_by_level: BTreeMap<u8, f32>,
    /// For an attack that's weaker the further from the caster it lands: what it did to players at distances from
    /// the caster's middle (yalms, amount), in order; between two the amount goes straight from one to the other,
    /// beyond the first or last it's theirs. Every hit (on a player or an NPC) is its recorded amount times this
    /// amount over `players`. The Navel's Titan's Geocrush (651), from the arena's middle: 991 at 4.7 yalms, 367 at 22
    /// (17 hits on players in Bob's three runs fitted to a line, 1161 − 36.1 per yalm.)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_distance: Vec<(f32, f32)>,
    /// For an attack whose damage is split evenly among everyone it hits (a stack marker): how many it hit when these
    /// amounts were recorded, each amount one share. Each of those it hits takes the amount times this over how many
    /// it hit: alone, the whole. The Praetorium's second boss's Augmented Shatter (28477; the guide: "the damage is
    /// shared between all players in the AoE"): all four of the party in each of Bob's retail casts (capture 35e30205).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_by: Option<u32>,
    /// For an attack that knocks back those it hits: its Knockback sheet row (the action's script sends it; this is
    /// for those who see it coming: a party bot gets where the throw keeps it on the floor, `party_bot::braced_spot`.)
    /// The Praetorium's second boss's Augmented Suffering (28476): row 156, 12 yalms from him in the middle; retail's
    /// party stood 1.7 to 8.5 yalms from him as it hit (Bob's capture 35e30205), inside the 20-yalm ring after it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knockback: Option<u16>,
}

impl RecordedAmount {
    /// How much of the recorded amount lands `distance` yalms from the caster (`by_distance`): 1 without.
    pub fn distance_factor(&self, distance: f32) -> f32 {
        let (Some(players), Some(first), Some(last)) = (
            self.players,
            self.by_distance.first(),
            self.by_distance.last(),
        ) else {
            return 1.0;
        };
        if players <= 0.0 {
            return 1.0;
        }
        let amount = if distance <= first.0 {
            first.1
        } else if distance >= last.0 {
            last.1
        } else {
            self.by_distance
                .windows(2)
                .find(|pair| distance <= pair[1].0)
                .map(|pair| {
                    let ((near, near_amount), (far, far_amount)) = (pair[0], pair[1]);
                    if far - near <= f32::EPSILON {
                        far_amount
                    } else {
                        near_amount + (far_amount - near_amount) * (distance - near) / (far - near)
                    }
                })
                .unwrap_or(last.1)
        };
        amount / players
    }
}

impl Timeline {
    /// What it swings with now, these statuses on it (`autoattacks_with`.)
    pub fn autoattack_with(&self, mut statuses: impl Iterator<Item = u16>) -> u32 {
        statuses
            .find_map(|status| self.autoattacks_with.get(&status).copied())
            .unwrap_or(self.autoattack_action_id)
    }

    /// Whether an action is its auto-attack, whatever status it goes with.
    pub fn is_autoattack(&self, action_id: u32) -> bool {
        self.autoattack_action_id == action_id
            || self
                .autoattacks_with
                .values()
                .any(|with| *with == action_id)
    }

    /// What retail's recording says this NPC's `action_id` does to a player (`to_player`) or another NPC, if known.
    pub fn recorded_amount(&self, action_id: u32, to_player: bool) -> Option<f32> {
        let recorded = self.recorded_amounts.get(&action_id)?;
        if to_player {
            recorded.players
        } else {
            recorded.npcs
        }
    }

    /// How much of each hit's recorded amount an attack split among those it hits does when it hits `hits` of them
    /// (`RecordedAmount::shared_by`): 1 for one that isn't split.
    pub fn share_factor(&self, action_id: u32, hits: usize) -> f32 {
        match self
            .recorded_amounts
            .get(&action_id)
            .and_then(|recorded| recorded.shared_by)
        {
            Some(by) if hits > 0 => by as f32 / hits as f32,
            _ => 1.0,
        }
    }

    /// `recorded_amount` for an NPC of `level`: against players, its level's `players_by_level` when there is one.
    pub fn recorded_amount_at(&self, action_id: u32, to_player: bool, level: u8) -> Option<f32> {
        let recorded = self.recorded_amounts.get(&action_id)?;
        // An NPC target with no amount of its own recorded is hit as a player was: across the timelines with both,
        // what an action did to NPCs was a median 0.98 of what it did to players. Without it the hit went unscaled,
        // 2.4-2.8 times as hard: In the Eyes of Gods and Men's wyvern's auto-attack on the gladiator did 229 where it
        // did 96 to players (Bob's bundle 20261110-095652.)
        let nearest = |by_level: &BTreeMap<u8, f32>| {
            by_level
                .iter()
                .min_by_key(|(recorded, _)| (**recorded as i32 - level as i32).abs())
                .map(|(_, amount)| *amount)
        };
        if !to_player && (recorded.npcs.is_some() || !recorded.npcs_by_level.is_empty()) {
            return recorded
                .npcs_by_level
                .get(&level)
                .copied()
                .or(recorded.npcs)
                .or_else(|| nearest(&recorded.npcs_by_level));
        }
        if let Some(amount) = recorded.players_by_level.get(&level) {
            return Some(*amount);
        }
        recorded
            .players
            .or_else(|| nearest(&recorded.players_by_level))
    }

    /// How much of `action_id`'s recorded amount lands `distance` yalms from this NPC (`RecordedAmount::by_distance`.)
    pub fn distance_factor(&self, action_id: u32, distance: f32) -> f32 {
        self.recorded_amounts
            .get(&action_id)
            .map(|recorded| recorded.distance_factor(distance))
            .unwrap_or(1.0)
    }

    /// The average auto-attack damage this NPC does to players at `level`, if it's known.
    ///
    /// `health_at` is ordinary enemies' health by level, used to scale from the nearest recorded level.
    pub fn auto_attack_damage(
        &self,
        level: u8,
        health_at: impl Fn(u8) -> Option<u32>,
    ) -> Option<f32> {
        if let Some(damage) = self.damage_to_players.get(&level) {
            return Some(*damage);
        }

        let (nearest, damage) = self
            .damage_to_players
            .iter()
            .min_by_key(|(recorded, _)| (**recorded as i32 - level as i32).abs())?;
        let ratio = health_at(level)? as f32 / health_at(*nearest)? as f32;
        Some(damage * ratio)
    }
}

fn default_attack_range() -> f32 {
    crate::common::MINIMUM_PATHFINDING_DISTANCE
}

impl Timeline {
    /// Duration of the entire timeline in seconds.
    pub fn duration(&self) -> i32 {
        let mut duration = 0;
        for point in &self.timepoints {
            duration = duration.max(point.time as i32);
        }

        duration
    }

    /// Returns all points happening at the specified time, if any.
    pub fn points_at(&self, point: i32) -> Vec<&Timepoint> {
        self.timepoints
            .iter()
            .filter(|x| x.time == point as f32)
            .collect()
    }

    /// A `from_pull` timeline's points due in the tick from `from` up to (not including) `to` seconds after the pull:
    /// each at its `time`, then every `every` seconds after it if it repeats.
    pub fn points_between(&self, from: f32, to: f32) -> Vec<&Timepoint> {
        self.points_between_after(from, to, None)
    }

    /// Where on its clock a fight begins (`starts`), `roll` from 0 to 1.
    pub fn start(&self, roll: f32) -> f32 {
        drawn(&self.starts, roll)
    }

    /// How long its clock stands still after a timed action (`lingers`), `roll` from 0 to 1.
    pub fn linger(&self, roll: f32) -> f32 {
        drawn(&self.lingers, roll)
    }

    /// `points_between` for the clock started by `anchor` (an action with `restarts`; `None` is the pull.)
    pub fn points_between_after(&self, from: f32, to: f32, anchor: Option<u32>) -> Vec<&Timepoint> {
        self.timepoints
            .iter()
            .filter(|point| {
                point.hp_below.is_none() && point.struck_for.is_none() && point.after == anchor
            })
            .filter(|point| match point.every {
                Some(every) if every > 0.0 => {
                    let since = (from - point.time).max(0.0);
                    let next = point.time + (since / every).ceil() * every;
                    next >= from && next < to
                }
                _ => point.time >= from && point.time < to,
            })
            .collect()
    }
}

/// One of `times` (0 when there are none), `roll` from 0 to 1.
fn drawn(times: &[f32], roll: f32) -> f32 {
    let at = (roll * times.len() as f32) as usize;
    times.get(at).or(times.last()).copied().unwrap_or(0.0)
}

/// Represents a point on the timeline.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
pub struct Timepoint {
    /// Seconds: from the NPC's spawn (whole), or from its pull with `Timeline::from_pull` (to the half second.)
    pub time: f32,
    /// With `Timeline::from_pull`: it comes again every this many seconds after `time` (Kottos' 28545 every 81 s,
    /// its 28543, 28546 and 28547 every 37), each point keeping its own period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<f32>,
    /// With `Timeline::from_pull`: its time counts from the last use of this action (one with `restarts`) instead of
    /// the pull, and it only comes while that's the last such: the Copperbell Mines' second boss's 28462 came 22.3 s
    /// after each of its 28463s, and its opening 28461 never once a 28463 had come first (Bob's three runs.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<u32>,
    /// With `Timeline::from_pull`: instead of a time, it comes once, as soon as the NPC's health is at or below this
    /// percentage (not mid-cast): the second boss's 28463 at 80, 50 and 25 % (75.5-76.9, 42.6-49.8 and 14.8-24.6 % as
    /// it began, in the three runs, its timing different in each.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp_below: Option<f32>,
    /// With `Timeline::from_pull`: instead of a time, it comes once, when it has been this many seconds since a foe
    /// first hurt the NPC this fight, however long it has been fighting: FATE 555's enemies' pose came 9.4 to 12 s
    /// after Bob's first hit on those he then left alone, 10.3 s after it on one that had been on him for 14 s and
    /// not at all in the 13 s another was before he hit it (capture 76e7c0c8.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub struck_for: Option<f32>,
    /// Its use starts the clock again for the points `after` it (see `after`.)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub restarts: bool,
    pub data: TimepointData,
}

/// Whom a timeline's action is used on.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Copy, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimepointTarget {
    /// Its target (the one it's fighting.)
    #[default]
    Target,
    /// Someone else on its enmity list, at random (Kottos' 28547: a healer, a ninja, a lancer in the three runs,
    /// never the one it was fighting.) Its target when there's no one else.
    Other,
    /// Itself (an area around it, cast on itself: Kottos' 28546.)
    Itself,
    /// No one (0xE0000000), cast where it stands: Kottos' 28543.
    Nobody,
}

/// Which way an action cast on itself (`TimepointTarget::Itself`, an area in front of or around it) goes.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Copy, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimepointFacing {
    /// Towards the one it's fighting.
    #[default]
    Target,
    /// Towards the nearest player, whoever it's fighting: The Lominsan Way's 1769 aimed every Rive (1299, a line) at
    /// the player, within a degree, while it fought the one it was there to kill (Bob's Chronofoil captures 44df02fc and
    /// c9145fdc: 19 casts in seven runs.)
    Player,
    /// Towards one of those on its enmity list, at random (whom it's fighting among them): the Praetorium's first boss
    /// aimed each Grand Sword (28473, a cone) within a hundredth of a radian at one of the party, a Thaumaturge, a
    /// White Mage, a Lancer, an Arcanist as often as the tank (nine casts in five retail runs, Bob's and Connor's
    /// captures.)
    AnyFoe,
    /// The way it stands, unturned: a director turned it (the Praetorium's second boss aimed each Augmented Uprising,
    /// 28478, straight at the middle from the edge it had leapt to, ten casts in five runs, whoever it fought.)
    AsItStands,
}

#[derive(Deserialize, Serialize, PartialEq, Debug, Clone)]
#[serde(tag = "type")]
pub enum TimepointData {
    /// Represents doing an action.
    #[serde(rename = "action")]
    Action {
        /// Index into the Action Excel sheet.
        action_id: u32,
        /// A lock-on marker (Lockon sheet row) put over the target as the cast begins, as retail marks a tank-buster's
        /// target (218 on the Copperbell Mines' three bosses' busters: ActorControl 34 from the target.)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lockon: Option<u32>,
        /// Whom it's used on (its target unless said.)
        #[serde(default, skip_serializing_if = "is_default_target")]
        target: TimepointTarget,
        /// For one cast on itself, which way it faces (its target unless said.)
        #[serde(default, skip_serializing_if = "is_default_facing")]
        facing: TimepointFacing,
        /// How near (yalms, centre to centre) it has to be to whom it's used on: further away, it walks there first and
        /// uses it once in reach (the rest of its timeline waiting meanwhile), as retail's Notorious Biggs boss left
        /// the fighter it fought to walk to whoever its 1068 was for and cast it from 9.1-10.5 yalms (Bob's Chronofoil
        /// captures 689b15da, da424662, 898dd0b9: four runs.) None: used wherever they are.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reach: Option<f32>,
    },
    /// Animates timelines for the gimmick this actor is bound to, such as Giant Clams.
    #[serde(rename = "timeline_state")]
    TimelineState { states: Vec<u32> },
    /// Changes the invulnerability state of this NPC.
    #[serde(rename = "invulnerability")]
    Invulnerability { invulnerable: bool },
    /// It strikes a pose, once a fight (whichever of its timeline's poses comes due first): one of `lines` at random,
    /// said (NpcYell) as its action timeline plays (ActorControl 407), and nothing else of its own for `holds`
    /// seconds.
    ///
    /// FATE 555's enemies (Southern Thanalan; Bob's Chronofoil capture 76e7c0c8, 2026-12-19): each of the 24 that
    /// fought did it once. NpcYell 1983 came with timeline 1025 (7), 1984 with 1030 (7), 1985 with 1028 (10), the
    /// timeline 0.1 s after the yell; the yell carried a number from 0 to 98 after it. Thirteen came about a second
    /// after a hit took it to 1390 of its 1891 HP or under (those at 1393 to 1417 hadn't yet), nine 8 to 12 s after
    /// its first being hit (`Timepoint::struck_for`) with it still over that. Its next action was 6.6 s after the yell at the soonest (15 of them: 6.6 to
    /// 7.3 s).
    #[serde(rename = "pose")]
    Pose { lines: Vec<PoseLine>, holds: f32 },
}

/// One of a pose's lines: the NpcYell row said and the ActionTimeline row played with it.
#[derive(Deserialize, Serialize, PartialEq, Debug, Clone, Copy)]
pub struct PoseLine {
    pub yell: u32,
    pub timeline: u32,
}

fn is_default_target(target: &TimepointTarget) -> bool {
    *target == TimepointTarget::Target
}

fn is_default_facing(facing: &TimepointFacing) -> bool {
    *facing == TimepointFacing::Target
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bob, 2026-11-26: Augmented Shatter "is suppose to do more damage the less people stand near the effected
    /// target ... the damage is spread evenly between everyone standing by the target". The Praetorium's second boss's
    /// timeline has it shared by four, its target marked with lock-on 62.
    #[test]
    fn augmented_shatter_is_shared() {
        let timeline: Timeline = serde_json::from_str(
            &std::fs::read_to_string("../resources/timelines/PraetoriumBoss2_14451.json").unwrap(),
        )
        .unwrap();
        assert_eq!(timeline.share_factor(28477, 4), 1.0);
        assert_eq!(timeline.share_factor(28477, 1), 4.0);
        assert_eq!(timeline.share_factor(28477, 2), 2.0);
        assert_eq!(timeline.share_factor(28483, 1), 1.0);
        assert!(timeline.timepoints.iter().any(|point| matches!(
            point.data,
            TimepointData::Action {
                action_id: 28477,
                lockon: Some(62),
                ..
            }
        )));
    }

    #[test]
    fn shouts_go_through_their_lines_in_order() {
        let shouts = Shouts {
            lines: vec![0, 1331],
            repeat_last: false,
        };
        let said: Vec<_> = (1..=3).map(|nth| shouts.line(nth)).collect();
        assert_eq!(said, [None, Some(1331), None]);
        let every_time = Shouts {
            lines: vec![1350],
            repeat_last: true,
        };
        assert_eq!(every_time.line(5), Some(1350));
    }

    #[test]
    fn recorded_amount_by_level() {
        // The tainted earth sprite: 7 at level 5 (Trial by Earth), 21 at level 20 (Sylphie's Trials.)
        let timeline: Timeline = serde_json::from_str(
            r#"{"autoattack_action_id": 0, "timeline_always_plays": false, "timepoints": [],
                "recorded_amounts": {"970": {"players": 7.0, "npcs": 3.0, "players_by_level": {"5": 7.0, "20": 21.0}},
                                     "971": {"players_by_level": {"15": 16.0, "20": 20.0}},
                                     "870": {"npcs_by_level": {"30": 37.0, "37": 54.0, "45": 82.0}}}}"#,
        )
        .unwrap();
        assert_eq!(timeline.recorded_amount_at(970, true, 20), Some(21.0));
        assert_eq!(timeline.recorded_amount_at(970, true, 12), Some(7.0)); // not recorded: `players`
        assert_eq!(timeline.recorded_amount_at(970, false, 20), Some(3.0));
        assert_eq!(timeline.recorded_amount_at(971, true, 18), Some(20.0)); // no `players`: the nearest level's
        assert_eq!(timeline.recorded_amount_at(1, true, 20), None);
        // A FATE's guard on enemies: its level's, else the nearest level's.
        assert_eq!(timeline.recorded_amount_at(870, false, 37), Some(54.0));
        assert_eq!(timeline.recorded_amount_at(870, false, 43), Some(82.0));
    }

    #[test]
    fn recorded_amount_by_distance() {
        // The Navel's Geocrush: 991 at 4.7 yalms, 367 at 22, 443 the players' median.
        let timeline: Timeline = serde_json::from_str(
            r#"{"autoattack_action_id": 0, "timeline_always_plays": false, "timepoints": [],
                "recorded_amounts": {"651": {"players": 443.0, "npcs": 391.0, "by_distance": [[4.7, 991.0], [22.0, 367.0]]},
                                     "642": {"players": 175.0}}}"#,
        )
        .unwrap();
        let at = |distance: f32| timeline.distance_factor(651, distance) * 443.0;
        assert!((at(0.0) - 991.0).abs() < 0.1); // nearer than the first: the first's
        assert!((at(4.7) - 991.0).abs() < 0.1);
        assert!((at(13.35) - 679.0).abs() < 0.1); // halfway
        assert!((at(30.0) - 367.0).abs() < 0.1); // beyond the last: the last's
        assert_eq!(timeline.distance_factor(642, 10.0), 1.0); // none
        assert_eq!(timeline.distance_factor(1, 10.0), 1.0);
    }

    #[test]
    fn test_simple_example() {
        let json =
            std::fs::read_to_string("../resources/data/tests/example_timeline.json").unwrap();
        let timeline: Timeline = serde_json::from_str(&json).unwrap();

        assert_eq!(
            timeline,
            Timeline {
                autoattack_action_id: 872,
                autoattacks_with: BTreeMap::default(),
                timeline_always_plays: false,
                on_death: Vec::default(),
                attack_range: crate::common::MINIMUM_PATHFINDING_DISTANCE,
                run_speed: None,
                notices_at: None,
                damage_to_players: BTreeMap::default(),
                recorded_amounts: BTreeMap::default(),
                hitbox_radius: 0.0,
                animation_locks: BTreeMap::default(),
                rotation: None,
                shouts: BTreeMap::default(),
                fights_from: None,
                fixed: false,
                auto_attack: None,
                dying_action: None,
                ends_with: None,
                from_pull: false,
                lingers: Vec::new(),
                starts: Vec::new(),
                timepoints: vec![Timepoint {
                    time: 20.0,
                    every: None,
                    after: None,
                    hp_below: None,
                    struck_for: None,
                    restarts: false,
                    data: TimepointData::Action {
                        action_id: 872,
                        lockon: None,
                        target: TimepointTarget::Target,
                        facing: TimepointFacing::Target,
                        reach: None,
                    }
                }]
            }
        );
    }

    /// Every timeline in resources/timelines reads, and the Copperbell Mines' last boss marks its tank-buster's target.
    #[test]
    fn every_timeline_reads() {
        for entry in std::fs::read_dir("../resources/timelines")
            .unwrap()
            .flatten()
        {
            let json = std::fs::read_to_string(entry.path()).unwrap();
            let timeline: Result<Timeline, _> = serde_json::from_str(&json);
            assert!(timeline.is_ok(), "{:?}: {:?}", entry.path(), timeline.err());
        }
        let json =
            std::fs::read_to_string("../resources/timelines/CopperbellBoss3_14537.json").unwrap();
        let timeline: Timeline = serde_json::from_str(&json).unwrap();
        assert!(timeline.timepoints.iter().any(|point| matches!(
            point.data,
            TimepointData::Action {
                action_id: 28764,
                lockon: Some(218),
                ..
            }
        )));
    }

    /// The server gives an NPC the first file it finds whose name ends `_<its BNpcBase>.json` (`Instance::insert_npc`),
    /// so two files for one base leave one of them unused. The helpers' base, 9020, had two from 2026-11-16 to
    /// 2026-11-18 (CopperbellHelper_9020.json and Helper_9020.json), and Cape Westwind's helpers' 28869 took 7 from Bob
    /// where retail's takes about 1060.
    #[test]
    fn one_timeline_file_for_each_base() {
        let mut seen: std::collections::BTreeMap<String, String> =
            std::collections::BTreeMap::new();
        for entry in std::fs::read_dir("../resources/timelines")
            .unwrap()
            .flatten()
        {
            let name = entry.file_name().to_string_lossy().to_string();
            let Some(base) = name
                .strip_suffix(".json")
                .and_then(|stem| stem.rsplit_once('_'))
                .map(|(_, base)| base.to_string())
                .filter(|base| base.chars().all(|c| c.is_ascii_digit()))
            else {
                continue;
            };
            if let Some(other) = seen.insert(base.clone(), name.clone()) {
                panic!(
                    "{other} and {name} are both for BNpcBase {base}: only one of them is ever read"
                );
            }
        }
        // And the one for the helpers has both duties' amounts.
        let json = std::fs::read_to_string("../resources/timelines/Helper_9020.json").unwrap();
        let timeline: Timeline = serde_json::from_str(&json).unwrap();
        for action in [28544, 28761, 28865, 28867, 28869] {
            assert!(timeline.recorded_amounts.contains_key(&action), "{action}");
        }
    }

    /// Kottos' timeline gives retail's schedule: the ticks its casts begin in, from its pull (Bob's three Copperbell
    /// Mines runs: 5.2, 15.3, 29.6, 39.1, 52.3, 66.6, 76.0, 86.2, 99.4.)
    #[test]
    fn kottos_schedule() {
        let json =
            std::fs::read_to_string("../resources/timelines/CopperbellBoss1_14460.json").unwrap();
        let timeline: Timeline = serde_json::from_str(&json).unwrap();
        assert!(timeline.from_pull);
        let mut casts = Vec::new();
        for tick in 0..200 {
            let from = tick as f32 * 0.5;
            for point in timeline.points_between(from, from + 0.5) {
                if let TimepointData::Action { action_id, .. } = point.data {
                    casts.push((from, action_id));
                }
            }
        }
        assert_eq!(
            casts,
            vec![
                (5.0, 28545),
                (15.0, 28543),
                (29.5, 28546),
                (39.0, 28547),
                (52.0, 28543),
                (66.5, 28546),
                (76.0, 28547),
                (86.0, 28545),
                (99.0, 28543),
            ]
        );
    }

    /// The second boss's points after the pull only while no 28463 has come, and its 28462 22 s after each.
    #[test]
    fn second_boss_restarts() {
        let json =
            std::fs::read_to_string("../resources/timelines/CopperbellBoss2_14448.json").unwrap();
        let timeline: Timeline = serde_json::from_str(&json).unwrap();
        let actions = |points: Vec<&Timepoint>| -> Vec<u32> {
            points
                .iter()
                .filter_map(|point| match point.data {
                    TimepointData::Action { action_id, .. } => Some(action_id),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(
            actions(timeline.points_between_after(6.0, 6.5, None)),
            vec![28462]
        );
        assert_eq!(
            actions(timeline.points_between_after(17.5, 18.0, None)),
            vec![28461]
        );
        assert!(
            timeline
                .points_between_after(17.5, 18.0, Some(28463))
                .is_empty()
        );
        assert_eq!(
            actions(timeline.points_between_after(22.0, 22.5, Some(28463))),
            vec![28462]
        );
        assert_eq!(
            timeline
                .timepoints
                .iter()
                .filter(|point| point.hp_below.is_some() && point.restarts)
                .count(),
            3
        );
    }

    /// A pull-relative timeline's points come at their time, then every `every` seconds after it.
    #[test]
    fn points_every_so_often() {
        let timeline: Timeline = serde_json::from_str(
            r#"{"autoattack_action_id": 870, "timeline_always_plays": false, "from_pull": true, "timepoints": [
                {"time": 5.2, "every": 81, "data": {"type": "action", "action_id": 28545}},
                {"time": 15.3, "every": 37, "data": {"type": "action", "action_id": 28543, "target": "nobody"}}
            ]}"#,
        )
        .unwrap();
        let due = |from: f32| -> Vec<u32> {
            timeline
                .points_between(from, from + 0.5)
                .iter()
                .filter_map(|point| match point.data {
                    TimepointData::Action { action_id, .. } => Some(action_id),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(due(5.0), vec![28545]);
        assert_eq!(due(5.5), Vec::<u32>::new());
        assert_eq!(due(15.0), vec![28543]);
        assert_eq!(due(52.0), vec![28543]);
        assert_eq!(due(86.0), vec![28545]);
        assert_eq!(due(0.0), Vec::<u32>::new());
    }

    /// Cape Westwind's boss, still above 15 % after the first pass: what Bob's Paladin saw him do from the pull
    /// (seconds after talk 33400, his Chronofoil capture 178b0de0 of 2026-11-18, visit 0.6.) The timeline went round
    /// the first pass again every 103.6 s until then, a guess.
    #[test]
    fn cape_westwinds_first_part_goes_round_as_retails_did() {
        let json =
            std::fs::read_to_string("../resources/timelines/CapeWestwindBoss_14581.json").unwrap();
        let timeline: Timeline = serde_json::from_str(&json).unwrap();
        let retail: [(f32, u32); 35] = [
            (6.1, 28871),
            (11.3, 28870),
            (21.6, 28864),
            (37.7, 28866),
            (52.9, 28872),
            (55.0, 28868),
            (68.2, 28872),
            (70.3, 28868),
            (82.4, 28871),
            (93.6, 28870),
            (103.8, 28870),
            (114.9, 28871),
            (126.1, 28864),
            (133.3, 28870),
            (139.5, 28870),
            (145.7, 28872),
            (147.7, 28871),
            (157.9, 28872),
            (160.0, 28868),
            (165.3, 28870),
            (171.4, 28872),
            (173.5, 28868),
            (178.7, 28870),
            (184.8, 28872),
            (186.9, 28871),
            (198.1, 28870),
            (210.2, 28866),
            (231.4, 28870),
            (243.6, 28864),
            (250.8, 28870),
            (257.1, 28870),
            (263.3, 28872),
            (265.4, 28871),
            (275.6, 28872),
            (277.7, 28868),
        ];
        let mut mine: Vec<(f32, u32)> = Vec::new();
        let mut at = 0.0;
        while at < 280.0 {
            for point in timeline.points_between(at, at + 0.1) {
                if let TimepointData::Action { action_id, .. } = point.data {
                    mine.push((at, action_id));
                }
            }
            at += 0.1;
        }
        assert_eq!(
            mine.iter().map(|(_, action)| *action).collect::<Vec<_>>(),
            retail.iter().map(|(_, action)| *action).collect::<Vec<_>>()
        );
        for ((at, action), (retail_at, _)) in mine.iter().zip(retail.iter()) {
            assert!(
                (at - retail_at).abs() <= 0.6,
                "{action} at {at:.1} s, retail's at {retail_at:.1} s"
            );
        }
    }

    #[test]
    fn recorded_amounts_by_target() {
        let timeline: Timeline = serde_json::from_str(
            r#"{"autoattack_action_id": 873, "timeline_always_plays": false, "timepoints": [],
                "recorded_amounts": {"873": {"npcs": 15.4}, "120": {"players": 95.0, "npcs": 87.0}}}"#,
        )
        .unwrap();
        assert_eq!(timeline.recorded_amount(873, false), Some(15.4));
        assert_eq!(timeline.recorded_amount(873, true), None);
        assert_eq!(timeline.recorded_amount(120, true), Some(95.0));
        assert_eq!(timeline.recorded_amount(7, false), None);
        // An NPC target with nothing of its own recorded is hit as a player was (no unscaled hits.)
        assert_eq!(timeline.recorded_amount_at(120, false, 40), Some(87.0));
        let wyvern: Timeline = serde_json::from_str(
            r#"{"autoattack_action_id": 870, "timeline_always_plays": false, "timepoints": [],
                "recorded_amounts": {"870": {"players": 96.0}}}"#,
        )
        .unwrap();
        assert_eq!(wyvern.recorded_amount_at(870, false, 41), Some(96.0));
    }

    #[test]
    fn auto_attack_damage_scales_from_the_nearest_level() {
        let timeline: Timeline = serde_json::from_str(
            r#"{"autoattack_action_id": 870, "timeline_always_plays": false, "timepoints": [],
                "damage_to_players": {"10": 8.5, "12": 12.4}}"#,
        )
        .unwrap();
        let health = |level: u8| Some(level as u32 * 10);

        assert_eq!(timeline.auto_attack_damage(10, health), Some(8.5));
        assert_eq!(
            timeline.auto_attack_damage(13, health),
            Some(12.4 * 130.0 / 120.0)
        );
        assert_eq!(
            timeline.auto_attack_damage(5, health),
            Some(8.5 * 50.0 / 100.0)
        );

        let none: Timeline = serde_json::from_str(
            r#"{"autoattack_action_id": 870, "timeline_always_plays": false, "timepoints": []}"#,
        )
        .unwrap();
        assert_eq!(none.auto_attack_damage(10, health), None);
    }
}

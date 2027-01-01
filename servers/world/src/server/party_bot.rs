//! Party bots: player-like NPCs that join a player, follow the party's tank (or the player) and fight by their class's
//! role. See `docs/src/fork/party-bots.md`.
//!
//! A bot is a battle NPC (BattleNpcSubKind::NpcPartyMember, as retail's Duty Support members are) with a player's
//! look: a random race and face, a made-up name, and the best gear its class can wear at its level, all read from the
//! game data at runtime. Its stats are a player's (the class, race, level and that gear, by the same formulas), and it
//! fights with the actions its class has learned by its level that Kawari has scripts for, through the NPC class
//! rotations (`server/rotation.rs`).
//!
//! Every server tick, before the NPCs move (`npc_behavior`), each bot is told what to do:
//! * out of combat it follows the party's tank (a tank bot, or the player if they're a tank), or the player;
//! * once anything is fighting the party (an NPC with any of them on its enmity list), it fights by role: the tank goes
//!   for whatever is attacking someone else and pulls it off them every few seconds; damage dealers attack what the tank
//!   (or the player) is attacking; the healer heals whoever is lowest when someone's below `HEAL_BELOW_PERCENT`, and
//!   otherwise attacks too.
//!
//! Stage 2: entering a level-synced duty alone through the Duty Finder fills the party's other roles with bots at the
//! duty's level, listed in the party list as retail lists a Duty Finder party (`fill_duty_party`, `party_list`).
//!
//! What isn't done yet: bots don't follow you to another zone, don't avoid area attacks, use only single-target
//! actions, and don't know any dungeon's route or rules (stage 3).

use crate::collision::Collision;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use glam::Vec3A;
use kawari::{
    common::{
        CharacterMode, HandlerId, JumpState, LogMessageType, MoveAnimationState, MoveAnimationType,
        ObjectId, ObjectTypeId, Position, Rotation, RotationAction,
    },
    config::get_config,
    ipc::chat::TellMessage,
    ipc::zone::{
        ActorControlCategory, BattleNpcSubKind, CharacterDataFlag, CommonSpawn, DisplayFlag,
        InviteType, ObjectKind, OnlineStatus, PartyMemberEntry, PartyUpdateStatus, PlayerSubKind,
        ServerZoneIpcData, ServerZoneIpcSegment, SpawnNpc, SpawnPlayer,
    },
};
use parking_lot::Mutex;
use physis::{
    race::{Gender, Race, Tribe},
    savedata::chardat::CustomizeData,
    sestring::SeString,
};

use crate::{
    BotPartyAction, ClientId, FromServer, GameData, ItemInfoQuery, PartyUpdateTargets, ToServer,
    gamedata::PartyRoles,
    inventory::{EquippedStorage, Inventory, Item},
    lua::{KawariLua, KawariLuaState},
    server::{
        WorldServer,
        actor::{NetworkedActor, NpcState, NpcTarget, set_character_mode, update_actor_hp_mp},
        bot_friends, brink,
        dodge::{self, DODGE_MARGIN, Danger},
        effect::gain_effect_instance,
        glamour,
        instance::Instance,
        modifiers,
        network::{DestinationNetwork, NetworkState},
        npc_behavior::{BEHAVIOR_TICK_SECONDS, NPC_RUN_SPEED, npc_use_action},
        party_npc,
        placement::{self, Placement},
        world_bots,
    },
    zone_connection::BaseParameters,
};

/// The level bots are made at: the game's highest, so they're useful anywhere once level synced.
pub const BOT_LEVEL: u8 = 100;

/// How far behind the one they follow bots keep, in yalms, out of combat.
/// The last level of A Realm Reborn's gear, whose item levels are its equip levels (`GameData::best_gear`).
const ARR_MAX_LEVEL: u8 = 50;
const FOLLOW_DISTANCE: f32 = 2.5;
/// How close melee bots get to their target (as an enemy does with its attack range.)
const MELEE_RANGE: f32 = 3.0;
/// How far ranged bots and healers stand from their target.
const RANGED_RANGE: f32 = 15.0;
/// Ranged bots and healers stay within this of the one they follow while fighting.
const RANGED_STAY_WITHIN: f32 = 20.0;

/// How many of the party are hurt (below the healer's line) before it heals everyone round it instead of the lowest
/// (`PartyBot::area_heals`): retail's level 50 Duty Support Conjurer used 29321 and 29320 with three or four of the
/// four hurt, after what hit them all, and its single heal otherwise (Bob's Chronofoil capture 9ba7d981 of
/// 2026-11-17, the Porta Decumana: 26 area heals, 28 single ones.)
pub const AREA_HEAL_HURT: usize = 3;
/// The healer heals someone below this much health (in %), the lowest first. 60 until 2026-12-05 (Bob: "I have to
/// heal far more then I think is needed"): a member at 61 % was left to the next hit, where one of 1700 to 1800 on
/// 2400 killed it. Between that and retail's Duty Support healers' own lines (85: `party_npc::Kit::heal`); a guess.
const HEAL_BELOW_PERCENT: f32 = 75.0;
/// How long a player tank took to answer an enemy hitting someone else in the party (their next action hitting it), in
/// seconds: the three other players' tank runs in Bob's Chronofoil capture of five Sastasha runs (2026-10-22), 54 times
/// (median 2.9). The tank bot answers each loose enemy after one of these.
const TANK_REACTIONS: [f32; 54] = [
    0.1, 0.1, 0.4, 0.4, 0.8, 1.4, 1.5, 1.5, 1.5, 1.7, 1.9, 1.9, 1.9, 1.9, 2.0, 2.1, 2.1, 2.1, 2.1,
    2.1, 2.2, 2.2, 2.5, 2.7, 2.8, 2.8, 2.8, 3.0, 3.2, 3.5, 4.5, 4.5, 4.8, 5.0, 5.1, 5.2, 5.6, 5.8,
    5.8, 5.8, 6.5, 7.5, 8.9, 8.9, 9.2, 9.2, 9.6, 9.6, 12.1, 12.2, 13.0, 13.3, 13.4, 15.4,
];
/// The tank bot answers quicker than those players, as an expert: each reaction time is scaled by this (Bob found the
/// bots slow to react, 2026-10-26, 0.6: median 1.7 s; and wanted "experts with quick decisive reactions", 2026-11-27:
/// median 1.0 s instead of 2.9.)
const TANK_REACTION_SCALE: f32 = 0.35;
/// The tank uses its area enmity combo (Total Eclipse, Overpower) when this many enemies fighting the party are within
/// its reach: the same runs' tanks made it their main attack whenever two or more were close (Total Eclipse 74 times
/// to 38 single-target hits; Overpower 62 to 43 and 117 to 37), and rarely with one.
const TANK_AOE_ENEMIES: usize = 2;
/// How far the tank's area attacks reach, in yalms (Total Eclipse's and Overpower's EffectRange, 5, and a little for
/// the enemies' size.)
const TANK_AOE_REACH: f32 = 5.5;
/// The tank opens on an enemy further than this with its ranged attack (Shield Lob, Tomahawk; their Range is 20): the
/// same runs' tanks threw it from 6-21 yalms (14 the median) at enemies just joining the fight.
const TANK_PULL_FROM: f32 = 6.0;
const TANK_PULL_RANGE: f32 = 20.0;
/// A party NPC uses its attacks on a target this much further than its fighting distance (the target's hitbox.)
const PARTY_NPC_REACH: f32 = 1.5;
/// How far beyond the edge of the tank's target a melee bot stands behind it (`Placement::behind`), inside its reach.
const MELEE_BEHIND: f32 = 2.0;
/// The tank keeps up with the player while fighting: further than this from them (they've run on ahead, pulling as they
/// go, wall to wall), it goes after them, still pulling with its ranged attack and area combo on the way.
const TANK_KEEP_UP: f32 = 15.0;
/// How far beyond its target the tank stands, across from the party (`Placement::opposite`): the same runs' tanks
/// stood 2.1 yalms from the middle of what they hit (the median.)
const TANK_SPOT: f32 = 2.5;
/// ...and no nearer than this beyond its target's edge (`tank_spot_beyond`): against Ramuh (hitbox 4.0, The Striking
/// Tree (Hard)) retail's tanks stood 4.6, 5.7 and 7.6 yalms from his middle (the medians of three clears, never under
/// 4.3), where Kawari's stood 2.5 from it, inside him, with everyone else of the party within the 5 yalms his attack
/// and 2274 reach round their target (Bob's run of 2026-12-22: 2446 landed on 1.4 to 2.1 a swing, retail's 0.9 to 1.3.)
const TANK_EDGE: f32 = 1.0;

/// How far from its target's middle the tank stands, by the target's hitbox.
pub(crate) fn tank_spot_beyond(target_hitbox: f32) -> f32 {
    TANK_SPOT.max(target_hitbox + TANK_EDGE)
}
/// How far ahead of an enemy's list the tank's area attack keeps it, its tank stance's share of enmity.
const TANK_STANCE_ENMITY: u32 = 1_000;
/// How much enmity a pull gives the tank on that enemy (more each time it's needed, as the top of its list grows.)
const PROVOKE_ENMITY: u32 = 50_000;
/// The pace of their weaponskills and spells, in seconds: a player's global cooldown.
const BOT_PACE: f32 = 2.5;
/// A damage over time is re-applied this many seconds before it would wear off.
const DOT_REFRESH_EARLY: f32 = 2.0;

/// NPC auto-attack actions (EnemyAutoAttack_00870 and _00872): melee, and physical ranged.
const AUTO_ATTACK_MELEE: u32 = 870;
const AUTO_ATTACK_RANGED: u32 = 872;

/// ClassJob's Role column.
const ROLE_TANK: u8 = 1;
const ROLE_MELEE: u8 = 2;
const ROLE_RANGED: u8 = 3;
const ROLE_HEALER: u8 = 4;
/// BaseParam IDs of the main stats (ClassJob's PrimaryStat.)
const PRIMARY_DEXTERITY: u8 = 2;

/// Item EquipSlotCategory rows bots pick gear for, and the equipped slot each fills.
pub(crate) const MAIN_HAND: u8 = 1;
const TWO_HANDED: u8 = 13;
const OFF_HAND: u8 = 2;
const ARMOUR_SLOTS: [u8; 9] = [3, 4, 5, 7, 8, 9, 10, 11, 12];
const RING: u8 = 12;

/// What part a bot plays in the party.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotRole {
    Tank,
    Dps,
    Healer,
}

impl BotRole {
    pub fn from_classjob_role(role: u8) -> Self {
        match role {
            ROLE_TANK => Self::Tank,
            ROLE_HEALER => Self::Healer,
            _ => Self::Dps,
        }
    }
}

/// A bot's side of things, kept by its instance (`Instance::party_bots`, by actor ID.)
#[derive(Debug, Clone)]
pub struct PartyBot {
    /// The player it joined.
    pub leader: ObjectId,
    /// Its job gauge, as a player's (`server/job_gauge.rs`): its actions' scripts change it and its rotation reads it.
    pub gauge: crate::server::job_gauge::JobGauge,
    /// What it knows at its level that the server can do (its rotation script picks from these.)
    pub known: Vec<KnownAction>,
    pub role: BotRole,
    /// How close it gets to what it attacks.
    pub attack_range: f32,
    /// Its single-target heal (healers), if it has one, and whom it heals: the lowest of the party below this
    /// percent (`HEAL_BELOW_PERCENT`, or a Duty Support member's own, `party_npc::Kit::heal`.)
    pub heal_action: Option<u32>,
    pub heal_below: f32,
    pub next_heal: Instant,
    /// Its heals for everyone round it (a Duty Support member's, `party_npc::Kit::area_heals`), used in turn while
    /// `AREA_HEAL_HURT` of the party are below `heal_below`, and which comes next.
    pub area_heals: &'static [u32],
    pub next_area_heal: usize,
    /// Tanks: their area enmity combo and ranged pull, and when the next of these (on the GCD) may go.
    pub aoe_action: Option<u32>,
    pub pull_action: Option<u32>,
    pub next_special: Instant,
    /// Tanks: enemies after someone else, and when the tank answers each (`TANK_REACTIONS`.)
    pub answers: HashMap<ObjectId, Instant>,
    /// Tanks: enemies it has already hit, so it pulls only fresh ones from range.
    pub pulled: HashSet<ObjectId>,
    /// When it joined, among its party's bots: its place in the formation.
    pub order: usize,
    /// Out of combat it walks itself, along this path to its formation spot (`npc_behavior` leaves it alone then.)
    pub walking_itself: bool,
    pub path: std::collections::VecDeque<Vec3A>,
    /// When it last re-aimed its path at its moving spot.
    pub reaimed: Instant,
    /// Since when the zone's collision has stopped it on its way (`walk_like_a_player`), if it has.
    pub walled_since: Option<Instant>,
    /// Since when it has been too far from the one it follows to walk after them (`CATCH_UP_DISTANCE`), if it has.
    pub far_since: Option<Instant>,
    /// Whether it's in the leader's party list: the Duty Finder's are from the start, `!spawn playernpc`'s once
    /// invited (Invite to Party on it.)
    pub in_party: bool,
    /// What it wears (its gear, with the glamour over it), in the equipment's own order, for Examine.
    pub equipped: EquippedStorage,
    /// Its gear's average item level, for Examine.
    pub item_level: u16,
    /// Its made-up account and content ID (the party list's and its SpawnPlayer's): a kept friend's is the same each
    /// time it's called (`bot_friends`), a new bot's comes from its actor ID.
    pub content_id: u64,
    /// The glamour it wears, by name, to wear again when it's kept as a friend.
    pub glamour_name: Option<String>,
    /// When it fell (it lies there, as a player does, until raised or it gets up by itself: `tend_the_fallen`.)
    pub dead_since: Option<Instant>,
    /// When it was first seen offered a revive (Raise), which it accepts a moment later.
    pub revive_seen: Option<Instant>,
    /// Healers: their class's Raise and its range (`raise_action`), and whom they're raising until when.
    pub raise_action: Option<(u32, f32)>,
    pub raising: Option<(ObjectId, Instant)>,
    /// A party NPC (a Duty Support member, `party_npc.rs`): its recorded member and where it is in its kit. None for
    /// the made-up bots (Player NPCs.)
    pub party_npc: Option<party_npc::MemberState>,
    /// Getting out of an enemy's area attack (`dodge.rs`.)
    pub dodge: Option<dodge::Dodge>,
    /// The attack (when it goes off) it last braced for, having nowhere to go, so it braces once for each.
    pub braced_for: Option<Instant>,
    /// When each of its brace actions is ready again (their recast.)
    pub brace_ready: HashMap<u32, Instant>,
    /// How it's shown (`BotLook`), to show it the same way in the next zone.
    pub look_kind: BotLook,
    /// One the Duty Finder added to fill a place (`fill_duty_party`): it stays in the duty when its leader goes, as a
    /// matched stranger does, where a bot of the leader's own party goes with them (`pack_for_travel`.)
    pub duty_filled: bool,
    /// Its spot in a boss fight (`placement::boss_fight_spot`), kept while what it fights is in reach from it.
    pub boss_spot: Option<Vec3A>,
    /// Its corner of the diamond out of combat (`diamond_spots`: yalms ahead, yalms to the melee side of the player),
    /// as last worked out, for putting it there at once (`formation_spot_now`.)
    pub diamond: Option<(f32, f32)>,
}

impl PartyBot {
    /// How much of a hit meant for a player a party NPC takes (its member's, recorded on retail); 1 for the bots, whose
    /// defences are a player's (`modifiers::apply_hit_on_player`.)
    pub fn damage_taken(&self) -> f32 {
        self.party_npc
            .as_ref()
            .map(|state| state.member.damage_taken)
            .unwrap_or(1.0)
    }

    /// A bot of `role` for `leader`, fighting from `attack_range`, `order`th to join; nothing else set yet.
    pub fn new(leader: ObjectId, role: BotRole, attack_range: f32, order: usize) -> Self {
        let now = Instant::now();
        Self {
            leader,
            gauge: Default::default(),
            known: Vec::new(),
            role,
            attack_range,
            heal_action: None,
            heal_below: HEAL_BELOW_PERCENT,
            next_heal: now,
            area_heals: &[],
            next_area_heal: 0,
            aoe_action: None,
            pull_action: None,
            next_special: now,
            answers: HashMap::new(),
            pulled: HashSet::new(),
            order,
            walking_itself: true,
            path: Default::default(),
            reaimed: now,
            walled_since: None,
            far_since: None,
            in_party: false,
            equipped: EquippedStorage::default(),
            item_level: 0,
            content_id: 0,
            glamour_name: None,
            dead_since: None,
            revive_seen: None,
            raise_action: None,
            raising: None,
            party_npc: None,
            dodge: None,
            braced_for: None,
            brace_ready: HashMap::new(),
            look_kind: BotLook::PartyMember,
            duty_filled: false,
            boss_spot: None,
            diamond: None,
        }
    }
}

/// Where a party stands out of combat around the player: retail's Duty Support members kept a sideways diamond around
/// the player, the tank in front, the healer behind and the two damage dealers either side, the player in their own
/// role's place (Bob's Chronofoil capture of 2026-10-23, Sastasha with Duty Support, the player a healer standing still:
/// the tank 2.0 yalms straight ahead, the Lancer 1.0 ahead and 1.72 to one side, the Thaumaturge the same to the other,
/// 183-185 samples each, all within a few hundredths.) The corners, as (yalms ahead, yalms to the melee side) of the
/// diamond's middle: tank, healer, melee, ranged.
const DIAMOND: [(f32, f32); 4] = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.72), (0.0, -1.72)];
const CORNER_TANK: usize = 0;
const CORNER_HEALER: usize = 1;
const CORNER_MELEE: usize = 2;
const CORNER_RANGED: usize = 3;
/// More bots than the diamond has corners stand in rows of three behind it, this far apart.
const EXTRA_ROW_BACK: f32 = 1.6;
const EXTRA_SPACING: f32 = 1.6;

/// The diamond's corners a role takes, first choice first: a damage dealer takes the other side when theirs is taken.
fn corners_for(role: u8) -> &'static [usize] {
    match role {
        ROLE_TANK => &[CORNER_TANK],
        ROLE_HEALER => &[CORNER_HEALER],
        ROLE_RANGED => &[CORNER_RANGED, CORNER_MELEE],
        _ => &[CORNER_MELEE, CORNER_RANGED],
    }
}

/// Each bot's spot around a player of `player_role` (ClassJob Role), as (yalms ahead, yalms to the melee side) of the
/// player: the player takes their role's corner of the diamond, the bots (role, in the order they joined) the rest;
/// the rest stand in rows behind it.
fn diamond_spots(player_role: u8, bots: &[(ObjectId, u8)]) -> HashMap<ObjectId, (f32, f32)> {
    let mut taken = [false; 4];
    let player_corner = corners_for(player_role)[0];
    taken[player_corner] = true;
    let (px, py) = DIAMOND[player_corner];
    let mut spots = HashMap::new();
    let mut extras = 0usize;
    for (id, role) in bots {
        let corner = corners_for(*role)
            .iter()
            .copied()
            .find(|corner| !taken[*corner]);
        let (ahead, side) = match corner {
            Some(corner) => {
                taken[corner] = true;
                DIAMOND[corner]
            }
            None => {
                let row = (extras / 3) as f32;
                let column = (extras % 3) as f32 - 1.0;
                extras += 1;
                (
                    DIAMOND[CORNER_HEALER].0 - EXTRA_ROW_BACK * (row + 1.0),
                    column * EXTRA_SPACING,
                )
            }
        };
        spots.insert(*id, (ahead - px, side - py));
    }
    spots
}

/// The world position `ahead` yalms in front of someone at `position` facing `rotation` and `side` yalms to the melee
/// side (the side retail's Lancer stood: +X when facing +Z.)
fn spot_around(position: Vec3A, rotation: f32, ahead: f32, side: f32) -> Vec3A {
    let (sin, cos) = rotation.sin_cos();
    Vec3A::new(
        position.x + ahead * sin + side * cos,
        position.y,
        position.z + ahead * cos - side * sin,
    )
}

/// How often a walking bot re-aims its path at its moving formation spot: every tick (it was every second, and the
/// bots set off late after the player, Bob 2026-10-26.)
const REAIM_EVERY: Duration = Duration::from_millis(500);
/// The leader has moved when they're this far (yalms, across the ground) from where they stood last tick: then the
/// formation turns to face their way. Turning on the spot leaves it as it was, as retail's Duty Support kept their
/// places while the player looked about (Bob, 2026-10-26.)
const FORMATION_MOVED: f32 = 0.1;

/// A path from `from` to `to` on the navmesh (straight there where it has none: bots walk on regardless.)
pub(crate) fn instance_navmesh_path(
    navmesh: &crate::navmesh::Navmesh,
    from: Vec3A,
    to: Vec3A,
) -> Vec<Vec3A> {
    if !navmesh.is_available() {
        return vec![to];
    }
    navmesh.calculate_path(from, to, f32::INFINITY)
}

/// A party member's way to `to` getting out of an area attack (or to a spot its duty set for one): along the navmesh
/// only, all the way (within `AT_SPOT`), and through no gimmick the director has up (a boss room's wall, which the
/// navmesh doesn't have: `Collision::crosses_sealed`). None where there's no such way. `instance_navmesh_path` goes
/// straight on from where the navmesh stops, however far: its path "reached" any spot, so the Praetorium's first
/// boss's party ran out of his room through its walls from an attack on everyone (Bob's mark of 2026-11-25, "the bots
/// just walked outside the arena to avoid an unavoidable attack"; "they should always stay in the arena like a real
/// player"). Without a navmesh, straight there, as ever.
pub(crate) fn dodge_way(
    navmesh: &crate::navmesh::Navmesh,
    collision: Option<&crate::collision::Collision>,
    from: Vec3A,
    to: Vec3A,
) -> Option<Vec<Vec3A>> {
    if !navmesh.is_available() {
        return Some(vec![to]);
    }
    let (path, short) = navmesh.find_path(from, to);
    let end = *path.last()?;
    let flat = |a: Vec3A, b: Vec3A| Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length();
    if short || flat(end, to) > AT_SPOT {
        return None;
    }
    if let Some(collision) = collision {
        let mut at = from;
        for point in &path {
            if collision.crosses_sealed(at, *point) {
                return None;
            }
            at = *point;
        }
    }
    Some(path)
}

/// `path` from `from`, round what lies on the ground (`dodge::way_round`): by points on the navmesh and the boss
/// room's floor only, each put on the navmesh's ground.
pub(crate) fn round_hazards(
    navmesh: &crate::navmesh::Navmesh,
    arena: Option<&dodge::Arena>,
    hazards: &[dodge::Hazard],
    from: Vec3A,
    path: Vec<Vec3A>,
) -> Vec<Vec3A> {
    if hazards.is_empty() {
        return path;
    }
    let walkable = |point: Vec3A| {
        (!navmesh.is_available() || navmesh.ground_under(point).is_some())
            && arena.is_none_or(|arena| arena.holds(point))
    };
    dodge::way_round(from, path, hazards, &walkable)
        .into_iter()
        .map(|point| navmesh.ground_under(point).unwrap_or(point))
        .collect()
}

/// Boss fights (`boss_fight`, `placement::boss_fight_spot`): how far beyond the edge of what it fights a ranged bot or
/// healer stands (melee: `MELEE_BEHIND`), how much further it lets that get before it takes a new spot, and how far
/// round from where that faces (degrees; the first of a kind, the next, the third), from retail's party in Bob's
/// captures: ranged and healers 9.5-11 yalms from the boss's middle and 90-115 degrees round (the medians), the middle
/// half 6-14 yalms; melee players 125 degrees round. Healers and ranged on opposite sides, so one attack on a side
/// catches no more than one of them.
const BOSS_SPOT_RANGED: f32 = 6.0;
const BOSS_SPOT_SLACK: f32 = 6.0;
const BOSS_ANGLES_HEALER: [f32; 3] = [-100.0, -130.0, -70.0];
const BOSS_ANGLES_RANGED: [f32; 3] = [100.0, 130.0, 70.0];
const BOSS_ANGLES_MELEE: [f32; 3] = [135.0, -135.0, 160.0];
/// Whether `bot` is to walk out from in front of a boss (`Instance::in_the_front`) before it casts again: casting on, a
/// healer and a Black Mage stood before Titan for seven seconds and a Mountain Buster (Bob's run of 2027-01-01.)
pub fn leaves_the_front(
    in_the_front: &HashMap<ObjectId, Instant>,
    bot: ObjectId,
    now: Instant,
) -> bool {
    in_the_front
        .get(&bot)
        .is_some_and(|since| now.saturating_duration_since(*since) < LEAVES_FOR)
}

/// A tank whose target another tank holds (`held_by_another_tank`) stands off to the front's side in a boss fight,
/// `MELEE_BEHIND` beyond the edge: retail's second tanks in The Striking Tree (Hard) stood 71 and 78 degrees round
/// from the first as Ramuh saw them, 5.6 and 6.0 yalms from his middle (the medians of two clears, a sample a swing),
/// and his attack round the first caught them 5 and 6 times in 43 and 44 swings. Kawari's stood where the first
/// did (both across him from the party), 1.7 yalms from it, and was caught 63 times in 162.
pub(crate) const BOSS_ANGLES_OFF_TANK: [f32; 3] = [75.0, -75.0, 95.0];
const BOSS_KIND_HEALER: usize = 0;
const BOSS_KIND_RANGED: usize = 1;
const BOSS_KIND_MELEE: usize = 2;

/// Which kind of spot a bot takes in a boss fight (its tank, which holds the boss, takes none.)
fn boss_spot_kind(bot: &PartyBot) -> usize {
    match bot.role {
        BotRole::Healer => BOSS_KIND_HEALER,
        _ if bot.attack_range > MELEE_RANGE => BOSS_KIND_RANGED,
        _ => BOSS_KIND_MELEE,
    }
}

/// A bot this close to its formation spot is there.
const AT_SPOT: f32 = 0.6;
/// Into a stack (`Danger::stack`) until this far inside its edge, so its target's moving about doesn't leave it out.
const STACK_INSIDE: f32 = 1.0;
/// How soon after a stack's cast starts the rest set off into it: the dodge reaction (`dodge::REACTION_SECONDS`;
/// retail's Augmented Shatter hit all four of the party together, 2-3 yalms apart, in Bob's Chronofoil capture 35e30205.)
const STACK_REACTION: (f32, f32) = dodge::REACTION_SECONDS;
/// How many of the best safe spots a dodger looks for a navmesh path to before it gives up and braces instead.
const DODGE_PATHS_TRIED: usize = 8;
/// One out of the boss's front too is taken if it's reached this long before the attack goes off.
const DODGE_IN_TIME: f32 = 0.5;
/// How far along its way a bot looks for what's being cast: what it runs till it's asked again (half a second), and a bit.
const WALK_AHEAD: f32 = 3.5;
/// How long a bot in front of a boss casts nothing so as to walk out of it: no longer, should its way be barred.
const LEAVES_FOR: Duration = Duration::from_secs(4);
/// ...but a healer with one of the party below this (in percent) heals where it stands.
const HEALS_ANYWAY: f32 = 40.0;
/// What's smaller than this (its hitbox) has no front anyone keeps out of: a boss's adds, a gaol.
const HAS_A_FRONT: f32 = 2.0;
/// The spot moved this far from where it was walking: it sets off for the new one.
const SPOT_MOVED: f32 = 1.0;

/// One of a class's actions, as far as a bot's rotation goes.
#[derive(Debug, Clone, Copy)]
struct ClassAction {
    id: u32,
    level: u8,
    gcd: bool,
    combo_from: u32,
    hostile: bool,
    single_target: bool,
    heals: bool,
    /// Its script heals over time (`heal_over_time`): Regen, Aspected Benefic.
    over_time: bool,
    /// An area attack around the user (CastType 2.)
    area: bool,
    /// How far it reaches, in yalms (Range; -1 melee.)
    range: i8,
    /// From its script: its potency, and for a damage over time how long it lasts.
    potency: u32,
    dot_seconds: Option<f32>,
    /// Its recast in seconds, and its MP cost (the sheet's, PrimaryCostType 3: value × 100.)
    recast: f32,
    mp_cost: u32,
}

/// An action a bot knows, as its rotation script sees it (`bot_rotation::BotView::known`.)
#[derive(Debug, Clone, Copy)]
pub struct KnownAction {
    pub id: u32,
    pub gcd: bool,
    pub recast: f32,
    pub hostile: bool,
    pub mp_cost: u32,
    /// Its Range: yalms between the edges (-1 a melee weapon's 3, 0 none: on itself or round it), a ranged weapon's
    /// -1 as its 25 (`weapon_range`.)
    pub range: i8,
}

/// A physical ranged job's weapon's reach (a bow, a gun, chakrams), in yalms between the edges: the official job
/// guide's 25 for every Bard, Machinist and Dancer weaponskill.
const RANGED_WEAPON_REACH: i8 = 25;

/// An action's Range as it reaches for whoever uses it (`KnownAction::range`): the sheet's -1 is the user's weapon's,
/// a melee weapon's 3 yalms or a bow's or gun's 25. Taken as 3 for everyone, Bob's Machinist bot used nothing but its
/// auto-attack from more than 4.5 yalms off its target's edge (Bob's mark of 2026-11-27 in the Praetorium, "Cea
/// Moloyn is doing nothing": 29 s of auto-attacks from 6.7-10 yalms after Hypercharge, and stretches of minutes
/// through the run.)
pub fn weapon_range(range: i8, ranged_weapon: bool) -> i8 {
    if range < 0 && ranged_weapon {
        RANGED_WEAPON_REACH
    } else {
        range
    }
}

/// How far an action reaches between the user's and its target's edges (`KnownAction::range`), if it's used on
/// another.
pub fn action_reach(range: i8) -> Option<f32> {
    match range {
        ..0 => Some(3.0),
        0 => None,
        yalms => Some(yalms as f32),
    }
}

/// Past the edge's reach of the action, the target `rotation_distance` away (from its edge, as if its hitbox were a
/// player's: the user's and its target's edges are a player's hitbox apart beyond that.) A little allowance, as the
/// client gives a player's.
pub fn out_of_reach(range: i8, rotation_distance: f32) -> bool {
    action_reach(range).is_some_and(|reach| {
        rotation_distance - crate::server::action::PLAYER_HITBOX_RADIUS * 2.0 > reach + 0.5
    })
}

/// What an action's script says about it, as far as choosing goes: its `POTENCY`, and its `DURATION` if it puts a
/// damage over time on the target (`damage_over_time`.)
/// A tick's run (at `NPC_RUN_SPEED`) from `here` along `path`, taking off the points it passes: where it got to and the
/// way it faces, on the floor under it, or None if it didn't get anywhere.
pub(crate) fn run_along(
    navmesh: &crate::navmesh::Navmesh,
    collision: Option<&Collision>,
    here: Vec3A,
    path: &mut std::collections::VecDeque<Vec3A>,
    walled_for: Duration,
) -> (Option<(Vec3A, f32)>, bool) {
    run_along_at(navmesh, collision, here, path, walled_for, NPC_RUN_SPEED)
}

/// `run_along` at `speed` yalms a second (a world bot on its mount: `world_bot_life::RIDE_SPEED`.)
pub(crate) fn run_along_at(
    navmesh: &crate::navmesh::Navmesh,
    collision: Option<&Collision>,
    here: Vec3A,
    path: &mut std::collections::VecDeque<Vec3A>,
    walled_for: Duration,
    speed: f32,
) -> (Option<(Vec3A, f32)>, bool) {
    let mut at = here;
    let mut left = speed * BEHAVIOR_TICK_SECONDS;
    while left > 0.0
        && let Some(next) = path.front().copied()
    {
        let distance = at.distance(next);
        if distance <= left {
            at = next;
            left -= distance;
            path.pop_front();
        } else {
            at += (next - at) * (left / distance);
            left = 0.0;
        }
    }
    let facing = f32::atan2(at.x - here.x, at.z - here.z);
    let (at, blocked) = walk_like_a_player(navmesh, collision, here, at, walled_for);
    let flat = Vec3A::new(at.x - here.x, 0.0, at.z - here.z).length();
    if flat < 0.05 {
        return (None, blocked);
    }
    (Some((at, facing)), blocked)
}

/// How far apart the leader's footsteps are kept (yalms; `Instance::footsteps`), how many, and how near one a bot is
/// on ground they walked.
const FOOTSTEP_EVERY: f32 = 0.7;

/// Where `player` walked (`Instance::footsteps`): a step every `FOOTSTEP_EVERY` yalms, the last `FOOTSTEPS`. Kept for
/// every player (`npc_behavior`): bots follow their leader's, and an enemy cut off from whom it chases goes round by
/// where they went.
pub(crate) fn record_footstep(instance: &mut Instance, player: ObjectId, position: Vec3A) {
    let steps = instance.footsteps.entry(player).or_default();
    if steps
        .back()
        .is_none_or(|last| last.distance(position) >= FOOTSTEP_EVERY)
    {
        steps.push_back(position);
        while steps.len() > FOOTSTEPS {
            steps.pop_front();
        }
    }
}
const FOOTSTEPS: usize = 400;
pub const TRODDEN_WITHIN: f32 = 1.5;
/// The trail's nearest step to a bot this far off at most is where it joins it.
const TRAIL_JOIN: f32 = 4.0;

/// How much higher than the ground its player walked on nearby a bot may stand before it's put down on that ground
/// (where the collision has a floor within `PLAYERS_FLOOR_WITHIN` of their step), and how near (across) a step of
/// theirs counts. It was 0.5 (2026-11-21), and Castrum Meridianum's bots walked 0.38 to 0.5 over the road there
/// (Bob's mark of 2026-11-23, "characters are in the air", at (-4.2, 70.8, 62.7): the server had them at 70.3 to 71.4,
/// retail's players at 70.6 to 70.88 within a yalm, capture 281f92fb). Every bot put down that day (17) had been on the
/// same surface over it, material 0x7006, from 0.50 to 0.97 up: none of it is ground players stand on.
const OVER_THE_PLAYERS_GROUND: f32 = 0.25;
const PLAYERS_FLOOR_WITHIN: f32 = 0.5;
const PLAYERS_GROUND_WITHIN: f32 = 1.5;

/// `at`, on the ground its player walked on there when the zone's collision has it standing higher (by more than
/// `OVER_THE_PLAYERS_GROUND`) and has a floor at the player's height too: the player's client is the truth of which
/// floor is the ground. Castrum Meridianum's road has something about a yalm over it in places, which a bot's step
/// (up to `climb`, on a slope) took it onto, and it walked on a yalm up in the air where the player walked on the
/// road (Bob, 2026-11-21: "Thalvath Mos is standing in the air everyone else isn't … walking in the road"; the
/// server had him 0.75 to 1.0 over the others and the player there.)
fn on_the_players_ground(collision: Option<&Collision>, trail: &[Vec3A], at: Vec3A) -> Vec3A {
    let Some(collision) = collision else {
        return at;
    };
    let flat = |a: Vec3A, b: Vec3A| Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length();
    let Some(step) = trail
        .iter()
        .rev()
        .filter(|step| flat(**step, at) <= PLAYERS_GROUND_WITHIN)
        .min_by(|a, b| flat(**a, at).total_cmp(&flat(**b, at)))
    else {
        return at;
    };
    if at.y - step.y <= OVER_THE_PLAYERS_GROUND {
        return at;
    }
    // Only a floor below the one it's on (`floor` takes the highest in reach.)
    match collision.floor(
        at.x,
        at.z,
        (step.y + PLAYERS_FLOOR_WITHIN).min(at.y - OVER_THE_PLAYERS_GROUND),
        step.y - PLAYERS_FLOOR_WITHIN,
    ) {
        Some(y) => {
            // Which surface it was on, for the bundles: what the collision has there that the client doesn't.
            let over = collision.floor_material(at.x, at.z, at.y + 0.1, at.y - 0.1);
            tracing::info!(
                "Party bot at {at}: {:.2} over the ground its player walked on; put down on it ({y:.2}). It was on a surface of material {:#x}",
                at.y - step.y,
                over.map(|(_, material)| material).unwrap_or(0)
            );
            Vec3A::new(at.x, y, at.z)
        }
        None => at,
    }
}

/// A path for a bot at `here` after its player the way they walked (`trail`, oldest first) to `spot`: from the step
/// nearest it (within `TRAIL_JOIN`) on through the later ones, then to the spot. None when it isn't near their way.
fn along_the_trail(
    trail: &[Vec3A],
    here: Vec3A,
    spot: Vec3A,
) -> Option<std::collections::VecDeque<Vec3A>> {
    let flat = |a: Vec3A, b: Vec3A| Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length();
    let (join, _) = trail
        .iter()
        .enumerate()
        .map(|(index, step)| (index, flat(*step, here)))
        .filter(|(_, distance)| *distance <= TRAIL_JOIN)
        // The latest of the nearest (a way walked twice: the later.)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))?;
    let mut path: std::collections::VecDeque<Vec3A> = trail[join..].iter().copied().collect();
    // Not past the spot: up to the step nearest it.
    if let Some((end, _)) = path
        .iter()
        .enumerate()
        .min_by(|a, b| flat(*a.1, spot).total_cmp(&flat(*b.1, spot)))
    {
        path.truncate(end + 1);
    }
    path.push_back(spot);
    Some(path)
}

/// How long the zone's collision may hold a bot up on its navmesh path before it goes on anyway: something in the
/// collision that isn't there for players. Bob's Copperbell Mines bundle of 2026-10-27: the three bots never left the
/// entrance, stopped a yalm or two in by the zone's collision while he walked off, most likely the duty's entrance
/// barrier (in the collision kawari-navimesh writes, gone for players once the duty starts.)
const WALL_PATIENCE: Duration = Duration::from_secs(2);
/// A bot this far (yalms, any way) from the one it follows, out of combat, for `CATCH_UP_AFTER`, is put beside them:
/// where it can't walk after them (the Copperbell Mines' lift went 30 yalms down and left the bots at the top, Bob's
/// bundle of 2026-10-27.) Retail's Duty Support members are always with the party; how they come down a lift isn't
/// recorded.
const CATCH_UP_DISTANCE: f32 = 25.0;
const CATCH_UP_AFTER: Duration = Duration::from_secs(3);

/// A bot's step from `here` to `to` as a player would take it: on the zone's collision (the floor under it, stopped by
/// walls, down off ledges after the player), or, until the zone has one, on the navmesh's floor under it.
/// Whether it was stopped is returned too. Held up `WALL_PATIENCE` or longer, it goes on to `to` anyway when `to` is
/// walkable ground (on the navmesh, or a floor of the collision within a step of its feet: the wall is one players
/// don't have), on the floor there; elsewhere a wall still stops it (a cliff it would go up.) A gimmick the director
/// put up (a sealed boss room's wall: `Walk::sealed`) always stops it, as it stops a player; another one standing
/// stops it as any wall does (Bob's Copperbell Mines bundle of 2026-10-27: one by the first lift that he walked through,
/// never hidden, held all three until they were put beside him.)
fn walk_like_a_player(
    navmesh: &crate::navmesh::Navmesh,
    collision: Option<&Collision>,
    here: Vec3A,
    mut to: Vec3A,
    walled_for: Duration,
) -> (Vec3A, bool) {
    if let Some(collision) = collision {
        // Down as far as its way goes, not off a ledge its way doesn't (`path_max_drop`.)
        let walk = collision.walk(
            here,
            to,
            crate::server::npc_behavior::path_max_drop(here, to),
        );
        // Said once, as its patience runs out, for the bundles.
        let patience_ran_out = walled_for >= WALL_PATIENCE
            && walled_for < WALL_PATIENCE + Duration::from_secs_f32(BEHAVIOR_TICK_SECONDS);
        // A bump the navmesh walks over is no wall: a player steps over it. Low (only `Walk::low`), not a gimmick, and
        // on the navmesh's way: the Praetorium's rubble outside its blasted wall held the bots 2-3 s at each piece,
        // about 10 s in all (Bob's mark and screenshot of 2026-11-26: "it adds bumps to the ground that the bots are
        // visibly getting stuck on"; the log's "held it up at (244.5, 156.1, -37.3)".)
        let bump = walk.blocked
            && walk.low
            && walk.gimmick.is_none()
            && crate::server::npc_behavior::navmesh_lets_past(navmesh, here, to);
        if walk.blocked && (walled_for >= WALL_PATIENCE || bump) {
            if let Some(gimmick) = walk.gimmick
                && walk.sealed
            {
                if patience_ran_out {
                    tracing::info!(
                        "Party bot at {here}: held up by the gimmick of event object {gimmick} (layout ID), put up by the director; it waits, as a player would"
                    );
                }
                return (walk.at, true);
            }
            // Nor past one between it and where it'd go on to (held up by the wall beside a door the director
            // shows shut, it went on through the door: Bob's Haukke Manor bundle 20261103-051833.)
            if collision.crosses_sealed(here, to) {
                if patience_ran_out {
                    tracing::info!(
                        "Party bot at {here}: held up by the zone's collision, with a gimmick the director put up between it and {to}; it waits"
                    );
                }
                return (walk.at, true);
            }
            // Nor through a wall the navmesh goes round (an arena's side: `navmesh_lets_past`, Bob's mark of
            // 2026-11-22.)
            // Round it instead, as a player steps round the end of a wall (`Collision::round_the_corner`): it stood
            // for good where its way met one head-on (Bob's marks of 2026-11-24 in the Praetorium.)
            if !crate::server::npc_behavior::navmesh_lets_past(navmesh, here, to) {
                let round = collision.round_the_corner(
                    walk.at,
                    to,
                    crate::server::npc_behavior::path_max_drop(here, to),
                );
                if patience_ran_out {
                    tracing::info!(
                        "Party bot at {here}: held up by a wall the navmesh goes round on its way to {to}; {}",
                        if round.is_some() {
                            "stepping round it"
                        } else {
                            "it stays"
                        }
                    );
                }
                return (round.unwrap_or(walk.at), true);
            }
            if let Some(gimmick) = walk.gimmick
                && patience_ran_out
            {
                tracing::info!(
                    "Party bot at {here}: held up by the gimmick of event object {gimmick} (layout ID), which the director hasn't touched; on past it"
                );
            }
            // No deeper than its way goes down (the navmesh's floor 3 yalms down is another storey.)
            let lowest = here.y - crate::server::npc_behavior::path_max_drop(here, to);
            let ground = navmesh
                .ground_under(to)
                .map(|ground| ground.y)
                .filter(|y| *y >= lowest)
                .or_else(|| {
                    collision.floor(
                        to.x,
                        to.z,
                        here.y + collision.climb,
                        here.y - collision.climb,
                    )
                });
            if let Some(y) = ground {
                let settled = collision.settle(Vec3A::new(to.x, y, to.z));
                return (settled, false);
            }
            let round = collision.round_the_corner(
                walk.at,
                to,
                crate::server::npc_behavior::path_max_drop(here, to),
            );
            if patience_ran_out {
                tracing::info!(
                    "Party bot at {here}: held up by the zone's collision, and no ground on the navmesh or the collision at {to} to go on to; {}",
                    if round.is_some() {
                        "stepping round it"
                    } else {
                        "it stays"
                    }
                );
            }
            if let Some(round) = round {
                return (round, true);
            }
        }
        return (walk.at, walk.blocked);
    }
    if let Some(ground) = navmesh.ground_under(to) {
        to.y = ground.y;
    }
    (to, false)
}

pub fn script_facts(source: &str) -> (u32, Option<f32>) {
    let number = |name: &str| {
        source.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == name)
                .then(|| value.trim().split_whitespace().next()?.parse::<f32>().ok())?
        })
    };
    let potency = number("POTENCY").unwrap_or(0.0) as u32;
    let dot = source
        .contains("damage_over_time")
        .then(|| number("DURATION"))
        .flatten();
    (potency, dot)
}

impl GameData {
    /// The combat class or job called `name`: its name (any language the server reads, ignoring case and spaces), its
    /// English name or its abbreviation, e.g. "whitemage", "White Mage" or "WHM".
    pub fn find_combat_classjob(&mut self, name: &str) -> Option<u8> {
        let wanted = normalise(name);
        self.classjob_sheet
            .into_iter()
            .flatten_subrows()
            .find(|(_, row)| {
                row.Role != 0
                    && [&row.Name, &row.NameEnglish, &row.Abbreviation]
                        .iter()
                        .any(|text| normalise(&text.to_string()) == wanted)
            })
            .map(|(id, _)| id as u8)
    }

    /// A class's Role (1 tank, 2 melee, 3 ranged, 4 healer), ClassJobParent and PrimaryStat.
    pub fn classjob_role(&mut self, classjob: u8) -> Option<(u8, u8, u8)> {
        let row = self.classjob_sheet.row(classjob as u32)?;
        Some((row.Role, row.ClassJobParent, row.PrimaryStat))
    }

    /// Which of `items` (a quest's rewards, say) `classjob` can wear by `level`, and where: (EquipSlotCategory, item
    /// level, item ID), a two-handed weapon in the main hand's slot; PvP gear left out. For world bots' quest gear
    /// (`questing`.)
    pub fn gear_among(
        &mut self,
        classjob: u8,
        level: u8,
        wearable: &HashSet<u8>,
        items: &[u32],
    ) -> Vec<(u8, u16, u32)> {
        let wears = self.classjob_categories_with(classjob);
        let mut gear = Vec::new();
        for id in items {
            let Some(row) = self.item_sheet.row(*id) else {
                continue;
            };
            if row.LevelEquip == 0
                || row.LevelEquip > level
                || row.EquipSlotCategory == 0
                || row.IsPvP
                || !can_wear(wearable, row.EquipRestriction)
                || !wears.contains(&row.ClassJobCategory)
            {
                continue;
            }
            let slot = if row.EquipSlotCategory == TWO_HANDED {
                MAIN_HAND
            } else {
                row.EquipSlotCategory
            };
            if slot == MAIN_HAND || slot == OFF_HAND || ARMOUR_SLOTS.contains(&slot) {
                gear.push((slot, row.LevelItem, *id));
            }
        }
        gear
    }

    /// The highest item level a bot's gear counts at `level`: retail's sync for it (ParamGrow.ItemLevelSync: the
    /// level itself to 49, 130 at 50), through A Realm Reborn's levels; none above (as before: unchecked there.)
    pub fn bot_item_level_cap(&mut self, level: u8) -> Option<u16> {
        (level <= ARR_MAX_LEVEL).then(|| {
            self.get_param_grow(level as u32)
                .map(|grow| grow.ItemLevelSync)
                .filter(|sync| *sync > 0)
                .unwrap_or(level as u16)
        })
    }

    /// The best gear `classjob` can wear at `level`: for each slot, the item of the highest item level it can equip
    /// (rarity, then the newest, breaking ties), PvP gear left out. Returns (EquipSlotCategory, item ID) pairs, a
    /// ring twice.
    pub fn best_gear(&mut self, classjob: u8, level: u8, wearable: &HashSet<u8>) -> Vec<(u8, u32)> {
        let wears = self.classjob_categories_with(classjob);
        let mut best: HashMap<u8, (u16, u8, u32)> = HashMap::new();
        let mut second_ring: Option<(u16, u8, u32)> = None;
        // The Item sheet's gear, read through once and kept: reading every row for each bot made took about 45 ms a
        // bot with the sheets below (the world's first tick held it for 45 s making 927 world bots, with no one able
        // to log in: Bob's bundles of 2026-11-14, "The world server is stuck"), and a Duty Finder party's bots or a
        // marketboard's stalled everyone the same way in play.
        let rows = match &self.bot_gear_rows {
            Some(rows) => rows.clone(),
            None => {
                let rows: std::sync::Arc<Vec<GearRow>> = std::sync::Arc::new(
                    self.item_sheet
                        .into_iter()
                        .flatten_subrows()
                        .filter(|(_, row)| row.LevelEquip > 0 && row.EquipSlotCategory > 0)
                        .map(|(id, row)| GearRow {
                            id,
                            slot: row.EquipSlotCategory,
                            category: row.ClassJobCategory,
                            level_equip: row.LevelEquip,
                            item_level: row.LevelItem,
                            rarity: row.Rarity,
                            pvp: row.IsPvP,
                            unique: row.IsUnique,
                            restriction: row.EquipRestriction,
                        })
                        .collect(),
                );
                self.bot_gear_rows = Some(rows.clone());
                rows
            }
        };
        // Up to level 50 (A Realm Reborn's gear) an item's level is its equip level, and nothing better is worn at that
        // level: later items that any level may wear (LevelEquip 1-50) come with item levels far above it. Taken as
        // the best, they gave level-43 Duty Finder bots in the Stone Vigil 5736, 4345 and 3919 HP, where retail's
        // party members there had 2422, 1662 and 1678 at level 41 (Bob's Chronofoil capture 1cefedf4) and a level 41
        // White Mage 1458: his Cure II, 682, took eight casts to fill the tank (bundle 20261110-134029).
        //
        // The level itself was the cap until 2026-12-05, which is right below 50 and wrong at it: retail syncs gear
        // to ParamGrow.ItemLevelSync, the level's own number up to 49 and 130 at 50, and the others of retail's
        // party in Thornmarch (Hard) had 5636 to 6437 HP (tanks 6416 to 8772) where the bots' item level 50 gave
        // 2209 to 2514 (tanks 3510 and 3587) against hits of 1700 to 1800 (`GameData::bot_item_level_cap`.)
        let item_level_cap = self.bot_item_level_cap(level).unwrap_or(u16::MAX);
        // A job that begins above this level (a Sage or a Gunbreaker at 50: only ever there synced down) has no
        // weapon of its own it may equip yet, and was given whatever anyone may hold (an item level 1 one: the
        // Sage's heals and spells came to nothing). Its first own weapon instead, counted at the cap
        // (`bot_parameters` syncs it, as retail does a synced player's.)
        let begins_later = self
            .get_starting_level(classjob as u16)
            .is_some_and(|starts| starts > level);
        let mut first_weapon: Option<(u8, u16, u32)> = None;
        for &GearRow {
            id,
            slot,
            category,
            level_equip,
            item_level,
            rarity,
            pvp,
            unique,
            restriction,
        } in rows.iter()
        {
            if begins_later
                && !pvp
                && level_equip > level
                && (slot == MAIN_HAND || slot == TWO_HANDED)
                && can_wear(wearable, restriction)
                && wears.contains(&category)
                && first_weapon.is_none_or(|first| (level_equip, item_level, id) < first)
            {
                first_weapon = Some((level_equip, item_level, id));
            }
            if pvp
                || level_equip > level
                || item_level > item_level_cap
                || !can_wear(wearable, restriction)
            {
                continue;
            }
            let slot = if slot == TWO_HANDED { MAIN_HAND } else { slot };
            if slot != MAIN_HAND && slot != OFF_HAND && !ARMOUR_SLOTS.contains(&slot) {
                continue;
            }
            if !wears.contains(&category) {
                continue;
            }
            let key = (item_level, rarity, id);
            match best.get(&slot) {
                Some(current) if *current >= key => {
                    // Not the best ring, but maybe the best other one.
                    if slot == RING && second_ring.is_none_or(|ring| ring < key) {
                        second_ring = Some(key);
                    }
                }
                current => {
                    if slot == RING {
                        // The old best is now the second ring; a non-unique best can be worn twice.
                        let previous = current.copied();
                        second_ring = if unique { previous } else { Some(key) };
                    }
                    best.insert(slot, key);
                }
            }
        }

        if let Some((_, item_level, id)) = first_weapon {
            best.insert(MAIN_HAND, (item_level, 0, id));
        }
        // A two-handed weapon leaves no room for an off-hand item.
        let two_handed = best
            .get(&MAIN_HAND)
            .and_then(|(_, _, id)| self.item_sheet.row(*id))
            .is_some_and(|row| row.EquipSlotCategory == TWO_HANDED);
        if two_handed {
            best.remove(&OFF_HAND);
        }

        let mut gear: Vec<(u8, u32)> = best.iter().map(|(slot, (_, _, id))| (*slot, *id)).collect();
        if let Some((_, _, id)) = second_ring {
            gear.push((RING, id));
        }
        gear.sort();
        gear
    }

    /// The brace actions (`dodge::BRACE_ACTIONS`) `classjob` has learnt by `level`, with their recast in seconds, in
    /// that list's order.
    pub fn brace_actions(&mut self, classjob: u8, level: u8) -> Vec<(u32, dodge::Brace, f32)> {
        static CATEGORIES: std::sync::LazyLock<Mutex<HashMap<u8, HashSet<u8>>>> =
            std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));
        let cached = CATEGORIES.lock().get(&classjob).cloned();
        let categories = match cached {
            Some(categories) => categories,
            None => {
                let categories = self.classjob_categories_with(classjob);
                CATEGORIES.lock().insert(classjob, categories.clone());
                categories
            }
        };
        dodge::BRACE_ACTIONS
            .iter()
            .filter_map(|(id, brace)| {
                let row = self.action_sheet.row(*id)?;
                (row.ClassJobLevel > 0
                    && row.ClassJobLevel <= level
                    && categories.contains(&row.ClassJobCategory))
                .then_some((*id, *brace, row.Recast100ms as f32 / 10.0))
            })
            .collect()
    }

    /// Every ClassJobCategory row that includes `classjob` (its column, after the row's name), reading the sheet once.
    fn classjob_categories_with(&mut self, classjob: u8) -> HashSet<u8> {
        if let Some(categories) = self.bot_class_categories.get(&classjob) {
            return categories.clone();
        }
        let categories = self.read_classjob_categories_with(classjob);
        // Not kept when the sheet couldn't be read (empty), so it's tried again.
        if !categories.is_empty() {
            self.bot_class_categories
                .insert(classjob, categories.clone());
        }
        categories
    }

    fn read_classjob_categories_with(&mut self, classjob: u8) -> HashSet<u8> {
        let config = get_config();
        let Ok(sheet) = self
            .resource
            .read_excel_sheet_header("ClassJobCategory")
            .and_then(|exh| {
                self.resource
                    .read_excel_sheet(&exh, "ClassJobCategory", config.world.language())
            })
        else {
            return HashSet::new();
        };
        let mut categories = HashSet::new();
        for category in 0..=u8::MAX {
            if sheet
                .row(category as u32)
                .and_then(|row| {
                    row.columns
                        .get(classjob as usize + 1)
                        .and_then(|column| column.into_bool().copied())
                })
                .unwrap_or(false)
            {
                categories.insert(category);
            }
        }
        categories
    }

    /// The actions `classjob` (or its base class, `parent`) has learned by `level` that `usable` says the server can
    /// perform (has a script for): player actions only, no PvP or role actions.
    fn class_actions(
        &mut self,
        classjob: u8,
        parent: u8,
        level: u8,
        usable: &HashMap<u32, String>,
    ) -> Vec<ClassAction> {
        let mut actions = Vec::new();
        for (id, row) in self.action_sheet.into_iter().flatten_subrows() {
            let class = row.ClassJob;
            if !row.IsPlayerAction
                || row.IsPvP
                || row.IsRoleAction
                || row.ClassJobLevel == 0
                || row.ClassJobLevel > level
                || class < 0
                || (class as u8 != classjob && class as u8 != parent)
                || !usable.contains_key(&id)
            {
                continue;
            }
            // The registered path is the script file itself (`KawariLuaState::action_scripts`.)
            let source = std::fs::read_to_string(&usable[&id]).unwrap_or_default();
            let (potency, dot_seconds) = script_facts(&source);
            actions.push(ClassAction {
                id,
                level: row.ClassJobLevel,
                gcd: row.CooldownGroup == crate::server::GCD_GROUP
                    || row.AdditionalCooldownGroup == crate::server::GCD_GROUP,
                combo_from: row.ActionCombo as u32,
                hostile: row.CanTargetHostile,
                single_target: row.CastType <= 1,
                heals: !row.CanTargetHostile && (row.CanTargetParty || row.CanTargetAlly),
                over_time: source.contains("heal_over_time"),
                area: row.CastType == 2,
                range: row.Range,
                potency,
                dot_seconds,
                recast: row.Recast100ms as f32 / 10.0,
                mp_cost: if row.PrimaryCostType == 3 {
                    row.PrimaryCostValue as u32 * 100
                } else {
                    0
                },
            });
        }
        actions
    }
}

impl GameData {
    /// The actions `classjob` (or `parent`) reaches through others it knows by `level` and that the server can perform:
    /// the sheet's non-player actions of the job (no PvP), as a Dancer's steps and finishes (Emboite to Pirouette,
    /// Single and Double Standard Finish) after Standard Step. Its rotation script uses them; with them missing from what
    /// the bot knew, Bob's Dancer bot used Standard Step and stood 15 s each time while it ran out (84 s of 145 of the
    /// Praetorium's last boss's first part, 2026-11-27).
    pub(crate) fn class_followups(
        &mut self,
        classjob: u8,
        parent: u8,
        level: u8,
        usable: &HashMap<u32, String>,
    ) -> Vec<ClassAction> {
        let mut actions = Vec::new();
        for (id, row) in self.action_sheet.into_iter().flatten_subrows() {
            if !is_followup(
                row.IsPlayerAction,
                row.IsPvP,
                row.ClassJobLevel,
                row.ClassJob,
                classjob,
                parent,
                level,
            ) || !usable.contains_key(&id)
            {
                continue;
            }
            actions.push(ClassAction {
                id,
                level: row.ClassJobLevel,
                gcd: row.CooldownGroup == crate::server::GCD_GROUP
                    || row.AdditionalCooldownGroup == crate::server::GCD_GROUP,
                combo_from: row.ActionCombo as u32,
                hostile: row.CanTargetHostile,
                single_target: row.CastType <= 1,
                heals: !row.CanTargetHostile && (row.CanTargetParty || row.CanTargetAlly),
                over_time: false,
                area: row.CastType == 2,
                range: row.Range,
                potency: 0,
                dot_seconds: None,
                recast: row.Recast100ms as f32 / 10.0,
                mp_cost: 0,
            });
        }
        actions
    }
}

/// The attacks a world bot questing as `classjob` at `level` uses on its quest's enemies (`questing`): its single-target
/// weaponskills and spells on the GCD that the server has scripts for, the newest three.
#[allow(dead_code)] // Used by the questing bots as they're wired in (`questing`.)
pub(crate) fn quest_attacks(
    game_data: &mut GameData,
    classjob: u8,
    level: u8,
    usable: &HashMap<u32, String>,
) -> Vec<(u32, i8)> {
    let parent = game_data
        .classjob_role(classjob)
        .map(|(_, parent, _)| parent)
        .unwrap_or(classjob);
    let mut attacks: Vec<ClassAction> = game_data
        .class_actions(classjob, parent, level, usable)
        .into_iter()
        .filter(|action| action.hostile && action.single_target && action.gcd && !action.heals)
        .collect();
    attacks.sort_by_key(|action| std::cmp::Reverse(action.level));
    attacks.truncate(3);
    attacks
        .into_iter()
        .map(|action| (action.id, action.range))
        .collect()
}

/// Lower case without spaces, apostrophes or hyphens, for matching class names.
fn normalise(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// A bot's rotation from its class's actions (a heuristic until bots' rotations are recorded), single-target attacks
/// only: its abilities off the GCD whenever they're ready; its combos, each step after the one it follows (the highest
/// level first, so a combo runs to its end); its damage over time spells and weaponskills re-applied as they wear off
/// (their scripts' `DURATION`, less a little); and its filler: the highest level combo starter, or else its strongest
/// plain weaponskill or spell (its script's `POTENCY`). Weaker plain ones (Stone once there's Stone II) aren't used.
fn build_rotation(actions: &[ClassAction]) -> Rotation {
    let attacks: Vec<&ClassAction> = actions
        .iter()
        .filter(|action| action.hostile && action.single_target)
        .collect();
    let starters: HashSet<u32> = attacks
        .iter()
        .filter(|action| action.combo_from != 0)
        .map(|action| action.combo_from)
        .collect();
    let by_level_desc = |list: &mut Vec<&ClassAction>| {
        list.sort_by(|a, b| b.level.cmp(&a.level).then(b.id.cmp(&a.id)))
    };

    let mut abilities: Vec<&ClassAction> = attacks.iter().copied().filter(|a| !a.gcd).collect();
    let mut combos: Vec<&ClassAction> = attacks
        .iter()
        .copied()
        .filter(|a| a.gcd && a.combo_from != 0)
        .collect();
    let mut dots: Vec<&ClassAction> = attacks
        .iter()
        .copied()
        .filter(|a| a.gcd && a.combo_from == 0 && a.dot_seconds.is_some())
        .collect();
    let mut plain: Vec<&ClassAction> = attacks
        .iter()
        .copied()
        .filter(|a| a.gcd && a.combo_from == 0 && a.dot_seconds.is_none())
        .collect();
    by_level_desc(&mut abilities);
    by_level_desc(&mut combos);
    by_level_desc(&mut dots);
    by_level_desc(&mut plain);

    let filler = plain
        .iter()
        .find(|a| starters.contains(&a.id))
        .or_else(|| plain.iter().max_by_key(|a| (a.potency, a.level, a.id)))
        .map(|a| a.id);

    let mut entries = Vec::new();
    for action in abilities.into_iter().chain(combos) {
        entries.push(RotationAction {
            action: action.id,
            ..Default::default()
        });
    }
    for action in dots {
        entries.push(RotationAction {
            action: action.id,
            refresh: action
                .dot_seconds
                .map(|seconds| (seconds - DOT_REFRESH_EARLY).max(BOT_PACE)),
            ..Default::default()
        });
    }
    if let Some(filler) = filler {
        entries.push(RotationAction {
            action: filler,
            ..Default::default()
        });
    }
    Rotation {
        pace: BOT_PACE,
        actions: entries,
        ring: Vec::new(),
        gaps: Vec::new(),
    }
}

/// A tank's area enmity combo starter: its highest level hostile area weaponskill around itself on the GCD that
/// doesn't follow another (Total Eclipse, Overpower.)
fn tank_aoe_action(actions: &[ClassAction]) -> Option<u32> {
    actions
        .iter()
        .filter(|a| a.hostile && a.area && a.gcd && a.combo_from == 0)
        .max_by_key(|a| (a.level, a.id))
        .map(|a| a.id)
}

/// A tank's ranged attack, for pulling: its single-target weaponskill on the GCD that reaches furthest (Shield Lob,
/// Tomahawk.)
fn tank_pull_action(actions: &[ClassAction]) -> Option<u32> {
    actions
        .iter()
        .filter(|a| a.hostile && a.single_target && a.gcd && a.range as f32 >= TANK_PULL_RANGE)
        .max_by_key(|a| (a.range, a.level, a.id))
        .map(|a| a.id)
}

/// The actions that raise the dead: Raise (Conjurer and White Mage), Resurrection (Arcanist, Scholar, Summoner),
/// Ascend (Astrologian) and Egeiro (Sage), by their Action sheet IDs.
const RAISE_ACTIONS: [u32; 4] = [125, 173, 3603, 24287];

/// A healer's raise, of those its class has learnt (and Kawari has a script for), with its range.
fn raise_action(actions: &[ClassAction]) -> Option<(u32, f32)> {
    actions
        .iter()
        .filter(|a| RAISE_ACTIONS.contains(&a.id))
        .max_by_key(|a| (a.level, a.id))
        .map(|a| (a.id, a.range as f32))
}

/// Single-target GCD heals that need something the healer may not have: Afflatus Solace a Lily, Manifestation
/// Seraphism (the job guide, 7.x). The rotation scripts use them (`rotations/WhiteMage.lua`).
const GATED_HEALS: [u32; 2] = [16531, 37015];

/// The healer's heal: its highest level single-target heal on the GCD that needs nothing but MP. Not its raise, and
/// one that heals at once before one that only heals over time (`ClassAction::over_time`): "an action the party can
/// be the target of" took in both, so until 2026-12-05 a Sage's heal at every level from 12 was Egeiro (in Bob's run
/// of Thornmarch (Hard) the Sage bot cast it 28 times and Diagnosis never: 3884 HP healed in 7.5 minutes, all
/// Druochole, to his own 100,000), a Conjurer's or an Arcanist's from 12 to 29 their raise, and a White Mage's from 35
/// Regen alone.
/// Esuna, the healers' role action from level 10: a healer bot uses it on whoever of the party has something it takes
/// off, when nobody needs healing (`update_party`.) A role action, so not among what it `known`s.
pub const ESUNA: u32 = 7568;
pub const ESUNA_LEVEL: u8 = 10;

fn heal_action(actions: &[ClassAction]) -> Option<u32> {
    actions
        .iter()
        .filter(|a| a.heals && a.gcd && a.single_target && !GATED_HEALS.contains(&a.id))
        .filter(|a| !RAISE_ACTIONS.contains(&a.id))
        .max_by_key(|a| (!a.over_time, a.level, a.id))
        .map(|a| a.id)
}

/// The healer's heal for everyone round it (`PartyBot::area_heals`, used with `AREA_HEAL_HURT` of the party hurt):
/// its highest level one on the GCD around itself or its target, one that heals at once before one over time
/// (Medica before Medica II.) Until 2026-12-05 only Duty Support's healers had any: a Duty Finder healer bot healed
/// one member a GCD whatever had hit all eight.
fn area_heal_action(actions: &[ClassAction]) -> Option<u32> {
    actions
        .iter()
        .filter(|a| a.heals && a.gcd && a.area && !RAISE_ACTIONS.contains(&a.id))
        .max_by_key(|a| (!a.over_time, a.level, a.id))
        .map(|a| a.id)
}

/// `action` as a list that lasts (`PartyBot::area_heals` is a Duty Support kit's): one kept for each action.
fn lasting_list(action: u32) -> &'static [u32] {
    static LISTS: std::sync::LazyLock<Mutex<HashMap<u32, &'static [u32]>>> =
        std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));
    LISTS
        .lock()
        .entry(action)
        .or_insert_with(|| Box::leak(Box::new([action])))
}

/// Puts a glamour's pieces over the gear's looks: each in the slot its EquipSlotCategory fills (as the gear's
/// glamour, or as the item where the slot is empty), with its dyes, and the slots it covers (a coat over the legs)
/// emptied. Only the models change; the bot's stats are its gear's.
pub(crate) fn wear_glamour(
    game_data: &mut GameData,
    wearing: &mut Inventory,
    glamour: &glamour::Glamour,
    wearable: &HashSet<u8>,
) {
    // Which pieces went on, and which were left out and why, for the log (Bob's 2026-10-27 bundle: an Elezen bot's
    // feet showed nothing in "keeper of the lilacs", and nothing said which piece it was.)
    let mut worn = Vec::new();
    let mut left_out = Vec::new();
    for piece in &glamour.pieces {
        // A piece only some races or one sex may wear (Miqo'te's own, say) is left out for the rest: there's no model
        // of it for them, so it showed as nothing (Bob's 2026-10-23 bundle: a Viera in a Miqo'te loincloth). The slot
        // keeps its own gear's look.
        let restriction = game_data
            .item_sheet
            .row(piece.item_id)
            .map(|row| row.EquipRestriction)
            .unwrap_or(0);
        if !can_wear(wearable, restriction) {
            left_out.push(format!(
                "{} (EquipRestriction {restriction})",
                piece.item_id
            ));
            continue;
        }
        let Some(row) = game_data
            .equip_slot_category_sheet
            .row(piece.slot_category as u32)
        else {
            left_out.push(format!(
                "{} (no EquipSlotCategory {})",
                piece.item_id, piece.slot_category
            ));
            continue;
        };
        let model = game_data
            .item_sheet
            .row(piece.item_id)
            .map(|row| row.ModelMain)
            .unwrap_or(0);
        worn.push(format!(
            "{} (EquipSlotCategory {}, model {:#x}, stains {:?})",
            piece.item_id, piece.slot_category, model, piece.stains
        ));
        let equipped = &mut wearing.equipped;
        let slots: [(i8, &mut Item); 10] = [
            (row.Head, &mut equipped.head),
            (row.Body, &mut equipped.body),
            (row.Gloves, &mut equipped.hands),
            (row.Legs, &mut equipped.legs),
            (row.Feet, &mut equipped.feet),
            (row.Ears, &mut equipped.ears),
            (row.Neck, &mut equipped.neck),
            (row.Wrists, &mut equipped.wrists),
            (row.FingerL, &mut equipped.left_ring),
            (row.FingerR, &mut equipped.right_ring),
        ];
        for (fills, item) in slots {
            match fills {
                1 => {
                    if item.quantity == 0 {
                        *item = Item {
                            item_id: piece.item_id,
                            quantity: 1,
                            ..Default::default()
                        };
                    } else {
                        item.glamour_id = piece.item_id;
                    }
                    item.stains = piece.stains;
                }
                -1 => *item = Item::default(),
                _ => {}
            }
        }
    }
    tracing::info!(
        "Party bot glamour \"{}\": wears {}; left out {}",
        glamour.name,
        worn.join(", "),
        if left_out.is_empty() {
            "nothing".to_string()
        } else {
            left_out.join(", ")
        }
    );
}

/// Whether an item with this EquipRestriction (an EquipRaceCategory row; 0 for none) may be worn by the race and sex
/// whose wearable rows are `wearable` (`GameData::wearable_restrictions`). An empty set (the sheet couldn't be read)
/// allows everything, as before.
fn can_wear(wearable: &HashSet<u8>, restriction: u8) -> bool {
    restriction == 0 || wearable.is_empty() || wearable.contains(&restriction)
}

impl GameData {
    /// The EquipRaceCategory rows (items' EquipRestriction) this race and sex may wear: each row says which of the
    /// races, and which sexes, may wear its items (all of them, one sex, or one race's own gear.)
    pub fn wearable_restrictions(&mut self, race: Race, gender: Gender) -> HashSet<u8> {
        let key = (race as u8, gender as u8);
        if let Some(wearable) = self.bot_wearable.get(&key) {
            return wearable.clone();
        }
        let wearable = self.read_wearable_restrictions(race, gender);
        // Not kept when the sheet couldn't be read (empty), so it's tried again.
        if !wearable.is_empty() {
            self.bot_wearable.insert(key, wearable.clone());
        }
        wearable
    }

    fn read_wearable_restrictions(&mut self, race: Race, gender: Gender) -> HashSet<u8> {
        // A sheet with no text is in no language (its file has no `_en`): read with the server's, it wasn't found, so
        // every bot could wear anything (Bob's 2026-10-27 bundle: a Hyur woman in Miqo'te women's legs, item 3303,
        // EquipRestriction 11.)
        let language = get_config().world.language();
        let Ok(sheet) = icarus::EquipRaceCategory::EquipRaceCategorySheet::read_from(
            &mut self.resource,
            language,
        )
        .or_else(|_| {
            icarus::EquipRaceCategory::EquipRaceCategorySheet::read_from(
                &mut self.resource,
                physis::Language::None,
            )
        }) else {
            tracing::warn!(
                "Party bots: EquipRaceCategory couldn't be read, so they may wear any race's gear"
            );
            return HashSet::new();
        };
        sheet
            .into_iter()
            .flatten_subrows()
            .filter(|(id, row)| {
                let race_ok = match race {
                    Race::Hyur => row.Hyur,
                    Race::Elezen => row.Elezen,
                    Race::Lalafell => row.Lalafell,
                    Race::Miqote => row.Miqote,
                    Race::Roegadyn => row.Roegadyn,
                    Race::AuRa => row.AuRa,
                    Race::Hrothgar => row.Hrothgar,
                    Race::Viera => row.Viera,
                    Race::Unknown => true,
                };
                let sex_ok = match gender {
                    Gender::Male => row.Male,
                    Gender::Female => row.Female,
                };
                *id <= u8::MAX as u32 && race_ok && sex_ok
            })
            .map(|(id, _)| id as u8)
            .collect()
    }
}

/// Retail's Examine window for a party bot (ExamineCharacterInformation), as `(the 640 bytes before the name, the
/// 272 after)`. The layout is read from 13 of these in Bob's Chronofoil captures (2026-09 and 2026-10, numbers only),
/// each matched against the same player's SpawnPlayer and the Item sheet:
///
/// * 0: 4 (always), 1 (once 0), the class, the level; 6: the title (u16); 8: Grand Company and its rank; 32 and 40:
///   the main and off-hand weapon models (as in the spawn); 72: the average item level (u16: 790 at level 100, 7 at
///   level 23).
/// * 80: the 14 equipment slots in the equipment's own order (main hand, off hand, head, body, hands, belt, legs,
///   feet, ears, neck, wrists, right ring, left ring, soul crystal), 40 bytes each: the item (u32), its glamour's item
///   (u32), the crafter's content ID (u64), 1 for high quality (u8), a byte, five materia (u16 type, u16 grade),
///   and the two dyes.
/// * 640: the name (32 bytes, the struct's own field).
/// * 704 (32 into the second part): the look (26 bytes, as in the spawn); 732: the ten gear models (u32 each); 772:
///   their second dyes; 782: the two facewear IDs (u16); 816: the stats, as PlayerStats' first 30 (strength,
///   dexterity, vitality, intelligence, mind, piety, HP, MP, TP, GP, CP, delay, tenacity, attack power, defence,
///   direct hit, evasion, magic defence, critical hit, attack magic potency, healing magic potency, elemental bonus,
///   determination, skill speed, spell speed, haste, then the crafting and gathering four).
///
/// Left 0, as a bot has none: its title (a player's is their spawn's), Grand Company, the free company (16–24, all 0xFF or a value in some), the
/// byte at 10 and the u16 at 50 (57 in most, unknown), crafters and materia.
pub fn examine_bytes(
    common: &CommonSpawn,
    title: u16,
    equipped: Option<&EquippedStorage>,
    item_level: u16,
    stats: Option<&BaseParameters>,
) -> ([u8; 640], [u8; 272]) {
    let mut first = [0u8; 640];
    let mut second = [0u8; 272];

    first[0] = 4;
    first[1] = 1;
    first[2] = common.classjob_id;
    first[3] = common.level;
    put(&mut first, 32, &le_bytes(&common.main_weapon_model), 8);
    put(&mut first, 40, &le_bytes(&common.sec_weapon_model), 8);
    put(&mut first, 6, &title.to_le_bytes(), 2);
    put(&mut first, 72, &item_level.to_le_bytes(), 2);

    let nothing = EquippedStorage::default();
    let e = equipped.unwrap_or(&nothing);
    let slots = [
        &e.main_hand,
        &e.off_hand,
        &e.head,
        &e.body,
        &e.hands,
        &e.belt,
        &e.legs,
        &e.feet,
        &e.ears,
        &e.neck,
        &e.wrists,
        &e.right_ring,
        &e.left_ring,
        &e.soul_crystal,
    ];
    for (index, item) in slots.iter().enumerate() {
        if item.item_id == 0 {
            continue;
        }
        let at = 80 + index * 40;
        first[at..at + 4].copy_from_slice(&item.item_id.to_le_bytes());
        first[at + 4..at + 8].copy_from_slice(&item.glamour_id.to_le_bytes());
        first[at + 38] = item.stains[0];
        first[at + 39] = item.stains[1];
    }

    put(&mut second, 32, &le_bytes(&common.look), 26);
    put(&mut second, 60, &le_bytes(&common.models), 40);
    second[100..110].copy_from_slice(&common.second_model_stain_ids);
    second[110..112].copy_from_slice(&common.glasses_ids[0].to_le_bytes());
    second[112..114].copy_from_slice(&common.glasses_ids[1].to_le_bytes());
    let Some(stats) = stats else {
        return (first, second);
    };
    let values = [
        stats.strength,
        stats.dexterity,
        stats.vitality,
        stats.intelligence,
        stats.mind,
        stats.piety,
        common.max_health_points,
        common.max_resource_points as u32,
        stats.tp,
        stats.gp,
        stats.cp,
        stats.delay,
        stats.tenacity,
        stats.attack_power,
        stats.defense,
        stats.direct_hit_rate,
        stats.evasion,
        stats.magic_defense,
        stats.critical_hit,
        stats.attack_magic_potency,
        stats.healing_magic_potency,
        stats.elemental_bonus,
        stats.determination,
        stats.skill_speed,
        stats.spell_speed,
        stats.haste,
        stats.craftmanship,
        stats.control,
        stats.gathering,
        stats.perception,
    ];
    for (index, value) in values.iter().enumerate() {
        let at = 144 + index * 4;
        second[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    (first, second)
}

/// `value` as binrw writes it, little-endian.
fn le_bytes<T>(value: &T) -> Vec<u8>
where
    T: for<'a> binrw::BinWrite<Args<'a> = ()>,
{
    let mut cursor = std::io::Cursor::new(Vec::new());
    let _ = value.write_le(&mut cursor);
    cursor.into_inner()
}

/// Copies up to `max` of `bytes` into `into` at `at`.
fn put(into: &mut [u8], at: usize, bytes: &[u8], max: usize) {
    let count = bytes.len().min(max).min(into.len().saturating_sub(at));
    into[at..at + count].copy_from_slice(&bytes[..count]);
}

/// The look's bytes the character creator sets by picking from a list that differs by race, clan and sex: the
/// face, the hairstyle, and the ears or tail (CustomizeData's 5th, 6th and 22nd bytes, as CharaMakeType's menus
/// number them).
const CUSTOMIZE_FACE: u32 = 5;
const CUSTOMIZE_HAIR: u32 = 6;
const CUSTOMIZE_RACE_FEATURE: u32 = 22;

/// One race, clan and sex the character creator offers (a CharaMakeType row), and its choices for the face,
/// hairstyle and ears or tail.
#[derive(Debug, Clone, PartialEq)]
pub struct CreatorLook {
    pub race: u8,
    pub tribe: u8,
    pub gender: u8,
    pub faces: Vec<u8>,
    pub hairstyles: Vec<u8>,
    pub race_features: Vec<u8>,
}

/// An Item row that's gear, as `GameData::best_gear` needs it (kept: `GameData::bot_gear_rows`.)
#[derive(Debug, Clone, Copy)]
pub struct GearRow {
    pub id: u32,
    pub slot: u8,
    pub category: u8,
    pub level_equip: u8,
    pub item_level: u16,
    pub rarity: u8,
    pub pvp: bool,
    pub unique: bool,
    pub restriction: u8,
}

impl GameData {
    /// Every race, clan and sex the character creator offers, with the faces, hairstyles and ears or tails it lists
    /// for each: CharaMakeType's rows, each menu's options for those three bytes (a menu's `Customize` is the byte it
    /// sets), the hairstyles' through CharaMakeCustomize (a hairstyle option is a row of it, whose FeatureID is the
    /// byte). A menu whose options aren't the byte's values (an icon's ID, over 255) counts 1 up to its number of
    /// options. Empty if the sheets can't be read.
    pub fn creator_looks(&mut self) -> std::sync::Arc<Vec<CreatorLook>> {
        if let Some(looks) = &self.bot_creator_looks {
            return looks.clone();
        }
        let looks = std::sync::Arc::new(self.read_creator_looks());
        // Not kept when the sheets couldn't be read (empty), so they're tried again.
        if !looks.is_empty() {
            self.bot_creator_looks = Some(looks.clone());
        }
        looks
    }

    fn read_creator_looks(&mut self) -> Vec<CreatorLook> {
        let language = get_config().world.language();
        let Ok(types) =
            icarus::CharaMakeType::CharaMakeTypeSheet::read_from(&mut self.resource, language)
        else {
            return Vec::new();
        };
        // No text in it, so in no language (as EquipRaceCategory, see `wearable_restrictions`.)
        let customize = icarus::CharaMakeCustomize::CharaMakeCustomizeSheet::read_from(
            &mut self.resource,
            language,
        )
        .or_else(|_| {
            icarus::CharaMakeCustomize::CharaMakeCustomizeSheet::read_from(
                &mut self.resource,
                physis::Language::None,
            )
        })
        .ok();
        let mut looks = Vec::new();
        for (_, row) in types.into_iter().flatten_subrows() {
            if row.Race <= 0 || row.Tribe <= 0 || !(0..=1).contains(&row.Gender) {
                continue;
            }
            let options = |byte: u32| -> Vec<u32> {
                row.CharaMakeStruct
                    .iter()
                    .find(|menu| menu.Customize == byte && menu.SubMenuNum > 0)
                    .map(|menu| {
                        menu.SubMenuParam
                            .iter()
                            .take(menu.SubMenuNum as usize)
                            .copied()
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let as_values = |params: Vec<u32>| -> Vec<u8> {
                if !params.is_empty() && params.iter().all(|value| (1..=255).contains(value)) {
                    params.iter().map(|value| *value as u8).collect()
                } else {
                    (1..=params.len().min(255) as u8).collect()
                }
            };
            let hairstyles = match &customize {
                Some(sheet) => options(CUSTOMIZE_HAIR)
                    .iter()
                    .filter_map(|id| sheet.row(*id))
                    .map(|hair| hair.FeatureID)
                    .filter(|feature| *feature != 0)
                    .collect(),
                None => Vec::new(),
            };
            looks.push(CreatorLook {
                race: row.Race as u8,
                tribe: row.Tribe as u8,
                gender: row.Gender as u8,
                faces: as_values(options(CUSTOMIZE_FACE)),
                hairstyles,
                race_features: as_values(options(CUSTOMIZE_RACE_FEATURE)),
            });
        }
        looks
    }
}

/// A random player look, of any race, clan and sex the character creator offers (`GameData::creator_looks`), with a
/// face, hairstyle and ears or tail from its lists, and random features and colours within the creator's smallest
/// ranges. Without the creator's data (or a list it lacks), the first six races and the choices every one of their
/// clans and sexes has (faces and hairstyles 1-4).
pub(crate) fn random_look(game_data: &mut GameData) -> CustomizeData {
    look_from(&game_data.creator_looks())
}

/// A random look from the creator's races, clans and sexes (`random_look`.)
fn look_from(creator: &[CreatorLook]) -> CustomizeData {
    let pick = |values: &[u8], fallback: std::ops::RangeInclusive<u8>| -> u8 {
        if values.is_empty() {
            fastrand::u8(fallback)
        } else {
            values[fastrand::usize(..values.len())]
        }
    };
    let (race, tribe, gender, face, hair, race_feature_type) = match creator
        .get(fastrand::usize(..creator.len().max(1)))
        .filter(|_| !creator.is_empty())
    {
        Some(look) => (
            Race::from_repr(look.race).unwrap_or_default(),
            Tribe::from_repr(look.tribe).unwrap_or_default(),
            Gender::from_repr(look.gender).unwrap_or_default(),
            pick(&look.faces, 1..=4),
            pick(&look.hairstyles, 1..=4),
            pick(&look.race_features, 1..=4),
        ),
        None => {
            let race = Race::from_repr(fastrand::u8(1..=6)).unwrap_or_default();
            (
                race,
                Tribe::from_repr(race as u8 * 2 - fastrand::u8(0..=1)).unwrap_or_default(),
                if fastrand::bool() {
                    Gender::Male
                } else {
                    Gender::Female
                },
                fastrand::u8(1..=4),
                fastrand::u8(1..=4),
                fastrand::u8(1..=4),
            )
        }
    };
    let eye_colour = fastrand::u8(0..=30);
    CustomizeData {
        race,
        gender,
        age: 1,
        height: fastrand::u8(0..=100),
        tribe,
        face,
        hair,
        enable_highlights: false,
        skin_tone: fastrand::u8(0..=20),
        right_eye_color: eye_colour,
        hair_tone: fastrand::u8(0..=40),
        highlights: 0,
        facial_features: 0,
        facial_feature_color: 0,
        eyebrows: fastrand::u8(0..=2),
        left_eye_color: eye_colour,
        eyes: fastrand::u8(0..=4),
        nose: fastrand::u8(0..=4),
        jaw: fastrand::u8(0..=3),
        mouth: fastrand::u8(0..=3),
        lips_tone_fur_pattern: fastrand::u8(0..=10),
        race_feature_size: fastrand::u8(0..=100),
        race_feature_type,
        bust: fastrand::u8(0..=100),
        face_paint: 0,
        face_paint_color: 0,
        ..Default::default()
    }
}

/// Whether a hat (its model, `e<model>`) has a model for this look's race and sex, where that matters: Viera and
/// Hrothgar, whose hats are their own models (`chara/equipment/e<model>/model/c<race code>e<model>_met.mdl`, the race
/// code 1501/1601 for Hrothgar men and women, 1701/1801 for Viera), and which can't wear the rest. Every other race
/// is shown some model of any hat (others' stand in), so for them it's always true.
/// `gear` ((EquipSlotCategory, item) as `GameData::best_gear` gives it) worn on an inventory, so the model helpers work
/// on it: a bot's (`spawn_bot`) and a world bot's (`world_bots`.)
pub(crate) fn wear_gear(game_data: &mut GameData, gear: &[(u8, u32)]) -> Inventory {
    let mut wearing = Inventory::default();
    let mut rings = 0;
    for (slot, item_id) in gear {
        let Some(info) = game_data.get_item_info(ItemInfoQuery::ById(*item_id)) else {
            continue;
        };
        let item = Item::new(&info, 1);
        let equipped = &mut wearing.equipped;
        match *slot {
            MAIN_HAND => equipped.main_hand = item,
            OFF_HAND => equipped.off_hand = item,
            3 => equipped.head = item,
            4 => equipped.body = item,
            5 => equipped.hands = item,
            7 => equipped.legs = item,
            8 => equipped.feet = item,
            9 => equipped.ears = item,
            10 => equipped.neck = item,
            11 => equipped.wrists = item,
            RING if rings == 0 => {
                equipped.right_ring = item;
                rings += 1;
            }
            RING => equipped.left_ring = item,
            _ => {}
        }
    }
    wearing
}

pub(crate) fn race_has_head_model(
    game_data: &mut GameData,
    look: &CustomizeData,
    model: u16,
) -> bool {
    let code = match (look.race, look.gender) {
        (Race::Hrothgar, Gender::Male) => 1501,
        (Race::Hrothgar, Gender::Female) => 1601,
        (Race::Viera, Gender::Male) => 1701,
        (Race::Viera, Gender::Female) => 1801,
        _ => return true,
    };
    let path = format!("chara/equipment/e{model:04}/model/c{code:04}e{model:04}_met.mdl");
    game_data.resource.exists(&path)
}

/// A made-up first and last name, from syllables (not from the game's text.)
pub(crate) fn random_name() -> String {
    const START: [&str; 16] = [
        "Ka", "Ri", "Sel", "Mo", "Thal", "Ae", "Bran", "Lu", "Vey", "Or", "Ny", "Dar", "Il", "Ce",
        "Fen", "Ja",
    ];
    const MIDDLE: [&str; 12] = [
        "ra", "len", "mi", "do", "va", "ri", "no", "the", "ka", "se", "lo", "",
    ];
    const END: [&str; 12] = [
        "n", "th", "ra", "s", "el", "a", "ix", "or", "e", "yn", "is", "ar",
    ];
    let word = |syllables: usize| {
        let mut word = START[fastrand::usize(..START.len())].to_string();
        for _ in 1..syllables {
            word.push_str(MIDDLE[fastrand::usize(..MIDDLE.len())]);
        }
        word.push_str(END[fastrand::usize(..END.len())]);
        word
    };
    // Retail's limits: each part 2-15 letters, the whole name at most 20 with the space.
    let mut name = format!(
        "{} {}",
        word(fastrand::usize(1..=2)),
        word(fastrand::usize(1..=3))
    );
    name.truncate(20);
    name.trim().to_string()
}

/// A player's stats for `classjob` of `tribe` at `level` wearing `items`, as `ZoneConnection::parameters_at` works
/// them out for players.
pub(super) fn bot_parameters(
    game_data: &mut GameData,
    classjob: u8,
    tribe: u8,
    level: u8,
    items: &[u32],
    weapon: Option<u32>,
) -> Option<BaseParameters> {
    let modifiers = game_data.get_class_job_modifiers(classjob as u32)?;
    let tribe_row = game_data.get_tribe(tribe)?;
    let param_grow = game_data.get_param_grow(level as u32)?;
    let primary_stat = game_data.get_job_primary_stat(classjob as u16).unwrap_or(1);
    // Gear above the level's sync (a later job's first weapon, `best_gear`) counts as synced to it.
    let sync = game_data.bot_item_level_cap(level);
    let weapon_id = weapon;
    let mut weapon = weapon.and_then(|id| game_data.get_item_info(ItemInfoQuery::ById(id)));
    if let (Some(weapon), Some(id)) = (weapon.as_mut(), weapon_id)
        && let Some((physical, magic)) = game_data.weapon_damage(id, false, sync)
    {
        weapon.physical_damage = weapon.physical_damage.min(physical as _);
        weapon.magic_damage = weapon.magic_damage.min(magic as _);
    }

    let mut parameters = BaseParameters::default();
    parameters.use_retail_formula(level as u16, &param_grow, weapon.as_ref());
    parameters.perform_calculations(primary_stat, &tribe_row, &param_grow, &modifiers);
    let stats: Vec<_> = items
        .iter()
        .filter_map(|id| game_data.equipped_item_stats(*id, true, sync, &[]))
        .collect();
    parameters.add_equipped_items(&stats);
    parameters.calculate_potencies(&param_grow, Some(&modifiers));
    if let Some(weapon) = &weapon {
        parameters.delay = weapon.delay_ms as u32;
    }
    Some(parameters)
}

/// Spawns a bot of the class called `class_name` next to the player `leader`, and has it join them. `usable` is every
/// action the server has a script for (its path.) Returns the bot's name and class abbreviation, or why it couldn't.
/// How a bot is shown to clients. The server treats it as the same owned battle NPC either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotLook {
    /// As another player: a SpawnPlayer like a Duty Finder member's on retail (`player_spawn`). The default, since
    /// 2026-10-23; untested in game.
    Player,
    /// As retail spawns a chocobo companion (sub-kind 3, owned, the name in the spawn's text and no BNpcName,
    /// character data flags 0x1, no display flags): its nameplate shows that name (Bob, in game, 2026-10-21).
    Chocobo,
    /// As retail's Trust members (sub-kind 9, display flags 0x40000): the nameplate shows only the level, as the
    /// client takes the name from a BNpcName (Bob, in game, 2026-10-21).
    PartyMember,
}

impl BotLook {
    pub fn from_word(word: &str) -> Option<Self> {
        match word.to_lowercase().as_str() {
            "player" => Some(Self::Player),
            "chocobo" => Some(Self::Chocobo),
            "partymember" => Some(Self::PartyMember),
            _ => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Chocobo => "chocobo",
            Self::PartyMember => "partymember",
        }
    }
}

/// How bots are shown when nothing says otherwise (`!spawn playernpc look <kind>` changes it until the server
/// restarts): 0 player, 1 chocobo, 2 party member.
static DEFAULT_LOOK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn default_look() -> BotLook {
    match DEFAULT_LOOK.load(std::sync::atomic::Ordering::Relaxed) {
        1 => BotLook::Chocobo,
        2 => BotLook::PartyMember,
        _ => BotLook::Player,
    }
}

pub fn set_default_look(look: BotLook) {
    let value = match look {
        BotLook::Player => 0,
        BotLook::Chocobo => 1,
        BotLook::PartyMember => 2,
    };
    DEFAULT_LOOK.store(value, std::sync::atomic::Ordering::Relaxed);
}

/// What a bot shown as a player carries in its SpawnPlayer: its made-up account and content ID (the party list's),
/// the leader's world, and the leader's content handler (a duty's, as retail's Duty Finder members have.) A world bot
/// (`world_bots`) also has an online status of its own (a party bot's is Party Member), a title and an idle pose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownAsPlayer {
    pub account_id: u64,
    pub content_id: u64,
    pub world_id: u16,
    pub handler_id: HandlerId,
    pub online_status: Option<OnlineStatus>,
    pub title_id: u16,
    pub pose: u8,
}

/// A bot's SpawnPlayer, from its NPC spawn as it is now, laid out as retail's Duty Finder members' were (Bob's
/// Chronofoil capture of five Sastasha runs, 2026-10-22: the other three members' SpawnPlayer, numbers only): object
/// kind Player, no owner (0xE0000000), battalion 0, ModelChara 0, no BNpcName or base, the duty's content handler,
/// display flags 0x40000 (with INVISIBLE, as they were spawned while the duty loaded; a bot is shown at once), and
/// their own online status (a bot's is Party Member.) Titles, voices and the two unknown bytes after the GM rank are
/// each player's own; a bot has none.
pub fn player_spawn(npc: &SpawnNpc, shown: &ShownAsPlayer) -> SpawnPlayer {
    let mut common = npc.common.clone();
    common.object_kind = ObjectKind::Player(PlayerSubKind::Player);
    common.owner_id = ObjectId::default();
    common.battalion = 0;
    common.model_chara = 0;
    common.base_id = 0;
    common.name_id = 0;
    common.layout_id = 0;
    common.handler_id = shown.handler_id;
    common.display_flags = DisplayFlag::UNK1 | (npc.common.display_flags & DisplayFlag::HIDE_HEAD);
    SpawnPlayer {
        account_id: shown.account_id,
        content_id: shown.content_id,
        current_world_id: shown.world_id,
        home_world_id: shown.world_id,
        online_status: shown.online_status.unwrap_or(OnlineStatus::PartyMember),
        title_id: shown.title_id,
        pose: shown.pose,
        common,
        ..Default::default()
    }
}

/// An actor ID in the range retail gives players (0x10000000-0x1FFFFFFF, as every player's in Bob's captures), free
/// in this instance, for a bot shown as a player.
fn player_like_actor_id(instance: &Instance) -> ObjectId {
    loop {
        let id = ObjectId(fastrand::u32(0x1000_0000..0x2000_0000));
        if instance.find_actor(id).is_none() {
            return id;
        }
    }
}

pub fn spawn_party_bot(
    data: &mut WorldServer,
    game_data: &mut GameData,
    usable: &HashMap<u32, String>,
    leader: ObjectId,
    class_name: &str,
) -> Result<String, String> {
    // `kind=player`, `kind=chocobo` or `kind=partymember` picks how this one is shown (see BotLook), otherwise the
    // default (`!spawn playernpc look <kind>`).
    let words: Vec<&str> = class_name.split_whitespace().collect();
    let mut look = default_look();
    for word in &words {
        if let Some(kind) = word.strip_prefix("kind=") {
            look = BotLook::from_word(kind).ok_or_else(|| {
                format!("No bot look \"{kind}\": player, chocobo or partymember.")
            })?;
        }
    }
    let class_name = words
        .iter()
        .filter(|word| !word.starts_with("kind="))
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    let class_name = class_name.as_str();
    let classjob = game_data
        .find_combat_classjob(class_name)
        .ok_or_else(|| format!("No combat class or job is called \"{class_name}\"."))?;
    // It follows you at once, and joins your party list when you invite it.
    spawn_bot(
        data, game_data, usable, leader, classjob, BOT_LEVEL, look, false, None,
    )
    .map(|(_, name)| name)
}

/// Spawns a bot of `classjob` at `level` next to the player `leader`, and has it join them. Returns its actor ID and
/// its name and class abbreviation.
fn spawn_bot(
    data: &mut WorldServer,
    game_data: &mut GameData,
    usable: &HashMap<u32, String>,
    leader: ObjectId,
    classjob: u8,
    level: u8,
    shown_look: BotLook,
    in_party: bool,
    identity: Option<&bot_friends::SavedBot>,
) -> Result<(ObjectId, String), String> {
    // Shown as a player, it's an owned chocobo-kind NPC to the server, as the chocobo look is.
    let as_chocobo = shown_look != BotLook::PartyMember;
    let (role_column, parent, primary_stat) = game_data
        .classjob_role(classjob)
        .ok_or_else(|| format!("No ClassJob row {classjob}."))?;

    // A kept friend comes back as it was (`bot_friends`); a new one is made up. Chosen first: what it can wear depends
    // on its race and sex.
    let saved_look = identity.and_then(|saved| look_from_hex(&saved.look));
    let look = match saved_look.clone() {
        Some(look) => look,
        None => random_look(game_data),
    };
    let wearable = game_data.wearable_restrictions(look.race, look.gender);

    // Gear, worn on an inventory so the model helpers work on it.
    let gear = game_data.best_gear(classjob, level, &wearable);
    let mut wearing = wear_gear(game_data, &gear);
    let item_ids: Vec<u32> = gear.iter().map(|(_, id)| *id).collect();
    let weapon = gear
        .iter()
        .find(|(slot, _)| *slot == MAIN_HAND)
        .map(|(_, id)| *id);
    // As retail counts it (`EquippedStorage::calculate_item_level`): a one-handed weapon without a shield counts once
    // (Bob's Chronofoil captures: a Gladiator's 5 with nine pieces on, where counting it twice gave 6.)
    let item_level = wearing.equipped.calculate_item_level(game_data);

    let name = identity
        .map(|saved| saved.name.clone())
        .unwrap_or_else(random_name);
    // Its own look: one of the server's glamours for its sex and class, over its gear (`glamour.rs`; none without the
    // list); a kept friend's own again, if the list still has it.
    let glamours = glamour::glamours(game_data);
    let kept_glamour = identity
        .and_then(|saved| saved.glamour.as_ref())
        .and_then(|wanted| glamours.iter().find(|glamour| &glamour.name == wanted));
    let chosen = match identity {
        Some(_) => kept_glamour,
        None => glamour::pick(&glamours, look.gender, classjob, parent),
    };
    let worn_glamour = chosen.map(|glamour| {
        wear_glamour(game_data, &mut wearing, glamour, &wearable);
        glamour.name.clone()
    });
    let parameters = bot_parameters(
        game_data,
        classjob,
        look.tribe as u8,
        level,
        &item_ids,
        weapon,
    )
    .ok_or("Couldn't work out the bot's stats.")?;

    let actions = game_data.class_actions(classjob, parent, level, usable);
    // What its rotation script reaches through them (a Dancer's steps): only for a job with a script, which picks
    // them by name; the heuristic rotation goes by `actions` alone.
    let followups = if crate::server::bot_rotation::has(classjob) {
        game_data.class_followups(classjob, parent, level, usable)
    } else {
        Vec::new()
    };
    let rotation = build_rotation(&actions);
    let role = BotRole::from_classjob_role(role_column);
    let heal = if role == BotRole::Healer {
        heal_action(&actions)
    } else {
        None
    };
    let raise = if role == BotRole::Healer {
        raise_action(&actions)
    } else {
        None
    };
    let area_heal = if role == BotRole::Healer {
        area_heal_action(&actions)
    } else {
        None
    };
    let (aoe_action, pull_action) = if role == BotRole::Tank {
        (tank_aoe_action(&actions), tank_pull_action(&actions))
    } else {
        (None, None)
    };
    let ranged = matches!(role_column, ROLE_RANGED | ROLE_HEALER);
    let autoattack = match role_column {
        ROLE_TANK | ROLE_MELEE => AUTO_ATTACK_MELEE,
        ROLE_RANGED if primary_stat == PRIMARY_DEXTERITY => AUTO_ATTACK_RANGED,
        _ => 0,
    };
    let attack_range = if ranged { RANGED_RANGE } else { MELEE_RANGE };

    let instance = data
        .find_actor_instance_mut(leader)
        .ok_or("You aren't in a zone.")?;
    let leader_actor = instance.find_actor(leader).ok_or("You aren't in a zone.")?;
    let mut position = leader_actor.position();
    let rotation_facing = leader_actor.rotation();
    // A little to one side of you, a different spot for each bot.
    let angle =
        rotation_facing + std::f32::consts::PI + (instance.party_bots.len() as f32 - 1.5) * 0.6;
    position.0.x += FOLLOW_DISTANCE * angle.sin();
    position.0.z += FOLLOW_DISTANCE * angle.cos();
    position.0 = brink::on_the_floor(instance.brink.as_ref(), position.0);

    let hp = parameters.hp.max(1);
    // Viera and Hrothgar can't show every hat: one with no model for theirs is hidden, as a player would with the
    // headgear button, rather than shown as a stand-in (Bob's 2026-10-23 bundle: a Viera's glamour hat.)
    let head_model = wearing.legacy_model_ids(game_data)[0].id;
    let hide_head = head_model != 0 && !race_has_head_model(game_data, &look, head_model);
    let shown_flags = if hide_head {
        DisplayFlag::HIDE_HEAD
    } else {
        DisplayFlag::empty()
    };
    let spawn = SpawnNpc {
        common: CommonSpawn {
            main_weapon_model: wearing.get_main_weapon_id(game_data),
            sec_weapon_model: wearing.get_sub_weapon_id(game_data),
            models: wearing.legacy_model_ids(game_data),
            second_model_stain_ids: wearing.second_model_stain_ids(),
            max_health_points: hp,
            health_points: hp,
            max_resource_points: 10000,
            resource_points: 10000,
            // As retail spawns its party-member NPCs (Trust, Bob's Chronofoil captures in 822 and 884: 6 of them):
            // owned by the player, display flags 0x40000. Without them the bots had no nameplate (2026-10-21 bundle.)
            object_kind: ObjectKind::BattleNpc(if as_chocobo {
                BattleNpcSubKind::Chocobo
            } else {
                BattleNpcSubKind::NpcPartyMember
            }),
            owner_id: leader,
            display_flags: shown_flags
                | if as_chocobo {
                    DisplayFlag::empty()
                } else {
                    DisplayFlag::UNK1
                },
            battalion: 0,
            model_chara: 0,
            level,
            classjob_id: classjob,
            position: Position(position.0),
            rotation: rotation_facing,
            name: name.clone(),
            look,
            target_id: ObjectTypeId::default(),
            ..Default::default()
        },
        // Retail's chocobo companions have 0x1 here (its Trust members 0x2, which Kawari reads as hostile.)
        character_data_flags: if as_chocobo {
            CharacterDataFlag::from_bits_retain(0x1)
        } else {
            CharacterDataFlag::empty()
        },
        ..Default::default()
    };

    let order = instance
        .party_bots
        .values()
        .filter(|bot| bot.leader == leader)
        .map(|bot| bot.order + 1)
        .max()
        .unwrap_or(0);
    let actor_id = if shown_look == BotLook::Player {
        player_like_actor_id(instance)
    } else {
        Instance::generate_actor_id()
    };
    let content_id = identity
        .map(|saved| saved.content_id)
        .unwrap_or(BOT_ID_BASE | actor_id.0 as u64);
    // Shown as a player: the party list's made-up IDs (so the list's entry and the character are one), the leader's
    // world and content handler.
    let shown = match (shown_look, instance.find_actor(leader)) {
        (BotLook::Player, Some(NetworkedActor::Player { spawn, .. })) => Some(ShownAsPlayer {
            account_id: content_id,
            content_id,
            world_id: spawn.home_world_id,
            handler_id: spawn.common.handler_id,
            online_status: None,
            title_id: 0,
            pose: 0,
        }),
        _ => None,
    };
    let config = get_config();
    instance.insert_npc(actor_id, spawn, &config, game_data);
    if let Some(NetworkedActor::Npc {
        timeline,
        parameters: npc_parameters,
        state,
        shown_as_player,
        ..
    }) = instance.find_actor_mut(actor_id)
    {
        timeline.autoattack_action_id = autoattack;
        timeline.attack_range = FOLLOW_DISTANCE;
        timeline.hitbox_radius = 0.5;
        timeline.rotation = Some(rotation);
        *npc_parameters = parameters;
        *state = NpcState::Follow;
        *shown_as_player = shown;
    }
    // A new bot (its actor ID may have been another's) starts its rotation afresh.
    crate::server::bot_rotation::forget(actor_id.0);
    instance.party_bots.insert(
        actor_id,
        PartyBot {
            leader,
            gauge: Default::default(),
            known: actions
                .iter()
                .chain(followups.iter())
                .map(|action| KnownAction {
                    id: action.id,
                    gcd: action.gcd,
                    recast: action.recast,
                    hostile: action.hostile,
                    mp_cost: action.mp_cost,
                    range: weapon_range(action.range, autoattack == AUTO_ATTACK_RANGED),
                })
                .collect(),
            role,
            attack_range,
            heal_action: heal,
            heal_below: HEAL_BELOW_PERCENT,
            next_heal: Instant::now(),
            area_heals: area_heal.map(lasting_list).unwrap_or(&[]),
            next_area_heal: 0,
            aoe_action,
            pull_action,
            next_special: Instant::now(),
            answers: HashMap::new(),
            pulled: HashSet::new(),
            order,
            walking_itself: true,
            path: Default::default(),
            reaimed: Instant::now(),
            walled_since: None,
            far_since: None,
            in_party,
            equipped: wearing.equipped,
            item_level,
            content_id,
            glamour_name: worn_glamour.clone(),
            dead_since: None,
            revive_seen: None,
            raise_action: raise,
            raising: None,
            party_npc: None,
            dodge: None,
            braced_for: None,
            brace_ready: HashMap::new(),
            look_kind: shown_look,
            duty_filled: false,
            boss_spot: None,
            diamond: None,
        },
    );

    let abbreviation = game_data
        .classjob_sheet
        .row(classjob as u32)
        .map(|row| row.Abbreviation.to_string())
        .unwrap_or_default();
    tracing::info!(
        "Party bot {name} ({abbreviation}, level {level}, {hp} HP) joined {leader} as {actor_id} (shown as {}): gear {item_ids:?}, glamour {worn_glamour:?}, rotation {:?}, heal {heal:?}, area heal {area_heal:?}",
        shown_look.word(),
        actions.iter().map(|a| a.id).collect::<Vec<_>>()
    );
    Ok((actor_id, format!("{name} ({abbreviation})")))
}

/// The classes and jobs Duty Finder bots are picked from: the base classes (Gladiator, Pugilist, Marauder, Lancer,
/// Archer, Conjurer, Thaumaturge, Arcanist, Rogue: their jobs from 30, `job_at`) and the jobs without one (Machinist,
/// Dark Knight, Astrologian, Samurai, Red Mage, Gunbreaker, Dancer, Reaper, Sage, Viper, Pictomancer), all with action
/// and rotation scripts, 1-100 (since 2026-11-10). Retail's Duty Finder had those jobs synced down to every level band
/// in Bob's Chronofoil captures (Dark Knights, Gunbreakers, Dancers, Samurai and Vipers at 10-19.) Each one's role is
/// read from the ClassJob sheet.
const DUTY_BOT_CLASSES: [u8; 20] = [
    1, 2, 3, 4, 5, 6, 7, 26, 29, 31, 32, 33, 34, 35, 37, 38, 39, 40, 41, 42,
];

/// The job a Duty Finder bot of `classjob` plays at `level`: from 30 the base class's job (Gladiator a Paladin, Pugilist
/// a Monk, Marauder a Warrior, Lancer a Dragoon, Archer a Bard, Conjurer a White Mage, Thaumaturge a Black Mage, Arcanist
/// a Summoner, Rogue a Ninja), as retail's Duty Finder players were at 30 and over in Bob's Chronofoil captures (every
/// one of them a job: Paladins, Warriors, Dragoons, Ninjas, Bards, White Mages, Scholars, Black Mages, Summoners...).
/// A healer bot from 30 is a White Mage or, half the time, a Scholar.
fn job_at(classjob: u8, level: u8) -> u8 {
    if level < 30 {
        return classjob;
    }
    match classjob {
        1 => 19,
        2 => 20,
        3 => 21,
        4 => 22,
        5 => 23,
        6 if fastrand::bool() => 28,
        6 => 24,
        7 => 25,
        26 => 27,
        29 => 30,
        other => other,
    }
}

/// The classes of the bots that fill a party of `roles` for a player on `player_classjob`: a role the player plays is
/// theirs, the rest are bots, each of a random class of that role. A DPS player takes a melee or ranged place, their
/// own kind first.
pub fn duty_bot_classes(
    game_data: &mut GameData,
    roles: PartyRoles,
    player_classjob: u8,
    already: &[u8],
) -> Vec<u8> {
    let player_role = game_data
        .classjob_role(player_classjob)
        .map(|(role, _, _)| role)
        .unwrap_or_default();
    let mut left = roles_left(roles, player_role);
    // Roles party NPCs already play (Duty Support members, `party_npc.rs`.)
    for role in already {
        let place = match *role {
            ROLE_TANK => 0,
            ROLE_HEALER => 1,
            ROLE_MELEE if left[2] > 0 => 2,
            ROLE_RANGED if left[3] > 0 => 3,
            _ if left[2] > 0 => 2,
            _ => 3,
        };
        left[place] = left[place].saturating_sub(1);
    }
    let [tanks, healers, melee, ranged] = left;

    let mut by_role: HashMap<u8, Vec<u8>> = HashMap::new();
    for classjob in DUTY_BOT_CLASSES {
        if let Some((role, _, _)) = game_data.classjob_role(classjob) {
            by_role.entry(role).or_default().push(classjob);
        }
    }
    let mut classes = Vec::new();
    for (role, count) in [
        (ROLE_TANK, tanks),
        (ROLE_HEALER, healers),
        (ROLE_MELEE, melee),
        (ROLE_RANGED, ranged),
    ] {
        for _ in 0..count {
            if let Some(choices) = by_role.get(&role)
                && let Some(classjob) = fastrand::choice(choices)
            {
                classes.push(*classjob);
            }
        }
    }
    // The party is never bigger than the duty allows (the player and any party NPCs count too.)
    classes.truncate(roles.members.saturating_sub(1 + already.len() as u8) as usize);
    classes
}

/// How many tanks, healers, melee and ranged DPS a party of `roles` still needs once a player whose ClassJob Role is
/// `player_role` has joined it.
fn roles_left(roles: PartyRoles, player_role: u8) -> [u8; 4] {
    let (mut tanks, mut healers, mut melee, mut ranged) =
        (roles.tanks, roles.healers, roles.melee, roles.ranged);
    match player_role {
        ROLE_TANK => tanks = tanks.saturating_sub(1),
        ROLE_HEALER => healers = healers.saturating_sub(1),
        ROLE_MELEE if melee > 0 => melee -= 1,
        ROLE_RANGED if ranged > 0 => ranged -= 1,
        _ if melee > 0 => melee -= 1,
        _ => ranged = ranged.saturating_sub(1),
    }
    [tanks, healers, melee, ranged]
}

/// Fills the party of a player who came into the duty `content_finder_condition` through the Duty Finder alone: bots
/// for the roles they don't play (nor party NPCs, `already`: their ClassJob Roles), level synced to the duty
/// (ClassJobLevelSync). Unsynced duties get none. Returns the bots' actor IDs.
pub fn fill_duty_party(
    data: &mut WorldServer,
    game_data: &mut GameData,
    usable: &HashMap<u32, String>,
    leader: ObjectId,
    content_finder_condition: u16,
    already: &[u8],
) -> Vec<ObjectId> {
    let Some(level) = game_data.find_content_synced_level(content_finder_condition) else {
        return Vec::new();
    };
    let Some(roles) = game_data.content_party_roles(content_finder_condition) else {
        return Vec::new();
    };
    let Some(player_classjob) = data
        .find_actor_instance(leader)
        .and_then(|instance| instance.find_actor(leader))
        .map(|actor| actor.get_common_spawn().classjob_id)
    else {
        return Vec::new();
    };

    let mut bots = Vec::new();
    for classjob in duty_bot_classes(game_data, roles, player_classjob, already) {
        let classjob = job_at(classjob, level);
        match spawn_bot(
            data,
            game_data,
            usable,
            leader,
            classjob,
            level,
            default_look(),
            true,
            None,
        ) {
            Ok((actor_id, name)) => {
                tracing::info!(
                    "Duty Finder: {name} fills a place in {leader}'s party (level {level})"
                );
                if let Some(bot) = data
                    .find_actor_instance_mut(leader)
                    .and_then(|instance| instance.party_bots.get_mut(&actor_id))
                {
                    bot.duty_filled = true;
                }
                bots.push(actor_id);
            }
            Err(error) => {
                tracing::warn!("Duty Finder: couldn't add a bot of class {classjob}: {error}")
            }
        }
    }
    bots
}

/// A bot of a player's party going with them to another zone: what it takes to spawn the same bot there (its name,
/// class, look and glamour, as a kept friend is called again) and how it's shown.
#[derive(Debug, Clone)]
pub struct TravellingBot {
    pub saved: bot_friends::SavedBot,
    pub look_kind: BotLook,
}

/// The player `leader` is leaving their instance: the bots of their party (`in_party`) go with them, as a party does
/// on retail, and are spawned beside them where they arrive (`arrive`). The Duty Finder's own bots (`duty_filled`), a
/// Duty Support member (a party NPC, the duty's) and bots following outside the party stay behind and go with the
/// instance. Returns the bots packed; `pack_for_travel` is called as the player leaves (`remove_actor_from_instance`),
/// so every way out of a zone takes them along.
pub fn pack_for_travel(
    data: &mut WorldServer,
    network: &mut NetworkState,
    leader: ObjectId,
) -> usize {
    let Some(instance) = data.find_actor_instance_mut(leader) else {
        return 0;
    };
    let mut ids: Vec<(usize, ObjectId)> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| {
            bot.leader == leader && bot.in_party && !bot.duty_filled && bot.party_npc.is_none()
        })
        .map(|(id, bot)| (bot.order, *id))
        .collect();
    ids.sort_by_key(|(order, _)| *order);
    let mut packed = Vec::new();
    for (_, id) in ids {
        let (Some(bot), Some(actor)) = (instance.party_bots.get(&id), instance.find_actor(id))
        else {
            continue;
        };
        let common = actor.get_common_spawn();
        packed.push(TravellingBot {
            saved: bot_friends::SavedBot {
                content_id: bot.content_id,
                name: common.name.clone(),
                classjob: common.classjob_id,
                look: look_to_hex(&common.look),
                glamour: bot.glamour_name.clone(),
                added: 0,
            },
            look_kind: bot.look_kind,
        });
        instance.party_bots.remove(&id);
        network.remove_actor(instance, id);
    }
    let count = packed.len();
    if count > 0 {
        tracing::info!("{leader}'s party goes with them: {count} bots");
        data.travelling_bots
            .entry(leader)
            .or_default()
            .extend(packed);
    }
    count
}

/// The player `leader` has loaded into their new instance: the bots of their party that came with them
/// (`pack_for_travel`) are spawned beside them, in the party, at the instance's synced level (a level-synced duty's)
/// or `BOT_LEVEL`. In a duty, no more than its party has room for (`room`, besides the player): the rest wait and come
/// along again when the player next changes zone. Returns the ClassJob Roles of those spawned.
pub fn arrive(
    data: &mut WorldServer,
    game_data: &mut GameData,
    usable: &HashMap<u32, String>,
    leader: ObjectId,
    room: Option<usize>,
) -> Vec<u8> {
    let Some(mut waiting) = data.travelling_bots.remove(&leader) else {
        return Vec::new();
    };
    let Some(instance) = data.find_actor_instance(leader) else {
        data.travelling_bots.insert(leader, waiting);
        return Vec::new();
    };
    let level = instance.synced_level.unwrap_or(BOT_LEVEL);
    let coming = room.unwrap_or(waiting.len()).min(waiting.len());
    let later = waiting.split_off(coming);
    let mut roles = Vec::new();
    for bot in waiting {
        match spawn_bot(
            data,
            game_data,
            usable,
            leader,
            bot.saved.classjob,
            level,
            bot.look_kind,
            true,
            Some(&bot.saved),
        ) {
            Ok((_, name)) => {
                tracing::info!("{name} came with {leader} (level {level})");
                if let Some((role, _, _)) = game_data.classjob_role(bot.saved.classjob) {
                    roles.push(role);
                }
            }
            Err(error) => tracing::warn!("{} couldn't come along: {error}", bot.saved.name),
        }
    }
    if !later.is_empty() {
        tracing::info!(
            "{} of {leader}'s bots wait outside (no room in the party here)",
            later.len()
        );
        data.travelling_bots.insert(leader, later);
    }
    roles
}

/// The party list for a player and the bots that joined them, as retail lists a Duty Finder party (Bob's Chronofoil
/// capture of five Sastasha runs, 2026-10-22): each member with their actor ID, class, level, HP and MP, the zone,
/// `sync_positions` 1, no entity or parent ID. The player comes first and leads. The bots' account and content IDs
/// are made up from their actor IDs (no one else has them.) None when the player has no bots in their party
/// (`in_party`).
pub fn party_list(instance: &Instance, leader: ObjectId) -> Option<Vec<PartyMemberEntry>> {
    let Some(NetworkedActor::Player { spawn: player, .. }) = instance.find_actor(leader) else {
        return None;
    };
    let mut bots: Vec<(&ObjectId, &PartyBot)> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.leader == leader && bot.in_party)
        .collect();
    if bots.is_empty() {
        return None;
    }
    bots.sort_by_key(|(_, bot)| bot.order);

    let entry = |common: &CommonSpawn, actor_id: ObjectId, account_id: u64, content_id: u64| {
        PartyMemberEntry {
            name: common.name.clone(),
            account_id,
            content_id,
            actor_id,
            health_points: common.health_points,
            max_health_points: common.max_health_points,
            resource_points: common.resource_points,
            max_resource_points: common.max_resource_points,
            home_world_id: player.home_world_id,
            current_zone_id: instance.zone.id,
            sync_positions: 1,
            classjob_id: common.classjob_id,
            unk2: 1,
            classjob_level: common.level,
            ..Default::default()
        }
    };
    let mut list = vec![entry(
        &player.common,
        leader,
        player.account_id,
        player.content_id,
    )];
    for (actor_id, bot) in bots {
        if let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor(*actor_id) {
            list.push(entry(
                &spawn.common,
                *actor_id,
                bot.content_id,
                bot.content_id,
            ));
        }
    }
    list.truncate(PartyMemberEntry::NUM_ENTRIES);
    Some(list)
}

/// Bots' made-up account and content IDs: their actor ID with this on top.
const BOT_ID_BASE: u64 = 0x00B0_0000_0000_0000;

/// A bot's made-up account and content ID (the party list's, and its SpawnPlayer's.)
pub fn bot_content_id(instance: &Instance, actor_id: ObjectId) -> u64 {
    instance
        .party_bots
        .get(&actor_id)
        .map(|bot| bot.content_id)
        .unwrap_or(BOT_ID_BASE | actor_id.0 as u64)
}

/// A look saved as hex (`bot_friends::SavedBot::look`) read back.
fn look_from_hex(text: &str) -> Option<CustomizeData> {
    use binrw::BinRead;
    let bytes: Vec<u8> = (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok())
        .collect::<Option<_>>()?;
    CustomizeData::read_le(&mut std::io::Cursor::new(bytes)).ok()
}

/// A look as hex, to save.
pub(crate) fn look_to_hex(look: &CustomizeData) -> String {
    le_bytes(look)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The bot of `leader`'s with this made-up content ID, or (content ID 0, as the client's party invite from a
/// character's menu sends) this name.
/// A bot's answer to a friend request: accepted at once (InviteCharacterResult, then its acceptance.)
fn befriended(network: &mut NetworkState, leader: ObjectId, content_id: u64, name: &str) {
    network.send_to_by_actor_id(
        leader,
        FromServer::InviteCharacterResult(content_id, 0, InviteType::FriendList, name.to_string()),
        DestinationNetwork::ZoneClients,
    );
    network.send_to_by_actor_id(
        leader,
        FromServer::BotInviteAccepted(
            content_id,
            content_id,
            name.to_string(),
            InviteType::PendingFriendList,
        ),
        DestinationNetwork::ZoneClients,
    );
}

fn find_bot_by(
    instance: &Instance,
    leader: ObjectId,
    content_id: u64,
    name: &str,
) -> Option<ObjectId> {
    instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.leader == leader)
        .find(|(id, bot)| {
            if content_id != 0 {
                bot.content_id == content_id
            } else {
                !name.is_empty()
                    && instance
                        .find_actor(**id)
                        .is_some_and(|actor| actor.get_common_spawn().name == name)
            }
        })
        .map(|(id, _)| *id)
}

/// `leader` doing `what` to `bot`, as a party update names them: the leader executes, the bot is the target.
fn bot_targets(instance: &Instance, leader: ObjectId, bot: ObjectId) -> PartyUpdateTargets {
    let (execute_account_id, execute_content_id, execute_name) = match instance.find_actor(leader) {
        Some(NetworkedActor::Player { spawn, .. }) => (
            spawn.account_id,
            spawn.content_id,
            spawn.common.name.clone(),
        ),
        _ => (0, 0, String::new()),
    };
    let target_name = instance
        .find_actor(bot)
        .map(|actor| actor.get_common_spawn().name.clone())
        .unwrap_or_default();
    PartyUpdateTargets {
        execute_account_id,
        execute_content_id,
        execute_name,
        target_account_id: bot_content_id(instance, bot),
        target_content_id: bot_content_id(instance, bot),
        target_name,
    }
}

/// A party has at most eight.
const PARTY_SIZE: usize = 8;

/// What a bot says back to a tell: `help`, `dismiss`, `leave` and anything else. These are Kawari's own words.
const TELL_HELP: &str =
    "Tell me: \"dismiss\" (I go), \"leave\" (I leave the party and keep following), \"help\".";

/// A player's party actions that concern bots (`ToServer::BotPartyAction`), tells to bots (`ToServer::BotTell`),
/// and Examine (`ToServer::ExamineCharacter`).
///
/// * **Invite to Party** on one of your bots (`!spawn playernpc`'s follow you, but aren't in your party until then):
///   it accepts at once, as a player would: the invite's result, the invite accepted, then the party list with it and
///   a PartyUpdate JoinParty naming it. Not while you're in a party of players (the server keeps those; bots aren't
///   in them), nor past eight. On a bot kept as a friend (`bot_friends`) that isn't with you, from the friend list:
///   it appears beside you (the same name, class, look and glamour, at the duty's synced level in a duty) and joins.
/// * **Kick** a bot: it leaves the party and goes (dismissed); the list without it, and MemberKicked naming it.
/// * **Leave Party** or **Disband Party**: every bot in it goes, and the list empties (DisbandingParty).
/// * **Promote** a bot to leader: refused (a bot can't lead); before, this panicked the server, as these went to
///   the party code with `party_id` 0.
/// * **Add to Friend List** on a bot: it's kept (`bot_friends`), and accepts at once.
/// * **A tell** to a bot: `dismiss`, `leave` or `help`; it answers by tell.
pub fn handle_bot_party_messages(
    data: Arc<Mutex<WorldServer>>,
    network: Arc<Mutex<NetworkState>>,
    game_data: Arc<Mutex<GameData>>,
    lua: Arc<Mutex<KawariLua>>,
    msg: &ToServer,
) -> bool {
    match msg {
        ToServer::BotPartyAction(leader, action) => {
            let leader = *leader;
            let mut data = data.lock();
            let mut network = network.lock();
            let in_players_party = network
                .parties
                .values()
                .any(|party| party.members.iter().any(|m| m.actor_id == leader));
            // A world bot the menu named (one of the crowd shown as players: `world_bots.rs`), as a friend would be
            // kept.
            let world_bot = match action {
                BotPartyAction::Invite { content_id, name }
                | BotPartyAction::Befriend { content_id, name } => {
                    let instance = data.find_actor_instance(leader);
                    let territory = instance.map(|instance| instance.zone.id);
                    world_bots::as_friend(&data.world_bots, territory, *content_id, name).map(
                        |(index, saved)| {
                            // Shown in the inviter's own zone: it's the one that joins, where it stands.
                            let here = data.world_bots.bots[index].actor.filter(|actor| {
                                instance.is_some_and(|instance| instance.world_bots.contains(actor))
                            });
                            (index, saved, here)
                        },
                    )
                }
                _ => None,
            };
            let Some(instance) = data.find_actor_instance_mut(leader) else {
                return true;
            };
            let leader_content_id = match instance.find_actor(leader) {
                Some(NetworkedActor::Player { spawn, .. }) => spawn.content_id,
                _ => 0,
            };
            match action {
                BotPartyAction::Invite { content_id, name } => {
                    let members = instance
                        .party_bots
                        .values()
                        .filter(|other| other.leader == leader && other.in_party)
                        .count();
                    let full = members + 1 >= PARTY_SIZE;
                    let here = find_bot_by(instance, leader, *content_id, name);
                    // Not here: a bot kept as a friend is called (from the friend list.)
                    let saved = match here {
                        Some(_) => None,
                        None => bot_friends::find(leader_content_id, *content_id, name)
                            .or(world_bot.as_ref().map(|(_, saved, _)| saved.clone())),
                    };
                    if here.is_none() && saved.is_none() {
                        tracing::info!(
                            "{leader} invited {content_id:#x} ({name}): not a character or one of their bots"
                        );
                        return true;
                    }
                    let already_in = here
                        .and_then(|bot| instance.party_bots.get(&bot))
                        .is_some_and(|bot| bot.in_party);
                    let refused = in_players_party || full || already_in;
                    let reply_id = here
                        .map(|bot| bot_content_id(instance, bot))
                        .or(saved.as_ref().map(|saved| saved.content_id))
                        .unwrap_or(*content_id);
                    network.send_to_by_actor_id(
                        leader,
                        FromServer::InviteCharacterResult(
                            reply_id,
                            if refused {
                                LogMessageType::PlayerAlreadyInAnotherParty as u16
                            } else {
                                0
                            },
                            InviteType::Party,
                            name.clone(),
                        ),
                        DestinationNetwork::ZoneClients,
                    );
                    if refused {
                        tracing::info!(
                            "{leader} invited their bot {name}: refused (in a party of players: {in_players_party}, {members} bots in it, already in: {already_in})"
                        );
                        return true;
                    }
                    let bot = match (here, saved) {
                        (Some(bot), _) => {
                            if let Some(party_bot) = instance.party_bots.get_mut(&bot) {
                                party_bot.in_party = true;
                            }
                            bot
                        }
                        (None, Some(saved)) => {
                            // Called from the friend list: it appears beside the player, in the party.
                            let content = instance.content_finder_condition_id;
                            let usable: HashMap<u32, String> = {
                                let lua = lua.lock();
                                let state = lua.0.app_data_ref::<KawariLuaState>().unwrap();
                                state.action_scripts.clone()
                            };
                            let mut game_data = game_data.lock();
                            let level = if content != 0 {
                                game_data
                                    .find_content_synced_level(content)
                                    .unwrap_or(BOT_LEVEL)
                            } else {
                                BOT_LEVEL
                            };
                            match spawn_bot(
                                &mut data,
                                &mut game_data,
                                &usable,
                                leader,
                                saved.classjob,
                                level,
                                default_look(),
                                true,
                                Some(&saved),
                            ) {
                                Ok((bot, _)) => {
                                    let now = std::time::Instant::now();
                                    match world_bot {
                                        // One of the crowd here: it's the one that joins, where it stood (its actor
                                        // gives way to the party bot, at its spot and facing.)
                                        Some((index, _, Some(actor))) => {
                                            if let Some(instance) =
                                                data.find_actor_instance_mut(leader)
                                            {
                                                let at = instance.find_actor(actor).map(|actor| {
                                                    (actor.position(), actor.rotation())
                                                });
                                                if let (
                                                    Some((position, rotation)),
                                                    Some(NetworkedActor::Npc { spawn, .. }),
                                                ) = (at, instance.find_actor_mut(bot))
                                                {
                                                    spawn.common.position = position;
                                                    spawn.common.rotation = rotation;
                                                }
                                                instance.world_bots.remove(&actor);
                                                network.remove_actor(instance, actor);
                                            }
                                            world_bots::leaves_for_party(
                                                &mut data.world_bots,
                                                index,
                                                now,
                                            );
                                        }
                                        // Elsewhere (a friend called from the list): it Teleports off there.
                                        Some((index, _, None)) => world_bots::joins_party(
                                            &mut data.world_bots,
                                            index,
                                            now,
                                        ),
                                        None => {}
                                    }
                                    bot
                                }
                                Err(error) => {
                                    tracing::warn!("Couldn't call {}: {error}", saved.name);
                                    return true;
                                }
                            }
                        }
                        (None, None) => return true,
                    };
                    let Some(instance) = data.find_actor_instance_mut(leader) else {
                        return true;
                    };
                    network.send_to_by_actor_id(
                        leader,
                        FromServer::BotInviteAccepted(
                            reply_id,
                            reply_id,
                            name.clone(),
                            InviteType::Party,
                        ),
                        DestinationNetwork::ZoneClients,
                    );
                    let targets = bot_targets(instance, leader, bot);
                    network.send_to_by_actor_id(
                        leader,
                        FromServer::BotPartyUpdate(
                            party_list(instance, leader),
                            PartyUpdateStatus::JoinParty,
                            targets,
                        ),
                        DestinationNetwork::ZoneClients,
                    );
                    tracing::info!("{leader}'s bot {name} joined their party");
                }
                BotPartyAction::Kick { content_id, name } => {
                    let Some(bot) = find_bot_by(instance, leader, *content_id, "")
                        .or_else(|| find_bot_by(instance, leader, 0, name))
                    else {
                        tracing::info!(
                            "{leader} kicked {content_id:#x} ({name}): none of their bots"
                        );
                        return true;
                    };
                    let targets = bot_targets(instance, leader, bot);
                    instance.party_bots.remove(&bot);
                    network.remove_actor(instance, bot);
                    network.send_to_by_actor_id(
                        leader,
                        FromServer::BotPartyUpdate(
                            party_list(instance, leader),
                            PartyUpdateStatus::MemberKicked,
                            targets,
                        ),
                        DestinationNetwork::ZoneClients,
                    );
                    tracing::info!("{leader} kicked their bot {name}");
                }
                BotPartyAction::Promote { content_id } => {
                    tracing::info!(
                        "{leader} tried to make {content_id:#x} leader: a bot can't lead"
                    );
                }
                BotPartyAction::Leave => {
                    let bots: Vec<ObjectId> = instance
                        .party_bots
                        .iter()
                        .filter(|(_, bot)| bot.leader == leader && bot.in_party)
                        .map(|(id, _)| *id)
                        .collect();
                    if bots.is_empty() {
                        return true;
                    }
                    for bot in &bots {
                        instance.party_bots.remove(bot);
                        network.remove_actor(instance, *bot);
                    }
                    network.send_to_by_actor_id(
                        leader,
                        FromServer::BotParty(None),
                        DestinationNetwork::ZoneClients,
                    );
                }
                BotPartyAction::Befriend { content_id, name } => {
                    let Some(bot) = find_bot_by(instance, leader, *content_id, name) else {
                        // One of the world's bots: kept as a friend as a party bot is, and accepts at once.
                        if let Some((_, saved, _)) = world_bot {
                            let reply_id = saved.content_id;
                            let new = bot_friends::add(leader_content_id, saved);
                            befriended(&mut network, leader, reply_id, name);
                            tracing::info!(
                                "{leader} kept the world bot {name} as a friend (already: {})",
                                !new
                            );
                            return true;
                        }
                        tracing::info!(
                            "{leader} sent {content_id:#x} ({name}) a friend request: none of their bots"
                        );
                        return true;
                    };
                    let (Some(party_bot), Some(actor)) =
                        (instance.party_bots.get(&bot), instance.find_actor(bot))
                    else {
                        return true;
                    };
                    let common = actor.get_common_spawn();
                    let saved = bot_friends::SavedBot {
                        content_id: party_bot.content_id,
                        name: common.name.clone(),
                        classjob: common.classjob_id,
                        look: look_to_hex(&common.look),
                        glamour: party_bot.glamour_name.clone(),
                        added: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|time| time.as_secs() as u32)
                            .unwrap_or_default(),
                    };
                    let reply_id = saved.content_id;
                    let new = bot_friends::add(leader_content_id, saved);
                    befriended(&mut network, leader, reply_id, name);
                    tracing::info!(
                        "{leader} kept their bot {name} as a friend (already: {})",
                        !new
                    );
                }
            }
            true
        }
        ToServer::BotTell(sender, recipient, text) => {
            let sender = *sender;
            let mut data = data.lock();
            let mut network = network.lock();
            let Some(instance) = data.find_actor_instance_mut(sender) else {
                return true;
            };
            let Some(bot) = find_bot_by(instance, sender, 0, recipient) else {
                network.send_to_by_actor_id(
                    sender,
                    FromServer::BotTellNotFound(recipient.clone()),
                    DestinationNetwork::ChatClients,
                );
                return true;
            };
            let content_id = bot_content_id(instance, bot);
            let command = text.trim().to_lowercase();
            let reply = match command.as_str() {
                "dismiss" => {
                    let in_party = instance
                        .party_bots
                        .get(&bot)
                        .is_some_and(|bot| bot.in_party);
                    let targets = bot_targets(instance, sender, bot);
                    instance.party_bots.remove(&bot);
                    network.remove_actor(instance, bot);
                    if in_party {
                        network.send_to_by_actor_id(
                            sender,
                            FromServer::BotPartyUpdate(
                                party_list(instance, sender),
                                PartyUpdateStatus::MemberLeftParty,
                                targets,
                            ),
                            DestinationNetwork::ZoneClients,
                        );
                    }
                    "Goodbye!".to_string()
                }
                "leave" => {
                    let was_in = instance
                        .party_bots
                        .get_mut(&bot)
                        .map(|bot| std::mem::replace(&mut bot.in_party, false))
                        .unwrap_or_default();
                    if was_in {
                        let targets = bot_targets(instance, sender, bot);
                        network.send_to_by_actor_id(
                            sender,
                            FromServer::BotPartyUpdate(
                                party_list(instance, sender),
                                PartyUpdateStatus::MemberLeftParty,
                                targets,
                            ),
                            DestinationNetwork::ZoneClients,
                        );
                        "I've left the party; I'll keep following you.".to_string()
                    } else {
                        "I'm not in your party.".to_string()
                    }
                }
                _ => TELL_HELP.to_string(),
            };
            tracing::info!("{sender} told their bot {recipient}: {command:?}");
            // The answer, as a tell from the bot (sent from it, as tells come from their sender.)
            let world_id = get_config().world.world_id;
            network.send_to_by_actor_id(
                sender,
                FromServer::TellMessageReceived(
                    bot,
                    TellMessage {
                        sender_account_id: content_id,
                        sender_content_id: content_id,
                        sender_world_id: world_id,
                        sender_name: recipient.clone(),
                        message: SeString::from(reply.as_str()),
                        ..Default::default()
                    },
                ),
                DestinationNetwork::ChatClients,
            );
            true
        }
        ToServer::ExamineCharacter(examiner, target) => {
            let data = data.lock();
            let mut network = network.lock();
            let Some(ipc) = examine_information(&data, *examiner, *target) else {
                return true;
            };
            // As retail's: from the one examined.
            network.send_to_by_actor_id(
                *examiner,
                FromServer::PacketSegment(ServerZoneIpcSegment::new(ipc), *target),
                DestinationNetwork::ZoneClients,
            );
            true
        }
        _ => false,
    }
}

/// The Examine window `examiner` gets for `target` (ExamineCharacterInformation): a party bot's, a world bot's (what
/// they wear and their stats) or a player's (what their spawn shows). None for anyone else.
pub(crate) fn examine_information(
    data: &WorldServer,
    examiner: ObjectId,
    target: ObjectId,
) -> Option<ServerZoneIpcData> {
    let instance = data.find_actor_instance(examiner)?;
    let target = &target;
    let (first, second, name) = match (
        instance.find_actor(*target),
        instance.party_bots.get(target),
    ) {
        (
            Some(NetworkedActor::Npc {
                spawn, parameters, ..
            }),
            Some(bot),
        ) => {
            let (first, second) = examine_bytes(
                &spawn.common,
                0,
                Some(&bot.equipped),
                bot.item_level,
                Some(parameters),
            );
            (first, second, spawn.common.name.clone())
        }
        // One of the world's bots: what it wears and its stats, as a party bot's.
        (
            Some(NetworkedActor::Npc {
                spawn,
                parameters,
                shown_as_player: Some(shown),
                ..
            }),
            None,
        ) if instance.world_bots.contains(target) => {
            let who = world_bots::shown(&data.world_bots, *target);
            let (first, second) = examine_bytes(
                &spawn.common,
                shown.title_id,
                who.map(|who| &who.equipped),
                who.map(|who| who.item_level).unwrap_or(0),
                Some(parameters),
            );
            (first, second, spawn.common.name.clone())
        }
        // A player: what their spawn shows (their gear's items and stats aren't on the server's side.)
        (Some(NetworkedActor::Player { spawn, .. }), _) => {
            let (first, second) = examine_bytes(&spawn.common, spawn.title_id, None, 0, None);
            (first, second, spawn.common.name.clone())
        }
        _ => return None,
    };
    Some(ServerZoneIpcData::ExamineCharacterInformation {
        unk1: first,
        name,
        unk2: second,
    })
}

/// Removes every bot that joined `leader` from their instance. Returns how many.
pub fn dismiss_party_bots(
    data: &mut WorldServer,
    network: &mut NetworkState,
    leader: ObjectId,
) -> usize {
    let Some(instance) = data.find_actor_instance_mut(leader) else {
        return 0;
    };
    let bots: Vec<ObjectId> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.leader == leader)
        .map(|(id, _)| *id)
        .collect();
    for id in &bots {
        instance.party_bots.remove(id);
        network.remove_actor(instance, *id);
    }
    bots.len()
}

/// Sends away the duty's own members of `leader`'s party, the bots the Duty Finder added (`duty_filled`) and Duty
/// Support's members (party NPCs), as the duty ends for them; the bots of their own party stay with them. Returns how
/// many went.
pub fn dismiss_duty_members(
    data: &mut WorldServer,
    network: &mut NetworkState,
    leader: ObjectId,
) -> usize {
    let Some(instance) = data.find_actor_instance_mut(leader) else {
        return 0;
    };
    let bots: Vec<ObjectId> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.leader == leader && (bot.duty_filled || bot.party_npc.is_some()))
        .map(|(id, _)| *id)
        .collect();
    for id in &bots {
        instance.party_bots.remove(id);
        network.remove_actor(instance, *id);
    }
    bots.len()
}

/// What one enemy fighting the party is doing.
struct Engaged {
    id: ObjectId,
    position: Vec3A,
    /// Whom it's after most.
    after: Option<ObjectId>,
    /// Its hitbox radius (its timeline's): how far from its middle its edge is.
    hitbox: f32,
    /// Which way it faces (a boss fight's spots are round from there.)
    rotation: f32,
    /// Its statuses (whether it turns an attack back: `reflect.rs`.)
    statuses: Vec<u16>,
}

/// What a healer does while the fight goes on with nothing to hit (`fight_unseen`), when it `may` (a healer, its
/// last heal done, not busy): its area heal if enough are hurt, else its heal on whoever is lowest below its line.
/// `(action, whom: None for round itself, whether it's the area heal)`.
pub(crate) fn heals_between(
    may: bool,
    area_heal: Option<u32>,
    heal: Option<u32>,
    hurt: Option<ObjectId>,
) -> Option<(u32, Option<ObjectId>, bool)> {
    if !may {
        return None;
    }
    area_heal.map(|action| (action, None, true)).or_else(|| {
        heal.zip(hurt)
            .map(|(action, patient)| (action, Some(patient), false))
    })
}

/// Whether the party is in a boss fight: a boss its duty's director is fighting (`DirectorData::bosses_fought`, from
/// its pull until it falls) is after one of them, or it's a trial, all of which is one. Until it's over the bots
/// fight from spots of their own (`boss_fight_spot`) rather than keeping near the one they follow.
fn boss_fight(
    instance: &mut Instance,
    game_data: &Arc<Mutex<GameData>>,
    engaged: &[Engaged],
) -> bool {
    if engaged.is_empty() {
        return false;
    }
    let fought: Vec<ObjectId> = instance
        .directors
        .iter()
        .flat_map(|director| director.bosses_fought())
        .collect();
    if engaged.iter().any(|enemy| fought.contains(&enemy.id)) {
        return true;
    }
    let content = instance.content_finder_condition_id;
    *instance
        .trial
        .get_or_insert_with(|| content != 0 && game_data.lock().content_is_trial(content))
}

/// Tells every bot in this instance what to do this tick (see the module's description.)
pub fn update(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
) {
    if instance.party_bots.is_empty() {
        return;
    }
    let now = Instant::now();
    // Before the duty begins the bots stand where they came in, inside the entrance circle, and do nothing
    // (`Instance::awaiting_commence`): they went off and fought the Howling Eye's Garuda through Bob's opening (Bob's
    // bundle 20261111-112150.)
    // Nor while their player is arriving where a director moved them (`Instance::arriving`): the Praetorium's last boss
    // came as Bob's loading screen after cutscene 118 was up, and the bots fought it without him (his mark of
    // 2026-11-26: "bots did not wait for all players to leave the cutscene before attacking".)
    let waiting = instance.everyone_waits();

    // Bots whose player left (or that are gone themselves) leave too.
    let gone: Vec<ObjectId> = instance
        .party_bots
        .iter()
        .filter(|(id, bot)| {
            !instance.actors.contains_key(id) || !instance.actors.contains_key(&bot.leader)
        })
        .map(|(id, _)| *id)
        .collect();
    let mut left_behind = HashSet::new();
    for id in gone {
        if let Some(bot) = instance.party_bots.remove(&id)
            && bot.in_party
            && !instance.actors.contains_key(&bot.leader)
        {
            left_behind.insert(bot.leader);
        }
        if instance.actors.contains_key(&id) {
            network.lock().remove_actor(instance, id);
        }
    }
    // A player who left the zone without their bots (they don't follow): their party list empties.
    for leader in left_behind {
        network.lock().send_to_by_actor_id(
            leader,
            FromServer::BotParty(None),
            DestinationNetwork::ZoneClients,
        );
    }
    if waiting {
        return;
    }

    tend_the_fallen(network, instance, now);
    raise_the_fallen(network, game_data, instance, now);
    party_npc::update_yells(network, game_data, instance, now);

    let leaders: HashSet<ObjectId> = instance.party_bots.values().map(|bot| bot.leader).collect();
    for leader in leaders {
        update_party(network, game_data, instance, leader, now);
    }
}

/// How long a bot takes to accept a Raise (a player's choice; this is a moment.)
const RAISE_ACCEPT_DELAY: Duration = Duration::from_secs(2);
/// How long a bot lies dead before it gets up by itself beside the one it follows.
const GET_UP_AFTER: Duration = Duration::from_secs(30);
/// Status: a revive offered by Raise (`EffectsBuilder::offer_revive`), Weakness and Brink of Death (100 s), and the
/// 5 s status retail gives a raised player: as the server's `revive_in_place` gives a player.
const STATUS_REVIVE_OFFER: u16 = 148;
const STATUS_WEAKNESS: u16 = 43;
const STATUS_BRINK_OF_DEATH: u16 = 44;
const STATUS_RAISED: u16 = crate::server::action::STATUS_RAISED;
const WEAKNESS_DURATION: f32 = 100.0;
const RAISED_DURATION: f32 = 5.0;

/// Dead bots: a bot lies where it fell, as a player does (`kill_actor` doesn't fade it out.) Raised (someone's Raise
/// offered it a revive, status 148), it accepts after `RAISE_ACCEPT_DELAY` and gets up there as a raised player
/// does: 20 % of its HP and MP, Weakness (Brink of Death if already weakened) and status 418, the raise's stand-up
/// (ZoneIn with its raise animation, then its mode back to normal.) Not raised within `GET_UP_AFTER`, it gets up by
/// itself beside the one it follows, at full HP and MP, as a player returning would, and carries on.
fn tend_the_fallen(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance, now: Instant) {
    let ids: Vec<ObjectId> = instance.party_bots.keys().copied().collect();
    for id in ids {
        let Some(actor) = instance.find_actor(id) else {
            continue;
        };
        let dead = actor.get_common_spawn().mode == CharacterMode::Dead
            || actor.get_common_spawn().health_points == 0;
        let offered = actor
            .status_effects()
            .is_some_and(|effects| effects.get(STATUS_REVIVE_OFFER).is_some());
        let Some(bot) = instance.party_bots.get_mut(&id) else {
            continue;
        };
        if !dead {
            bot.dead_since = None;
            bot.revive_seen = None;
            continue;
        }
        let since = *bot.dead_since.get_or_insert(now);
        if offered && bot.revive_seen.is_none() {
            bot.revive_seen = Some(now);
        }
        let leader = bot.leader;
        if bot
            .revive_seen
            .is_some_and(|seen| now.duration_since(seen) >= RAISE_ACCEPT_DELAY)
        {
            bot.dead_since = None;
            bot.revive_seen = None;
            raise_bot(network, instance, id);
        } else if now.duration_since(since) >= GET_UP_AFTER {
            bot.dead_since = None;
            bot.revive_seen = None;
            back_to_the_start(network, instance, id, leader);
        }
    }
}

/// Healer bots raise the dead of their party (the one they follow, and that player's other bots), in combat or out of
/// it, before healing: the nearest within their raise's range that hasn't a revive offered already and isn't being
/// raised by another bot. A raised player accepts as from anyone; a bot accepts by itself (`tend_the_fallen`.)
fn raise_the_fallen(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    now: Instant,
) {
    let is_dead = |instance: &Instance, id: ObjectId| {
        instance.find_actor(id).is_some_and(|actor| {
            let common = actor.get_common_spawn();
            common.mode == CharacterMode::Dead || common.health_points == 0
        })
    };
    let offered = |instance: &Instance, id: ObjectId| {
        instance
            .find_actor(id)
            .and_then(|actor| actor.status_effects())
            .is_some_and(|effects| effects.get(STATUS_REVIVE_OFFER).is_some())
    };
    let healers: Vec<(ObjectId, ObjectId, u32, f32)> = instance
        .party_bots
        .iter()
        .filter_map(|(id, bot)| {
            let (raise, range) = bot.raise_action?;
            (now >= bot.next_heal && bot.raising.is_none_or(|(_, until)| until <= now))
                .then_some((*id, bot.leader, raise, range))
        })
        .collect();
    for (healer, leader, raise, range) in healers {
        let Some(NetworkedActor::Npc {
            spawn,
            cast,
            status_effects,
            ..
        }) = instance.find_actor(healer)
        else {
            continue;
        };
        // (Not while just raised itself: `modifiers::holds_actions`.)
        if spawn.common.health_points == 0
            || cast.is_some_and(|cast| cast.until > now)
            || modifiers::holds_actions(status_effects)
        {
            continue;
        }
        let here = spawn.common.position.0;
        let taken: Vec<ObjectId> = instance
            .party_bots
            .values()
            .filter_map(|bot| bot.raising)
            .filter(|(_, until)| *until > now)
            .map(|(target, _)| target)
            .collect();
        let mut fallen: Vec<ObjectId> = vec![leader];
        fallen.extend(
            instance
                .party_bots
                .iter()
                .filter(|(id, bot)| bot.leader == leader && **id != healer)
                .map(|(id, _)| *id),
        );
        let target = fallen
            .into_iter()
            .filter(|id| is_dead(instance, *id) && !offered(instance, *id) && !taken.contains(id))
            .filter_map(|id| {
                let distance = instance.find_actor(id)?.position().0.distance(here);
                (distance <= range.max(1.0)).then_some((id, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id);
        let Some(target) = target else {
            continue;
        };
        npc_use_action(network, game_data, instance, healer, raise, target);
        let cast = game_data
            .lock()
            .get_casttime(raise)
            .map(|(_, ms)| ms)
            .unwrap_or(0) as f32
            / 1000.0;
        if let Some(bot) = instance.party_bots.get_mut(&healer) {
            bot.raising = Some((target, now + Duration::from_secs_f32(cast + 1.0)));
            bot.next_heal = now + Duration::from_secs_f32(cast.max(BOT_PACE));
        }
        tracing::info!("Party bot {healer} raises {target} ({raise}, {cast} s)");
    }
}

/// Where someone who accepts a Raise gets up: beside whoever raised them (the source of their revive offer), where
/// that one stands as they accept. Retail warped the raised player onto their raiser (within a yalm) in each of 44
/// raises in Bob's Chronofoil captures, however far off they had died (up to 21 yalms in combat); `None` if the
/// raiser isn't here, when they get up where they lie.
pub fn raiser_position(instance: &Instance, raised: ObjectId) -> Option<Position> {
    let raiser = instance
        .find_actor(raised)?
        .status_effects()?
        .get(STATUS_REVIVE_OFFER)?
        .source_actor_id;
    if raiser == raised {
        return None;
    }
    instance.find_actor(raiser).map(|actor| actor.position())
}

/// A bot raised beside its raiser (see `tend_the_fallen`, `raiser_position`.)
fn raise_bot(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance, id: ObjectId) {
    let beside = raiser_position(instance, id);
    let Some(actor) = instance.find_actor_mut(id) else {
        return;
    };
    if let Some(position) = beside {
        let rotation = actor.rotation();
        actor.get_common_spawn_mut().position = position;
        network.lock().send_in_range_instance(
            id,
            instance,
            FromServer::ActorMove(
                id,
                position,
                rotation,
                MoveAnimationType::empty(),
                MoveAnimationState::None,
                JumpState::NoneOrFalling,
                Some((NPC_RUN_SPEED * 10.0) as u8),
            ),
            DestinationNetwork::ZoneClients,
        );
    }
    let Some(actor) = instance.find_actor_mut(id) else {
        return;
    };
    let weakened = actor
        .status_effects()
        .is_some_and(|effects| effects.get(STATUS_WEAKNESS).is_some());
    if let Some(effects) = actor.status_effects_mut() {
        effects.remove(STATUS_REVIVE_OFFER);
        effects.remove(STATUS_WEAKNESS);
    }
    let common = actor.get_common_spawn_mut();
    common.health_points = (common.max_health_points / 5).max(1);
    common.resource_points = common.max_resource_points / 5;
    stand_up(network, instance, id);
    let penalty = if weakened {
        STATUS_BRINK_OF_DEATH
    } else {
        STATUS_WEAKNESS
    };
    for (status, duration) in [
        (penalty, WEAKNESS_DURATION),
        (STATUS_RAISED, RAISED_DURATION),
    ] {
        gain_effect_instance(
            network.clone(),
            ClientId::default(),
            instance,
            id,
            status,
            0,
            duration,
            ObjectId(0xE000_0000),
            true,
        );
    }
    update_actor_hp_mp(network.clone(), instance, id);
    tracing::info!("Party bot {id} was raised");
}

/// The raise's stand-up for everyone near (ZoneIn with its raise animation, as others see a raised player), then the
/// bot's mode back to normal and its state to following.
fn stand_up(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance, id: ObjectId) {
    let mut network = network.lock();
    network.send_ac_in_range_inclusive_instance(
        instance,
        id,
        ActorControlCategory::ZoneIn {
            warp_finish_anim: 1,
            raise_anim: 1,
            unk1: 0,
        },
    );
    set_character_mode(instance, &mut network, id, CharacterMode::Normal, 0, true);
    if let Some(NetworkedActor::Npc {
        state,
        navmesh_path,
        enmity,
        ..
    }) = instance.find_actor_mut(id)
    {
        *state = NpcState::Follow;
        navmesh_path.clear();
        enmity.clear();
    }
}

/// A bot that wasn't raised gets up beside the one it follows (see `tend_the_fallen`): taken away from where it lay
/// and spawned again there, alive, at full HP and MP.
pub(super) fn get_up_beside(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    id: ObjectId,
    leader: ObjectId,
) {
    let Some(spot) = formation_spot_now(instance, id, leader) else {
        return;
    };
    let Some(mut actor) = instance.actors.remove(&id) else {
        return;
    };
    // Clients forget it where it lay; it's spawned for them again, standing, where it gets up.
    network.lock().remove_actor(instance, id);
    if let NetworkedActor::Npc {
        spawn,
        state,
        navmesh_path,
        enmity,
        status_effects,
        cast,
        ..
    } = &mut actor
    {
        spawn.common.mode = CharacterMode::Normal;
        spawn.common.mode_arg = 0;
        spawn.common.health_points = spawn.common.max_health_points;
        spawn.common.resource_points = spawn.common.max_resource_points;
        spawn.common.position = spot.0;
        spawn.common.rotation = spot.1;
        *state = NpcState::Follow;
        navmesh_path.clear();
        enmity.clear();
        *cast = None;
        status_effects.remove(STATUS_REVIVE_OFFER);
    }
    instance.actors.insert(id, actor);
    if let Some(bot) = instance.party_bots.get_mut(&id) {
        bot.path.clear();
        bot.walking_itself = true;
    }
    update_actor_hp_mp(network.clone(), instance, id);
    tracing::info!("Party bot {id} got up by itself beside {leader}");
}

/// Where a bot is put at once beside the one it follows (got up by itself, back at a wipe): its corner of the diamond
/// round them (`PartyBot::diamond`), facing their way, on the floor there; `FOLLOW_DISTANCE` behind them before it
/// has one. Retail's Duty Support members came in and back in their diamond, inside the entrance circle (Bob's
/// captures 6320ae56, deea324c, 9ba7d981: 1.0 to 2.0 yalms from the player); Kawari put every bot on one spot
/// behind the player, at Castrum Meridianum's entrance at the circle's edge, and from there they walked out
/// through it into the air (Bob's mark of 2026-11-20: "the player NPCS are standing in the air".) The formation
/// faces the player's way from then on.
fn formation_spot_now(
    instance: &mut Instance,
    id: ObjectId,
    leader: ObjectId,
) -> Option<(Position, f32)> {
    let (anchor, facing) = instance
        .find_actor(leader)
        .map(|actor| (actor.position().0, actor.rotation()))?;
    let (ahead, side) = instance
        .party_bots
        .get(&id)
        .and_then(|bot| bot.diamond)
        .unwrap_or((-FOLLOW_DISTANCE, 0.0));
    let spot = brink::on_the_floor(
        instance.brink.as_ref(),
        spot_around(anchor, facing, ahead, side),
    );
    // On the player's floor: the spot's settled floor if it's near theirs, else where they stand.
    let settled = match instance.collision.as_deref() {
        Some(collision) => collision.settle(spot),
        None => instance.navmesh.ground_under(spot).unwrap_or(spot),
    };
    let at = if (settled.y - anchor.y).abs() <= 2.0 {
        settled
    } else {
        anchor
    };
    instance.formation_facings.insert(leader, (anchor, facing));
    Some((Position(at), facing))
}

/// Where `leader`'s bots go when a director sends them on (`director:warp_players`): each its corner of the diamond
/// round where the leader is sent, facing their way, on the floor there (`formation_spot_now` from that spot). Bob's
/// mark of 2026-11-23 in Castrum Meridianum: "player NPCs didn't go with me on teleport normally on duties like this if a
/// character is teleported then every character is teleported": the cutscene before the last room sent him in and
/// left his three bots outside its walls (24 yalms off, inside `CATCH_UP_DISTANCE`, walled for 110 s.)
pub fn spots_beside(
    instance: &Instance,
    leader: ObjectId,
    to: Vec3A,
    facing: f32,
) -> Vec<(ObjectId, Vec3A)> {
    let mut bots: Vec<(ObjectId, &PartyBot)> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.leader == leader)
        .map(|(id, bot)| (*id, bot))
        .collect();
    bots.sort_by_key(|(_, bot)| bot.order);
    bots.into_iter()
        .map(|(id, bot)| {
            let (ahead, side) = bot.diamond.unwrap_or((-FOLLOW_DISTANCE, 0.0));
            let spot = brink::on_the_floor(
                instance.brink.as_ref(),
                spot_around(to, facing, ahead, side),
            );
            let settled = match instance.collision.as_deref() {
                Some(collision) => collision.settle(spot),
                None => instance.navmesh.ground_under(spot).unwrap_or(spot),
            };
            (
                id,
                if (settled.y - to.y).abs() <= 2.0 {
                    settled
                } else {
                    to
                },
            )
        })
        .collect()
}

/// Sends `leader`'s bots on with them (`spots_beside`): put there at once (ActorSetPos and ZoneIn, as a bot catching
/// up), their way there and their walling forgotten.
pub fn warp_beside(
    network: &mut NetworkState,
    instance: &mut Instance,
    leader: ObjectId,
    to: Vec3A,
    facing: f32,
) {
    for (bot_id, spot) in spots_beside(instance, leader, to, facing) {
        if let Some(NetworkedActor::Npc {
            spawn,
            navmesh_path,
            ..
        }) = instance.find_actor_mut(bot_id)
        {
            spawn.common.position = Position(spot);
            spawn.common.rotation = facing;
            navmesh_path.clear();
        }
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.path.clear();
            bot.walled_since = None;
            bot.far_since = None;
        }
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorSetPos(
            kawari::ipc::zone::ActorSetPos {
                position: Position(spot),
                rotation: facing,
                ..Default::default()
            },
        ));
        network.send_to_instance(
            ObjectId::default(),
            instance,
            FromServer::PacketSegment(ipc, bot_id),
            DestinationNetwork::ZoneClients,
        );
        network.send_ac_in_range_inclusive_instance(
            instance,
            bot_id,
            ActorControlCategory::ZoneIn {
                warp_finish_anim: 1,
                raise_anim: 0,
                unk1: 0,
            },
        );
    }
    instance.formation_facings.insert(leader, (to, facing));
}

/// `leader`'s bots, all there are now, where they stand as they come into a zone with them: each in its corner of the
/// diamond round them, as retail's Duty Support members came in, inside a duty's entrance circle; but those shown as
/// players on retail's own spots for a duty's players, while there are any free (`Instance::entrance_spot`.) Whoever put
/// them in their party (kept friends, `arrive`; the Duty Finder, `fill_duty_party`; Duty Support): until 2027-01-01 only
/// the first did, and the Duty Finder's stood where `spawn_bot` put them, 2.5 yalms behind the player whatever was there
/// (Bob's marks of 2026-12-31 and 2027-01-01 in the Navel (Hard): four of seven dead on coming in.)
pub fn come_in(instance: &mut Instance, game_data: &mut GameData, leader: ObjectId) {
    place_in_the_diamond(instance, game_data, leader);
    stand_at_the_entrance(instance, leader);
}

/// The bots shown as players on the duty's entrance spots (`come_in`), in the order they joined.
fn stand_at_the_entrance(instance: &mut Instance, leader: ObjectId) {
    let Some((at, facing)) = instance
        .find_actor(leader)
        .map(|actor| (actor.position().0, actor.rotation()))
    else {
        return;
    };
    let mut bots: Vec<(usize, ObjectId)> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.leader == leader && bot.party_npc.is_none())
        .map(|(id, bot)| (bot.order, *id))
        .collect();
    bots.sort_by_key(|(order, _)| *order);
    for (_, id) in bots {
        let Some(spot) = instance.entrance_spot(id, false) else {
            return;
        };
        if let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor_mut(id) {
            spawn.common.position = spot;
            spawn.common.rotation = facing;
        }
        instance.came_in_at.insert(leader, at);
    }
}

/// Puts each of `leader`'s bots in its corner of the diamond round them at once (`diamond_spots`,
/// `formation_spot_now`.)
fn place_in_the_diamond(instance: &mut Instance, game_data: &mut GameData, leader: ObjectId) {
    let Some(NetworkedActor::Player { spawn: player, .. }) = instance.find_actor(leader) else {
        return;
    };
    let player_role = game_data
        .classjob_role(player.common.classjob_id)
        .map(|(role, _, _)| role)
        .unwrap_or(ROLE_MELEE);
    let mut bots: Vec<(ObjectId, u32, u8)> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.leader == leader)
        .map(|(id, bot)| {
            let role = match bot.role {
                BotRole::Tank => ROLE_TANK,
                BotRole::Healer => ROLE_HEALER,
                BotRole::Dps if bot.attack_range > MELEE_RANGE => ROLE_RANGED,
                BotRole::Dps => ROLE_MELEE,
            };
            (*id, bot.order as u32, role)
        })
        .collect();
    bots.sort_by_key(|(_, order, _)| *order);
    let roles: Vec<(ObjectId, u8)> = bots.iter().map(|(id, _, role)| (*id, *role)).collect();
    let spots = diamond_spots(player_role, &roles);
    for (id, _, _) in &bots {
        if let Some(bot) = instance.party_bots.get_mut(id) {
            bot.diamond = spots.get(id).copied();
        }
        let Some((position, rotation)) = formation_spot_now(instance, *id, leader) else {
            continue;
        };
        if let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor_mut(*id) {
            spawn.common.position = position;
            spawn.common.rotation = rotation;
        }
    }
}

/// A Player NPC goes back with its party at a wipe as retail's other party members did (three wipes in parties of
/// players, Bob's Chronofoil captures 1aac5be2, 84cdbfb1 and dd09ac61): it stays spawned (no DeleteActor or
/// SpawnPlayer for any member), and as the player is sent back it gets an ActorSetPos of its own with the player's
/// warp type and argument (Event, 2), its mode back to normal (ActorControl 2 with 1), ActorControls 60 and 1529, and
/// ZoneIn (200 with 1), alive and whole. Before, it was taken away and spawned again (`get_up_beside`, as retail does
/// the Duty Support members): the likeliest cause of the client's party list breaking at a wipe (Bob's bundle
/// 20261110-141944: "on reset the party list broke".)
pub(super) fn return_beside(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    id: ObjectId,
    leader: ObjectId,
) {
    let Some(spot) = formation_spot_now(instance, id, leader) else {
        return;
    };
    let Some(NetworkedActor::Npc {
        spawn,
        state,
        navmesh_path,
        enmity,
        status_effects,
        cast,
        ..
    }) = instance.find_actor_mut(id)
    else {
        return;
    };
    spawn.common.health_points = spawn.common.max_health_points;
    spawn.common.resource_points = spawn.common.max_resource_points;
    spawn.common.position = spot.0;
    spawn.common.rotation = spot.1;
    *state = NpcState::Follow;
    navmesh_path.clear();
    enmity.clear();
    *cast = None;
    status_effects.remove(STATUS_REVIVE_OFFER);
    if let Some(bot) = instance.party_bots.get_mut(&id) {
        bot.path.clear();
        bot.walking_itself = true;
        bot.dead_since = None;
        bot.revive_seen = None;
    }
    {
        let mut network = network.lock();
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorSetPos(
            kawari::ipc::zone::ActorSetPos {
                position: spot.0,
                rotation: spot.1,
                warp_type: kawari::common::WarpType::Event,
                arg: 2,
                ..Default::default()
            },
        ));
        network.send_to_instance(
            ObjectId::default(),
            instance,
            FromServer::PacketSegment(ipc, id),
            DestinationNetwork::ZoneClients,
        );
        set_character_mode(instance, &mut network, id, CharacterMode::Normal, 0, true);
        for category in [
            ActorControlCategory::PlayIdleAnimation,
            ActorControlCategory::UnkAnimationRelated,
            ActorControlCategory::ZoneIn {
                warp_finish_anim: 1,
                raise_anim: 0,
                unk1: 0,
            },
        ] {
            network.send_ac_in_range_inclusive_instance(instance, id, category);
        }
    }
    update_actor_hp_mp(network.clone(), instance, id);
    tracing::info!("Party bot {id} went back beside {leader}");
}

/// A party's NPC back beside the one it follows at a wipe: a Duty Support member spawned again there (as retail's
/// were), a Player NPC moved there (as retail's party members were.)
pub(super) fn back_to_the_start(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    id: ObjectId,
    leader: ObjectId,
) {
    let player_npc = instance
        .party_bots
        .get(&id)
        .is_some_and(|bot| bot.party_npc.is_none());
    if player_npc {
        return_beside(network, instance, id, leader);
    } else {
        get_up_beside(network, instance, id, leader);
    }
}

/// The heal for everyone round it a healer uses now, if it has any (`heals`, in turn from `next`) and at least
/// `AREA_HEAL_HURT` of the living party (`healths`, percent) are below its line.
pub fn area_heal_due(heals: &[u32], next: usize, healths: &[f32], below: f32) -> Option<u32> {
    if heals.is_empty() {
        return None;
    }
    let hurt = healths.iter().filter(|percent| **percent < below).count();
    (hurt >= AREA_HEAL_HURT).then(|| heals[next % heals.len()])
}

fn health_percent(actor: &NetworkedActor) -> f32 {
    let common = actor.get_common_spawn();
    if common.max_health_points == 0 {
        100.0
    } else {
        common.health_points as f32 * 100.0 / common.max_health_points as f32
    }
}

fn update_party(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    leader: ObjectId,
    now: Instant,
) {
    let bots: Vec<(ObjectId, PartyBot)> = instance
        .party_bots
        .iter()
        .filter(|(_, bot)| bot.leader == leader)
        .map(|(id, bot)| (*id, bot.clone()))
        .collect();
    let mut members: Vec<ObjectId> = vec![leader];
    members.extend(bots.iter().map(|(id, _)| *id));

    // Who the party follows: its tank (the player, if they're one; else a tank bot), or the player.
    let leader_classjob = instance
        .find_actor(leader)
        .map(|actor| actor.get_common_spawn().classjob_id)
        .unwrap_or(0);
    let leader_is_tank = game_data
        .lock()
        .classjob_role(leader_classjob)
        .is_some_and(|(role, _, _)| role == ROLE_TANK);
    let tank_bot = bots
        .iter()
        .find(|(id, bot)| {
            bot.role == BotRole::Tank
                && instance
                    .find_actor(*id)
                    .is_some_and(|actor| actor.get_common_spawn().health_points > 0)
        })
        .map(|(id, _)| *id);
    let tank = if leader_is_tank {
        Some(leader)
    } else {
        tank_bot
    };
    // Every tank of the party: an enemy one of them holds is no other's to take (`held_by_another_tank`.)
    let tanks: HashSet<ObjectId> = bots
        .iter()
        .filter(|(_, bot)| bot.role == BotRole::Tank)
        .map(|(id, _)| *id)
        .chain(leader_is_tank.then_some(leader))
        .collect();
    let leader_target = instance
        .find_actor(leader)
        .map(|actor| actor.get_common_spawn().target_id.object_id)
        .filter(|target| target.is_valid());

    // Everything fighting the party: any NPC (not a bot) with one of them on its enmity list, unless the director has
    // made it untargetable (`Instance::untargetable_npcs`: Titan as he leaps and behind his Heart.)
    let engaged: Vec<Engaged> = instance
        .actors
        .iter()
        .filter(|(id, _)| !instance.party_bots.contains_key(id))
        // Nor a launcher (`launcher::is_launcher`: retail's took no hit), nor a director's helper: whatever no area
        // action lands on (`action::beyond_area_actions`). One of Bob's bots felled a helper 2 s into the Porta
        // Decumana's twelve casts (2026-11-28: its Kill and Defeated in the server's capture.)
        .filter(|(id, actor)| !crate::server::action::beyond_area_actions(instance, **id, actor))
        .filter_map(|(id, actor)| match actor {
            NetworkedActor::Npc {
                enmity,
                spawn,
                timeline,
                status_effects,
                ..
            } if spawn.common.health_points > 0
                // Not one that can't be hit, or that the director holds at its floor and is at it (the
                // Praetorium's four at 1 HP, waiting to go): attacks on it are wasted.
                && worth_attacking(instance, *id, spawn.common.health_points)
                && (enmity.keys().any(|hated| members.contains(hated))
                    || instance.party_focus.contains(id)) =>
            {
                let after = enmity
                    .iter()
                    .max_by_key(|(_, amount)| **amount)
                    .map(|(hated, _)| *hated);
                Some(Engaged {
                    id: *id,
                    position: spawn.common.position.0,
                    after,
                    hitbox: timeline.hitbox_radius,
                    rotation: spawn.common.rotation,
                    statuses: status_effects.ids().collect(),
                })
            }
            _ => None,
        })
        .collect();
    let is_engaged = |id: ObjectId| engaged.iter().any(|enemy| enemy.id == id);
    let boss_fight = boss_fight(instance, game_data, &engaged);
    // The fight goes on though nothing of it can be hit just now (Leviathan under the barge, both his parts
    // untargetable for 20 s round his Tidal Wave): the healers go on healing (`heals_between`.)
    let fight_unseen = engaged.is_empty()
        && instance.actors.iter().any(|(id, actor)| {
            !instance.party_bots.contains_key(id)
                && matches!(actor, NetworkedActor::Npc { enmity, spawn, .. }
                    if spawn.common.health_points > 0
                        && enmity.keys().any(|hated| members.contains(hated)))
        });

    // Whom the healer helps first: the lowest of the party, if they're below its line (`PartyBot::heal_below`.)
    let hurt = members
        .iter()
        .filter_map(|id| instance.find_actor(*id).map(|actor| (*id, actor)))
        .filter(|(_, actor)| actor.get_common_spawn().health_points > 0)
        .map(|(id, actor)| (id, health_percent(actor)))
        .min_by(|a, b| a.1.total_cmp(&b.1));

    // Who of the party has something Esuna takes off (the Status sheet's CanDispel), the first found: The Whorleater
    // (Hard)'s Heavy from Grand Fall ("esunable", The Scrub's guide), Paralysis from a wavespine Sahagin, Dropsy.
    let afflicted: Vec<ObjectId> = {
        let mut game_data = game_data.lock();
        members
            .iter()
            .filter_map(|id| instance.find_actor(*id).map(|actor| (*id, actor)))
            .filter(|(_, actor)| actor.get_common_spawn().health_points > 0)
            .filter(|(_, actor)| {
                actor.status_effects().is_some_and(|effects| {
                    effects.ids().any(|status| game_data.is_dispellable(status))
                })
            })
            .map(|(id, _)| id)
            .collect()
    };
    let mut cleansing: Vec<ObjectId> = Vec::new();

    // How many of the party each healer's line finds hurt (for `PartyBot::area_heals`.)
    let healths: Vec<f32> = members
        .iter()
        .filter_map(|id| instance.find_actor(*id))
        .filter(|actor| actor.get_common_spawn().health_points > 0)
        .map(health_percent)
        .collect();

    // Where everyone is and faces, and each bot's place behind the one it follows.
    let where_is: HashMap<ObjectId, (Vec3A, f32)> = members
        .iter()
        .filter_map(|id| {
            instance
                .find_actor(*id)
                .map(|actor| (*id, (actor.position().0, actor.rotation())))
        })
        .collect();
    // Where the leader walked (`Instance::footsteps`), and the trail as it stands for this tick's bots.
    if let Some((position, _)) = where_is.get(&leader).copied() {
        record_footstep(instance, leader, position);
    }
    let trail: Vec<Vec3A> = instance
        .footsteps
        .get(&leader)
        .map(|steps| steps.iter().copied().collect())
        .unwrap_or_default();

    // The way the formation faces: the leader's, taken only as they move (`FORMATION_MOVED`).
    let formation_facing = where_is.get(&leader).copied().map(|(position, rotation)| {
        let entry = instance
            .formation_facings
            .entry(leader)
            .or_insert((position, rotation));
        let moved = Vec3A::new(position.x - entry.0.x, 0.0, position.z - entry.0.z).length();
        if moved > FORMATION_MOVED {
            entry.1 = rotation;
        }
        entry.0 = position;
        entry.1
    });
    let follows = |bot_id: ObjectId| {
        if Some(bot_id) == tank {
            leader
        } else {
            tank.unwrap_or(leader)
        }
    };
    // Out of combat everyone keeps their place in the diamond around the player (`diamond_spots`), the player in
    // their own role's corner.
    let spots = {
        let mut by_order: Vec<&(ObjectId, PartyBot)> = bots.iter().collect();
        by_order.sort_by_key(|(_, bot)| bot.order);
        let roles: Vec<(ObjectId, u8)> = by_order
            .iter()
            .map(|(id, bot)| {
                let role = match bot.role {
                    BotRole::Tank => ROLE_TANK,
                    BotRole::Healer => ROLE_HEALER,
                    BotRole::Dps if bot.attack_range > MELEE_RANGE => ROLE_RANGED,
                    BotRole::Dps => ROLE_MELEE,
                };
                (*id, role)
            })
            .collect();
        let player_role = game_data
            .lock()
            .classjob_role(leader_classjob)
            .map(|(role, _, _)| role)
            .unwrap_or(ROLE_MELEE);
        diamond_spots(player_role, &roles)
    };

    for (id, spot) in &spots {
        if let Some(bot) = instance.party_bots.get_mut(id) {
            bot.diamond = Some(*spot);
        }
    }

    // What's in front of each boss someone holds: nobody else's place (`placement::Front`.)
    let fronts: Vec<placement::Front> = engaged
        .iter()
        .filter(|enemy| boss_fight && enemy.hitbox >= HAS_A_FRONT)
        .filter_map(|enemy| {
            let holder = enemy.after?;
            let at = instance.find_actor(holder)?.position().0;
            Some(placement::Front::of(
                enemy.position,
                enemy.rotation,
                holder,
                at,
            ))
        })
        .collect();

    // Who's in one with somewhere else to be, and since when (`leaves_the_front`.)
    let in_a_front = |who: ObjectId, point: Vec3A| {
        fronts
            .iter()
            .any(|front| front.holder != who && front.holds(point, 0.0))
    };
    let standing_in_it: HashMap<ObjectId, Instant> = bots
        .iter()
        .filter(|(id, bot)| {
            instance
                .find_actor(*id)
                .is_some_and(|actor| in_a_front(*id, actor.position().0))
                && bot.boss_spot.is_some_and(|spot| !in_a_front(*id, spot))
        })
        .map(|(id, _)| (*id, instance.in_the_front.get(id).copied().unwrap_or(now)))
        .collect();
    instance.in_the_front = standing_in_it;

    // In a boss fight, each bot's place among those of its kind (healers, ranged, melee), for its spot round the boss.
    let mut slots: HashMap<ObjectId, usize> = HashMap::new();
    {
        let mut by_order: Vec<&(ObjectId, PartyBot)> = bots.iter().collect();
        by_order.sort_by_key(|(_, bot)| bot.order);
        let mut counts = [0_usize; 3];
        for (id, bot) in by_order {
            let kind = boss_spot_kind(bot);
            slots.insert(*id, counts[kind]);
            counts[kind] += 1;
        }
    }
    let mut boss_spots: Vec<(ObjectId, Option<Vec3A>)> = Vec::new();

    let mut heals = Vec::new();
    let mut area_heals_used = Vec::new();
    let mut provokes = Vec::new();
    let mut specials: Vec<(ObjectId, u32, ObjectId, Vec<ObjectId>)> = Vec::new();
    let mut tank_answers: Vec<(ObjectId, HashMap<ObjectId, Instant>)> = Vec::new();
    let mut repulls: Vec<(ObjectId, ObjectId)> = Vec::new();
    let mut walks = Vec::new();
    // Whether the zone's collision stopped each walking bot this tick, and since when (`walk_like_a_player`.)
    let mut walled: Vec<(ObjectId, Option<Instant>)> = Vec::new();
    // Since when each walking bot has been too far behind, and those put beside the one they follow this tick.
    let mut far: Vec<(ObjectId, Option<Instant>)> = Vec::new();
    let mut catch_ups: Vec<(ObjectId, Vec3A, f32)> = Vec::new();
    let mut fighting = Vec::new();
    // Party NPCs: their kits' actions (actor, action, target), their states after this tick and their lines.
    let mut kit_actions: Vec<(ObjectId, u32, ObjectId)> = Vec::new();
    let mut npc_states: Vec<(ObjectId, party_npc::MemberState)> = Vec::new();
    let mut lines: Vec<(ObjectId, u32)> = Vec::new();
    // Enemies' area attacks being cast: everyone in one gets out of it (`dodge.rs`.)
    let dangers: Vec<Danger> = dodge::dangers(instance, &mut game_data.lock(), now);
    // What lies on the ground (`dodge::Hazard`: among the dangers too, so whoever is in one leaves): no spot of the
    // fight's is in one, and no walk goes through one.
    let hazards: Vec<dodge::Hazard> = dodge::hazards(instance, now);
    let floor = instance.brink;
    // A player who has left where they came in: their bots keep to the formation from then on.
    if let Some(came_in) = instance.came_in_at.get(&leader).copied()
        && instance.find_actor(leader).is_none_or(|actor| {
            let at = actor.position().0;
            Vec3A::new(at.x - came_in.x, 0.0, at.z - came_in.z).length() > SPOT_MOVED
        })
    {
        instance.came_in_at.remove(&leader);
    }
    let entrance_spots_taken = instance.entrance_spots_taken.clone();
    let came_in_at = instance.came_in_at.clone();
    // A boss room's floor while its boss is fought: no spot off it counts (`dodge::arena`.)
    let arena = dodge::arena(instance);
    let mut dodges: Vec<(ObjectId, Option<dodge::Dodge>)> = Vec::new();
    // Each member's role and its place among those of that role, for the spots the duty's director authored
    // (`director:party_spots`, `director:party_positions`: retail's Duty Support members', `dodge::authored_spot`.)
    let authoring = !instance.party_spots.is_empty() || instance.party_cue.is_some();
    let mut roles: HashMap<ObjectId, (&'static str, usize)> = HashMap::new();
    if authoring {
        let mut ids: Vec<ObjectId> = bots.iter().map(|(id, _)| *id).collect();
        ids.sort_by_key(|id| id.0);
        let mut counts: HashMap<&'static str, usize> = HashMap::new();
        for id in ids {
            let Some(actor) = instance.find_actor(id) else {
                continue;
            };
            let classjob = actor.get_common_spawn().classjob_id;
            let role = game_data
                .lock()
                .classjob_role(classjob)
                .map(|(role, _, _)| party_npc::role_name(role))
                .unwrap_or_default();
            let nth = counts.entry(role).or_default();
            roles.insert(id, (role, *nth));
            *nth += 1;
        }
    }
    // A cue for everyone (`PartyCue::everyone`): each of its places gets a bot that's standing, whatever the
    // roles among them (`dodge::cover_spots`.)
    let covering: HashMap<ObjectId, glam::Vec2> = instance
        .party_cue
        .as_ref()
        .filter(|cue| cue.everyone && cue.until > now)
        .map(|cue| {
            let mut standing: Vec<(ObjectId, &str, usize)> = roles
                .iter()
                .filter(|(id, _)| {
                    instance
                        .find_actor(**id)
                        .is_some_and(|actor| actor.get_common_spawn().health_points > 0)
                })
                .map(|(id, (role, nth))| (*id, *role, *nth))
                .collect();
            standing.sort_by_key(|(id, _, _)| id.0);
            dodge::cover_spots(&cue.spots, &standing)
        })
        .unwrap_or_default();
    // The party where it stands (for bracing: who an attack catches, and who's most hurt.)
    let allies: Vec<(ObjectId, Vec3A, f32)> = members
        .iter()
        .filter_map(|id| instance.find_actor(*id).map(|actor| (*id, actor)))
        .filter(|(_, actor)| actor.get_common_spawn().health_points > 0)
        .map(|(id, actor)| (id, actor.position().0, health_percent(actor)))
        .collect();
    // Braces used this tick: (member, the attack it's for, the action, its recast.)
    let mut braces: Vec<(ObjectId, Instant, u32, f32)> = Vec::new();
    let collision = instance.collision.clone();
    let navmesh = &instance.navmesh;
    for (bot_id, bot) in &bots {
        // Being thrown by a knockback (`action::knock_back_npc`): it does nothing until it lands.
        if instance
            .busy_npcs
            .get(bot_id)
            .is_some_and(|until| *until > now)
        {
            continue;
        }
        let Some(NetworkedActor::Npc {
            spawn,
            last_position,
            state,
            enmity,
            navmesh_target,
            navmesh_path,
            navmesh_path_lerp,
            timeline,
            placement,
            cast,
            status_effects,
            ..
        }) = instance.actors.get_mut(bot_id)
        else {
            continue;
        };
        if spawn.common.health_points == 0 || *state == NpcState::Dead {
            continue;
        }
        // Stunned, asleep or gaoled (the Navel's Granite Gaol): it does nothing until that's over, as retail's gaoled
        // Duty Support members (`modifiers::is_incapacitated`.) Just raised, it moves as ever but uses no action
        // until its protection ends (`npc_use_action` won't: `modifiers::holds_actions`.)
        if modifiers::is_incapacitated(status_effects) {
            continue;
        }
        let follow = follows(*bot_id);
        let casting = cast.is_some_and(|cast| cast.until > now);
        // Casting, or just raised (it moves, but uses no action until its protection ends: Bob, 2026-11-10,
        // `modifiers::holds_actions`): it chooses no action this tick.
        // Or it has to get out from in front of the boss first, unless one of the party is about to fall.
        let busy = casting
            || modifiers::holds_actions(status_effects)
            || (leaves_the_front(&instance.in_the_front, *bot_id, now)
                && hurt.is_none_or(|(_, percent)| percent >= HEALS_ANYWAY));

        // An enemy's area attack over it: out of it, after a moment (retail's Duty Support members, `dodge.rs`), to
        // the nearest spot out of every one being cast, as near its target (or the player) as that allows; it waits
        // there, still acting if what it's after is in reach, until a moment after the last has gone off. With
        // nowhere out of all of them, out of the ones going off soonest (waiting where it is if it's already out of
        // those), and on to the next once they have; never off a boss room's floor.
        let here = spawn.common.position.0;
        // A circle that follows it (`Danger::follows`) it can't get out of: it keeps out of the others' (Prototype
        // Laser Beta's, one on each of the party: they spread out), and theirs keep out of its.
        let theirs: Vec<Danger> = dangers
            .iter()
            .filter(|danger| {
                danger.follows != Some(*bot_id)
                    && !danger.stack
                    && !arena.is_some_and(|arena| braces_for(danger, &arena))
            })
            .copied()
            .collect();
        // The waves of them it tries to be out of, all first, then the soonest ones (`dodge::in_turn`.)
        let in_turn = dodge::in_turn(&theirs);
        // In front of a boss another holds: no place to fight from, nor to wait in.
        let in_front = |point: Vec3A, clear: f32| {
            fronts
                .iter()
                .any(|front| front.holds(point, clear) && front.holder != *bot_id)
        };
        let threats: Vec<&Danger> = theirs
            .iter()
            .filter(|danger| danger.catches(here, DODGE_MARGIN))
            .collect();
        let mut dodge = bot.dodge;
        // Where its duty's director has it go (`dodge::authored_spot`), whether the cast would catch it or not, if
        // a path there along the navmesh reaches it; else it dodges by the shapes, as before.
        // Duty Support's members only: a Player NPC gets out of what's being cast by its shape, as a player does, and
        // fights on from there (retail's Duty Finder players kept on the Stone Vigil's second boss through its
        // whirlwinds, stepping out of their lanes, where the Duty Support members went to their set spots: Bob's
        // Chronofoil captures 341808b0 and 1cefedf4; his bundle 20261110-182408: "party bots normally wouldn't dodge but
        // player bots should".)
        // Where the director has sent this one member (`director:member_position`: baiting an attack away from the
        // rest), any bot, before its role's spot; not while the spot is in something being cast or lying there.
        let sent = instance
            .member_cues
            .get(bot_id)
            .filter(|cue| cue.until > now)
            .and_then(|cue| {
                let to = Vec3A::new(cue.at.x, here.y, cue.at.y);
                if dangers
                    .iter()
                    .any(|danger| !danger.stack && danger.catches(to, DODGE_MARGIN))
                {
                    return None;
                }
                let flat = |a: Vec3A, b: Vec3A| Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length();
                if flat(here, to) <= AT_SPOT {
                    return Some((None, cue.until, dodge::AUTHORED_REACTION_SECONDS));
                }
                let path = dodge_way(navmesh, collision.as_deref(), here, to)?;
                Some((
                    Some(path.last().copied()?),
                    cue.until,
                    dodge::AUTHORED_REACTION_SECONDS,
                ))
            });
        // A Player NPC (the Duty Finder's) takes a cue the director gives everyone (`PartyCue::everyone`:
        // Thornmarch (Hard)'s towers, which no shape tells it to stand in), never a Duty Support member's spots.
        let duty_support = bot.party_npc.is_some();
        let cue = dodge::PartyCue::for_bot(instance.party_cue.as_ref(), duty_support);
        // (And either goes where a cast of the whole floor hurts least: `dodge::spots_for`.)
        let duty_spots = dodge::spots_for(&instance.party_spots, duty_support);
        let authored = sent.or_else(|| {
            let (role, nth) = roles.get(bot_id)?;
            if !duty_support && cue.is_none() && duty_spots.is_empty() {
                return None;
            }
            // Sent to a place nobody's role covers (`covering`): that spot as its role's.
            let own = cue
                .zip(covering.get(bot_id))
                .filter(|(cue, at)| cue.spots.for_role(role, *nth) != Some(**at))
                .map(|(cue, at)| dodge::PartyCue {
                    spots: dodge::RoleSpots(vec![(role.to_string(), *at)]),
                    ..cue.clone()
                });
            let (cue, nth) = match own.as_ref() {
                Some(own) => (Some(own), &0),
                None => (cue, nth),
            };
            let (at, until, react) =
                dodge::authored_spot(&duty_spots, cue, &dangers, role, *nth, now)?;
            let flat = |a: Vec3A, b: Vec3A| Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length();
            let to = Vec3A::new(at.x, here.y, at.y);
            if flat(here, to) <= AT_SPOT {
                return Some((None, until, react));
            }
            let path = dodge_way(navmesh, collision.as_deref(), here, to)?;
            let end = path.last().copied()?;
            Some((Some(end), until, react))
        });
        // A stack (`Danger::stack`: Augmented Shatter, split among those it hits) on one of the rest: in with them, as
        // retail's party did, so each takes a share (Bob's mark of 2026-11-26: "bots don't run to target of augmented
        // shatter ... that means more damage for everyone"). Its own target stays where it is; the rest go where the
        // target is now (it follows them), and hold once they're well inside it.
        let stack = if authored.is_none() {
            stack_spot(&dangers, *bot_id, here).and_then(|(to, until)| match to {
                // (Not in what lies on the ground: its target leaves that first, and the rest stand at its edge.)
                None => (!hazards
                    .iter()
                    .any(|hazard| hazard.holds(here, DODGE_MARGIN)))
                .then_some((None, until)),
                Some(to) => {
                    let to = dodge::keep_out(to, here, &hazards);
                    let path = dodge_way(navmesh, collision.as_deref(), here, to)?;
                    Some((Some(path.last().copied()?), until))
                }
            })
        } else {
            None
        };
        // A knockback it can't get out of on the boss room's floor (`braces_for`): where the throw keeps it on the
        // floor, nearer its caster, as retail's party went in to the Praetorium's second boss for his Augmented
        // Suffering (Bob's mark of 2026-11-26: the bots were thrown into the ring.)
        let braced = if authored.is_none() && stack.is_none() {
            arena
                .and_then(|arena| braced_spot(&dangers, &arena, here))
                .and_then(|(to, until)| match to {
                    None => Some((None, until)),
                    Some(to) => {
                        let path = dodge_way(navmesh, collision.as_deref(), here, to)?;
                        Some((Some(path.last().copied()?), until))
                    }
                })
        } else {
            None
        };
        if let Some((to, until, react)) = authored {
            let entry = dodge.get_or_insert(dodge::Dodge {
                to: None,
                set_off: dodge::authored_set_off(now, react, fastrand::f32()),
                until,
                holding: false,
            });
            entry.until = entry.until.max(until);
            // Already there: it holds where it stands.
            if to.is_some() || entry.to.is_none() {
                entry.to = to;
            }
        } else if let Some((to, until)) = stack.or(braced) {
            let entry = dodge.get_or_insert(dodge::Dodge {
                to: None,
                set_off: dodge::authored_set_off(now, STACK_REACTION, fastrand::f32()),
                until,
                holding: false,
            });
            entry.until = entry.until.max(until);
            entry.to = to;
        } else if !threats.is_empty() {
            let until = threats
                .iter()
                .map(|danger| danger.until)
                .max()
                .unwrap_or(now);
            let rather = match navmesh_target {
                Some(NpcTarget::Actor(target)) => engaged
                    .iter()
                    .find(|enemy| enemy.id == *target)
                    .map(|enemy| enemy.position),
                _ => None,
            }
            .or_else(|| where_is.get(&leader).map(|(position, _)| *position))
            .unwrap_or(here);
            // Only somewhere on the map: on the navmesh, with a path there along it (Bob, 2026-10-24); without a
            // navmesh nowhere is known to be, and it braces instead (below.)
            let walkable = |point: Vec3A| {
                navmesh.is_available()
                    && navmesh.ground_under(point).is_some()
                    && arena.is_none_or(|arena| arena.holds(point))
            };
            let reachable =
                |to: Vec3A| dodge_way(navmesh, collision.as_deref(), here, to).is_some();
            // The most waves it can be out of: where it stands, the spot it was going to, or a new one.
            let choice = dodge::choose(
                here,
                rather,
                &in_turn,
                dodge.and_then(|dodge| dodge.to),
                walkable,
                |spots| {
                    // Not in front of the boss, if there's time to get anywhere else.
                    let soonest = threats.iter().map(|danger| danger.until).min();
                    let in_time = |to: Vec3A| {
                        soonest.is_none_or(|until| {
                            let left = until.saturating_duration_since(now).as_secs_f32();
                            here.distance(to) <= NPC_RUN_SPEED * (left - DODGE_IN_TIME)
                        })
                    };
                    let aside = spots
                        .iter()
                        .copied()
                        .filter(|to| !in_front(*to, placement::FRONT_TAKES) && in_time(*to))
                        .take(DODGE_PATHS_TRIED)
                        .find(|to| reachable(*to));
                    aside.or_else(|| {
                        spots
                            .into_iter()
                            .take(DODGE_PATHS_TRIED)
                            .find(|to| reachable(*to))
                    })
                },
            );
            let (spot, waiting) = match choice {
                dodge::Choice::Go(to) => (Some(to), false),
                dodge::Choice::Wait => (None, true),
                dodge::Choice::Nowhere => (None, false),
            };
            if spot.is_none() && !waiting && bot.braced_for.is_none_or(|braced| braced < until) {
                // Nowhere to go: it stays and shields what it can (`dodge::choose_brace`.)
                let caught: Vec<&(ObjectId, Vec3A, f32)> = allies
                    .iter()
                    .filter(|(_, position, _)| {
                        threats.iter().any(|danger| danger.catches(*position, 0.0))
                    })
                    .collect();
                let classjob = spawn.common.classjob_id;
                let level = spawn.common.level;
                let ready: Vec<(u32, dodge::Brace, f32)> = game_data
                    .lock()
                    .brace_actions(classjob, level)
                    .into_iter()
                    .filter(|(id, ..)| bot.brace_ready.get(id).is_none_or(|at| *at <= now))
                    .collect();
                let kinds: Vec<(u32, dodge::Brace)> =
                    ready.iter().map(|(id, brace, _)| (*id, *brace)).collect();
                if !busy
                    && let Some((action, brace)) = dodge::choose_brace(&kinds, caught.len(), true)
                {
                    let caster = threats
                        .iter()
                        .min_by_key(|danger| danger.until)
                        .map(|danger| danger.caster_id);
                    let target = match brace {
                        dodge::Brace::OnCaster => caster,
                        dodge::Brace::OnAlly => caught
                            .iter()
                            .min_by(|a, b| a.2.total_cmp(&b.2))
                            .map(|(id, ..)| *id),
                        dodge::Brace::AroundSelf | dodge::Brace::OnSelf => Some(*bot_id),
                    };
                    let recast = ready
                        .iter()
                        .find(|(id, ..)| *id == action)
                        .map(|(.., recast)| *recast)
                        .unwrap_or(0.0);
                    if let Some(target) = target {
                        kit_actions.push((*bot_id, action, target));
                        braces.push((*bot_id, until, action, recast));
                    }
                }
            }
            let distance = spot.map(|to| here.distance(to)).unwrap_or(0.0);
            let entry = dodge.get_or_insert(dodge::Dodge {
                to: None,
                set_off: dodge::set_off_at(now, until, distance, NPC_RUN_SPEED, fastrand::f32()),
                until,
                holding: false,
            });
            entry.until = entry.until.max(until);
            entry.to = spot;
        }
        // Out of all there is, for now: it doesn't wait for it to go off in front of the boss, whose cones have no cast, and
        // doesn't walk into it. In Bob's run of 2027-01-01 the party stood in the one gap the boulders left, with their
        // tank and before Titan, and his Rock and Mountain Buster took four at a time; and the off-tank, clear of a
        // Landslide, walked back across its line as it was cast, and was thrown off.
        let flat = |a: Vec3A, b: Vec3A| Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length();
        let going = dodge
            .and_then(|dodge| dodge.to)
            .is_some_and(|to| flat(here, to) > AT_SPOT && !in_front(to, placement::FRONT_KEEPS));
        if authored.is_none()
            && stack.is_none()
            && braced.is_none()
            && !engaged.is_empty()
            && !going
            && let Some(until) = theirs.iter().map(|danger| danger.until).max()
            && !theirs
                .iter()
                .any(|danger| danger.catches(here, DODGE_MARGIN))
        {
            let aside = in_front(here, placement::FRONT_KEEPS)
                .then(|| {
                    dodge::sidestep(here, &theirs, |point| {
                        !in_front(point, placement::FRONT_TAKES)
                            && navmesh.is_available()
                            && navmesh.ground_under(point).is_some()
                            && arena.is_none_or(|arena| arena.holds(point))
                    })
                })
                .flatten();
            // (Its way, or to its spot if it hasn't set off.)
            let way: Vec<Vec3A> = if navmesh_path.is_empty() {
                bot.boss_spot
                    .filter(|spot| flat(here, *spot) > placement::SPOT_TOLERANCE)
                    .into_iter()
                    .collect()
            } else {
                navmesh_path.iter().copied().collect()
            };
            let ahead = || {
                let mut from = here;
                dodge::next_steps(here, way, WALK_AHEAD)
                    .into_iter()
                    .any(|to| dodge::walks_into(&theirs, std::mem::replace(&mut from, to), to))
            };
            if aside.is_some() {
                let entry = dodge.get_or_insert(dodge::Dodge {
                    to: None,
                    set_off: now,
                    until,
                    holding: false,
                });
                entry.until = entry.until.max(until);
                entry.to = aside;
            } else if dodge.is_none_or(|dodge| dodge.to.is_none() && now >= dodge.until) && ahead()
            {
                // It waits only till its way is clear: it's asked again each time.
                dodge = Some(dodge::Dodge {
                    to: None,
                    set_off: now,
                    until: now,
                    holding: false,
                });
            }
        }
        let mut dodging = false;
        if let Some(current) = dodge {
            if threats.is_empty()
                && authored.is_none()
                && stack.is_none()
                && braced.is_none()
                && now >= current.until + dodge::LINGER
            {
                // Over: back to fighting, from where it stands.
                dodge = None;
                navmesh_path.clear();
                *navmesh_path_lerp = 0.0;
                *last_position = None;
            } else if now >= current.set_off {
                dodging = true;
                let flat = |a: Vec3A, b: Vec3A| Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length();
                if let Some(to) = current.to
                    && flat(here, to) > AT_SPOT
                {
                    // Running there (a player would let a cast go, or slide it.)
                    let mut path = bot.path.clone();
                    let mut reaimed = bot.reaimed;
                    if path.back().is_none_or(|end| flat(*end, to) > AT_SPOT) {
                        // Along the navmesh only, never straight off it (Bob, 2026-10-24), nor through a wall the
                        // director has up (`dodge_way`); with no way there now, it stays.
                        path = round_hazards(
                            navmesh,
                            arena.as_ref(),
                            &hazards,
                            here,
                            dodge_way(navmesh, collision.as_deref(), here, to).unwrap_or_default(),
                        )
                        .into();
                        reaimed = now;
                    }
                    let walled_for = bot
                        .walled_since
                        .map(|since| now.duration_since(since))
                        .unwrap_or_default();
                    let (moved, blocked) =
                        run_along(navmesh, collision.as_deref(), here, &mut path, walled_for);
                    walled.push((*bot_id, blocked.then(|| bot.walled_since.unwrap_or(now))));
                    let moved = moved.map(|(at, facing)| {
                        (
                            on_the_players_ground(collision.as_deref(), &trail, at),
                            facing,
                        )
                    });
                    if let Some((at, facing)) = moved {
                        spawn.common.position = Position(at);
                        spawn.common.rotation = facing;
                    }
                    walks.push((*bot_id, path, moved, reaimed));
                    dodges.push((
                        *bot_id,
                        Some(dodge::Dodge {
                            holding: false,
                            ..current
                        }),
                    ));
                    continue;
                }
                // Out of it (or nowhere better to be): it stays put and keeps acting below.
                walks.push((*bot_id, Default::default(), None, bot.reaimed));
                dodge = Some(dodge::Dodge {
                    holding: true,
                    ..current
                });
            }
        }
        dodges.push((*bot_id, dodge));
        // Out of combat it walks itself (below), so it stands still here while it casts (a Raise.)
        if casting && engaged.is_empty() {
            walks.push((*bot_id, bot.path.clone(), None, bot.reaimed));
            continue;
        }

        // Nothing to hit, but the fight isn't over (`fight_unseen`): a healer heals as in it. Bob's run of The
        // Whorleater (Hard) on 2026-12-12 (server capture zone-1797067401): with the head and the tail both under
        // from 164.5 s to 185.6 s the healer's last heal was at 166.0 s, Bob went from 2790 of 3721 to 941 through
        // Grand Fall and the Tidal Wave with no heal in 19.7 s, and the Body Slam's 1371 as he came up felled him: a
        // wipe. Retail's healers healed through all seven of those in the three captures.
        if let Some((heal, patient, area)) = heals_between(
            fight_unseen && bot.role == BotRole::Healer && now >= bot.next_heal && !busy,
            area_heal_due(bot.area_heals, bot.next_area_heal, &healths, bot.heal_below),
            bot.heal_action,
            hurt.filter(|(_, percent)| *percent < bot.heal_below)
                .map(|(patient, _)| patient),
        ) {
            if area {
                area_heals_used.push(*bot_id);
            }
            heals.push((*bot_id, heal, patient.unwrap_or(*bot_id)));
            continue;
        }

        if engaged.is_empty() {
            if let Some(state) = &bot.party_npc {
                let mut state = state.clone();
                state.out_of_combat(now);
                npc_states.push((*bot_id, state));
            }
            // Out of combat: its spot in the diamond around the player.
            boss_spots.push((*bot_id, None));
            enmity.clear();
            if *state != NpcState::Follow {
                *state = NpcState::Follow;
                navmesh_path.clear();
                *navmesh_path_lerp = 0.0;
            }
            spawn.common.target_id = ObjectTypeId::default();
            *placement = Placement::default();
            let Some((anchor, _)) = where_is.get(&leader).copied() else {
                continue;
            };
            let facing = formation_facing.unwrap_or_default();
            let (ahead, side) = spots.get(bot_id).copied().unwrap_or((-2.0, 0.0));
            let here = spawn.common.position.0;
            let place =
                brink::on_the_floor(floor.as_ref(), spot_around(anchor, facing, ahead, side));
            let flat = |a: Vec3A, b: Vec3A| Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length();
            // On its spot by the duty's entrance till the player leaves theirs (`stand_at_the_entrance`.)
            let waits = entrance_spots_taken.contains_key(bot_id)
                && came_in_at
                    .get(&leader)
                    .is_some_and(|came_in| flat(anchor, *came_in) <= SPOT_MOVED);
            let spot = if waits {
                here
            } else {
                dodge::keep_out(place, here, &hazards)
            };
            // Out of combat the bot walks itself (`walking_itself`: NPCs' own walking leaves it alone), so nothing
            // else steers it: with both, it reached its spot and was pulled back along its old path, to and fro
            // every half second (Bob's 2026-10-21 bundle).
            *navmesh_target = None;
            navmesh_path.clear();
            *navmesh_path_lerp = 0.0;
            *last_position = None;
            let mut path = bot.path.clone();
            if flat(here, spot) <= AT_SPOT && path.is_empty() {
                walks.push((*bot_id, path, None, bot.reaimed));
                walled.push((*bot_id, None));
                far.push((*bot_id, None));
                continue;
            }
            // Too far behind to walk after them (a lift, a drop it won't take): beside them, after a moment.
            let far_since =
                (here.distance(anchor) > CATCH_UP_DISTANCE).then(|| bot.far_since.unwrap_or(now));
            if far_since.is_some_and(|since| now.duration_since(since) >= CATCH_UP_AFTER) {
                let to = match collision.as_deref() {
                    Some(collision) => collision.settle(spot),
                    None => instance.navmesh.ground_under(spot).unwrap_or(spot),
                };
                // On the player's floor: the spot's settled floor if it's near theirs, else where they stand.
                let to = if (to.y - anchor.y).abs() <= 2.0 {
                    to
                } else {
                    anchor
                };
                tracing::info!(
                    "Party bot {bot_id}: {:.0} yalms behind {leader} out of combat for {:.1} s; put beside them at {to}",
                    here.distance(anchor),
                    now.duration_since(far_since.unwrap_or(now)).as_secs_f32()
                );
                spawn.common.position = Position(to);
                spawn.common.rotation = facing;
                catch_ups.push((*bot_id, to, facing));
                walks.push((*bot_id, Default::default(), None, now));
                walled.push((*bot_id, None));
                far.push((*bot_id, None));
                continue;
            }
            far.push((*bot_id, far_since));
            // Its path, re-aimed at where its spot is now (from where it stands) at most every `REAIM_EVERY`, and
            // only when the spot has moved off the path's end.
            let drifted = path.back().is_none_or(|end| flat(*end, spot) > SPOT_MOVED);
            let due = path.is_empty() || now.duration_since(bot.reaimed) >= REAIM_EVERY;
            let mut reaimed = bot.reaimed;
            let held_up = bot
                .walled_since
                .is_some_and(|since| now.duration_since(since) >= WALL_PATIENCE);
            if (drifted && due) || held_up {
                path = instance_navmesh_path(navmesh, here, spot).into();
                let reaches = path.back().is_some_and(|end| flat(*end, spot) <= AT_SPOT);
                // Held up, or no way there on the navmesh: after the player, the way they walked.
                match (held_up || !reaches)
                    .then(|| along_the_trail(&trail, here, spot))
                    .flatten()
                {
                    Some(steps) => path = steps,
                    None => {
                        if !reaches {
                            path.push_back(spot); // straight on where the navmesh stops
                        }
                    }
                }
                reaimed = now;
            }
            // A tick's run along it.
            let mut at = here;
            let mut left = NPC_RUN_SPEED * BEHAVIOR_TICK_SECONDS;
            while left > 0.0
                && let Some(next) = path.front().copied()
            {
                let distance = at.distance(next);
                if distance <= left {
                    at = next;
                    left -= distance;
                    path.pop_front();
                } else {
                    at += (next - at) * (left / distance);
                    left = 0.0;
                }
            }
            let facing = f32::atan2(at.x - here.x, at.z - here.z);
            // On the floor, as a player walks (a straight stretch where the navmesh stops went through slopes,
            // through the air off a ledge, and up cliffs: Bob's Copperbell Mines bundle of 2026-10-26.)
            let walled_for = bot
                .walled_since
                .map(|since| now.duration_since(since))
                .unwrap_or_default();
            // Where the player walked, the client had no wall: on through what the zone's collision has there (a
            // gimmick the director put up still stops it.)
            let walled_for = if trail.iter().any(|step| flat(*step, here) <= TRODDEN_WITHIN) {
                walled_for.max(WALL_PATIENCE)
            } else {
                walled_for
            };
            let blocked;
            (at, blocked) = walk_like_a_player(
                &instance.navmesh,
                collision.as_deref(),
                here,
                at,
                walled_for,
            );
            if !blocked
                && bot
                    .walled_since
                    .is_some_and(|since| now.duration_since(since) >= WALL_PATIENCE)
            {
                tracing::info!(
                    "Party bot {bot_id}: the zone's collision held it up at {here} on its way to {spot} for {:.1} s; on along the navmesh",
                    walled_for.as_secs_f32()
                );
            }
            walled.push((*bot_id, blocked.then(|| bot.walled_since.unwrap_or(now))));
            let at = on_the_players_ground(collision.as_deref(), &trail, at);
            if flat(at, here) >= 0.05 {
                spawn.common.position = Position(at);
                spawn.common.rotation = facing;
                walks.push((*bot_id, path, Some((at, facing)), reaimed));
            } else {
                walks.push((*bot_id, path, None, reaimed));
            }
            continue;
        }
        if bot.walking_itself && !dodging {
            fighting.push(*bot_id);
        }

        // Whom it sees from where it stands (`npc_behavior::in_sight`): it acts on no one else, as a player can't.
        let sees = |position: Vec3A| {
            crate::server::npc_behavior::in_sight(
                collision.as_deref(),
                spawn.common.position.0,
                position,
            )
        };
        let sees_actor = |id: ObjectId| {
            where_is
                .get(&id)
                .map(|(position, _)| *position)
                .or_else(|| {
                    engaged
                        .iter()
                        .find(|enemy| enemy.id == id)
                        .map(|enemy| enemy.position)
                })
                .is_none_or(sees)
        };

        // The healer heals first: everyone round it when enough of them are hurt, if it has heals for that.
        if bot.role == BotRole::Healer
            && let Some(heal) =
                area_heal_due(bot.area_heals, bot.next_area_heal, &healths, bot.heal_below)
            && now >= bot.next_heal
            && !busy
        {
            area_heals_used.push(*bot_id);
            heals.push((*bot_id, heal, *bot_id));
            continue;
        }
        if bot.role == BotRole::Healer
            && let (Some(heal), Some((patient, _))) = (
                bot.heal_action,
                hurt.filter(|(_, percent)| *percent < bot.heal_below),
            )
            && now >= bot.next_heal
            && !busy
            && sees_actor(patient)
        {
            heals.push((*bot_id, heal, patient));
            continue;
        }
        // Nobody below its line: Esuna on the first of the party with something it takes off, one healer each.
        if bot.role == BotRole::Healer
            && now >= bot.next_heal
            && !busy
            && spawn.common.level >= ESUNA_LEVEL
            && let Some(patient) = afflicted
                .iter()
                .copied()
                .find(|id| !cleansing.contains(id) && sees_actor(*id))
        {
            cleansing.push(patient);
            heals.push((*bot_id, ESUNA, patient));
            continue;
        }

        let current = match navmesh_target {
            Some(NpcTarget::Actor(target)) if *state == NpcState::Hate => Some(*target),
            _ => None,
        };
        let target = match bot.role {
            BotRole::Tank => {
                // Each enemy after someone else is answered after a player tank's reaction time (`TANK_REACTIONS`):
                // the tank goes for it and takes it (`provokes`), the nearest due first; otherwise it keeps on what
                // it's fighting.
                let position = spawn.common.position.0;
                // One whose auto-attacks the director holds (the Praetorium's four: they only cast, on whom they
                // choose) is nobody's to take from anyone: no provoking it.
                // Nor one another tank holds: two tank bots took Leviathan's head from each other every 1.5 s, his
                // target switching back and forth 18 times in 40 s (Bob's run of 2026-12-10, The Whorleater (Hard));
                // retail's off-tanks stayed at 4 to 7 % of the top and took the tail and the adds (Bob's captures
                // 1890bb0c: the Paladin on the head, the Warrior on the tail and the wavespines.)
                let loose: Vec<&Engaged> = engaged
                    .iter()
                    .filter(|enemy| {
                        enemy.after != Some(*bot_id)
                            // (Nor one whose target its director has fixed: `Instance::fixed_targets`.)
                            && !instance.fixed_targets.contains_key(&enemy.id)
                            && !instance.attacks_held.contains(&enemy.id)
                            && !held_by_another_tank(enemy.after, *bot_id, &tanks)
                    })
                    .collect();
                // An enemy that's turned on someone else is one to pull again, from range if it's far.
                for enemy in &loose {
                    repulls.push((*bot_id, enemy.id));
                }
                let mut answers = bot.answers.clone();
                answers.retain(|enemy, _| loose.iter().any(|loose| loose.id == *enemy));
                for enemy in &loose {
                    answers.entry(enemy.id).or_insert_with(|| {
                        let delay = TANK_REACTIONS[fastrand::usize(..TANK_REACTIONS.len())]
                            * TANK_REACTION_SCALE;
                        now + Duration::from_secs_f32(delay)
                    });
                }
                let due = loose
                    .iter()
                    .filter(|enemy| answers.get(&enemy.id).is_some_and(|at| *at <= now))
                    .min_by(|a, b| {
                        a.position
                            .distance(position)
                            .total_cmp(&b.position.distance(position))
                    })
                    .map(|enemy| enemy.id);
                if let Some(due) = due
                    && !busy
                {
                    provokes.push((*bot_id, due));
                    answers.remove(&due);
                }
                // With nothing after it, it goes for what the director says first (`Instance::party_focus`), with
                // the rest; with something after it, it keeps that (the Praetorium's Death Claw was focused while the
                // tank held the boss.) In Bob's run of 2026-11-27 the tank fought one of the four, the rest another.
                let holding = engaged.iter().any(|enemy| {
                    enemy.after == Some(*bot_id) && !instance.attacks_held.contains(&enemy.id)
                });
                // (Something to hold of its own first: an enemy another tank holds only with nothing else.)
                let own = |id: &ObjectId| {
                    engaged.iter().any(|enemy| {
                        enemy.id == *id && !held_by_another_tank(enemy.after, *bot_id, &tanks)
                    })
                };
                let target = due
                    .or_else(|| {
                        (!holding)
                            .then(|| focused(&engaged, &instance.party_focus))
                            .flatten()
                            .filter(own)
                    })
                    .or(current.filter(|id| is_engaged(*id) && own(id)))
                    .or_else(|| {
                        engaged
                            .iter()
                            .find(|enemy| !held_by_another_tank(enemy.after, *bot_id, &tanks))
                            .map(|enemy| enemy.id)
                    })
                    .or(current.filter(|id| is_engaged(*id)))
                    .or_else(|| engaged.first().map(|enemy| enemy.id));

                // Its GCD: the ranged pull on a fresh enemy out of reach, else the area combo with enough close.
                if let Some(target) = target
                    && now >= bot.next_special
                    && !busy
                {
                    let distance = engaged
                        .iter()
                        .find(|enemy| enemy.id == target)
                        .map(|enemy| enemy.position.distance(position))
                        .unwrap_or(0.0);
                    // (Its stance keeps on it only what no other tank holds.)
                    let close: Vec<ObjectId> = engaged
                        .iter()
                        .filter(|enemy| enemy.position.distance(position) <= TANK_AOE_REACH)
                        .filter(|enemy| !held_by_another_tank(enemy.after, *bot_id, &tanks))
                        .map(|enemy| enemy.id)
                        .collect();
                    if let Some(pull) = bot.pull_action
                        && !bot.pulled.contains(&target)
                        && (TANK_PULL_FROM..=TANK_PULL_RANGE).contains(&distance)
                        && sees_actor(target)
                    {
                        specials.push((*bot_id, pull, target, Vec::new()));
                    } else if let Some(aoe) = bot.aoe_action
                        && close.len() >= TANK_AOE_ENEMIES
                    {
                        specials.push((*bot_id, aoe, target, close));
                    }
                }
                tank_answers.push((*bot_id, answers));
                target
            }
            BotRole::Dps | BotRole::Healer => {
                // A damage dealer goes for what the director says first (`Instance::party_focus`: the Praetorium's
                // Death Claw), then what the tank (or the player) is attacking.
                let focus = (bot.role == BotRole::Dps)
                    .then(|| focused(&engaged, &instance.party_focus))
                    .flatten();
                let tank_target =
                    tank.and_then(|tank| tank_target(&engaged, tank, &bots, leader_target));
                let chosen = focus
                    .or(tank_target)
                    .or(leader_target.filter(|id| is_engaged(*id)))
                    .or(current.filter(|id| is_engaged(*id)))
                    .or_else(|| engaged.first().map(|enemy| enemy.id));
                // Not one that turns its attacks back on it while another doesn't (`reflect.rs`: Leviathan's head
                // turns back shots, his tail spells; The Scrub's guide: "the magic DPS can only attack the head. The
                // ranged DPS can only attack the tail").
                chosen
                    .map(|chosen| away_from_reflection(&engaged, chosen, spawn.common.classjob_id))
            }
        };
        let Some(target) = target else {
            continue;
        };

        enmity.clear();
        enmity.insert(target, 1);
        // Its fighting distance is from its target's edge, not its middle: against Ifrit (hitbox 3.5) retail's Duty
        // Support members fought from 6.5 (the Marauder, 3.0 in Sastasha), 7.6 (the Lancer, 3.4) and 13-15 yalms (the
        // Thaumaturge, 8.1) of his middle (Bob's capture b8432613, the Bowl of Embers); Kawari's stood inside him.
        let target_hitbox = engaged
            .iter()
            .find(|enemy| enemy.id == target)
            .map(|enemy| enemy.hitbox)
            .unwrap_or(0.0);
        timeline.attack_range = bot.attack_range + target_hitbox;
        // A boss fight: a spot of its own round what it fights, off its sides (ranged and healers) or round its back
        // (melee), kept while that's in reach from there and hasn't gone too far off, whoever else moves; a new one
        // when it isn't. It no longer keeps near the one it follows until the fight's over (Bob, 2026-11-10: "have
        // the NPCs act more freely rather than snapping onto the leader until after the death of the boss, have them
        // stand in their spots, and move accordingly as needed to stay close to where they need to be".)
        let off_tank = bot.role == BotRole::Tank
            && engaged.iter().any(|enemy| {
                enemy.id == target && held_by_another_tank(enemy.after, *bot_id, &tanks)
            });
        let spot = if boss_fight && (bot.role != BotRole::Tank || off_tank) {
            engaged
                .iter()
                .find(|enemy| enemy.id == target)
                .and_then(|enemy| {
                    let (angles, beyond) = match boss_spot_kind(bot) {
                        _ if off_tank => (&BOSS_ANGLES_OFF_TANK, MELEE_BEHIND),
                        BOSS_KIND_HEALER => (&BOSS_ANGLES_HEALER, BOSS_SPOT_RANGED),
                        BOSS_KIND_RANGED => (&BOSS_ANGLES_RANGED, BOSS_SPOT_RANGED),
                        _ => (&BOSS_ANGLES_MELEE, MELEE_BEHIND),
                    };
                    // Round from whoever holds it, not from where it's turned this moment.
                    let facing = fronts
                        .iter()
                        .find(|front| front.at == enemy.position)
                        .map_or(enemy.rotation, |front| front.way);
                    let reach = bot.attack_range + enemy.hitbox;
                    // (Nor in what lies on the ground: `dodge::Hazard`.)
                    let walkable = |point: Vec3A| {
                        (!navmesh.is_available()
                            || (navmesh.ground_under(point).is_some()
                                && arena.as_ref().is_none_or(|arena| arena.holds(point))))
                            && !hazards
                                .iter()
                                .any(|hazard| hazard.holds(point, dodge::HAZARD_CLEAR))
                    };
                    bot.boss_spot
                        .filter(|spot| {
                            placement::keeps_spot(
                                *spot,
                                enemy.position,
                                enemy.hitbox,
                                beyond + BOSS_SPOT_SLACK,
                                reach,
                            ) && walkable(*spot)
                                && !in_front(*spot, placement::FRONT_KEEPS)
                        })
                        .or_else(|| {
                            let slot = slots.get(bot_id).copied().unwrap_or(0);
                            let round = |allowed: &dyn Fn(Vec3A) -> bool| {
                                placement::boss_fight_spot(
                                    enemy.position,
                                    facing,
                                    enemy.hitbox,
                                    angles[slot % angles.len()],
                                    beyond,
                                    allowed,
                                )
                            };
                            round(&|point| {
                                walkable(point) && !in_front(point, placement::FRONT_TAKES)
                            })
                            .or_else(|| round(&walkable))
                        })
                })
        } else {
            None
        };
        boss_spots.push((*bot_id, spot));
        *placement = if bot.role == BotRole::Tank && !(off_tank && spot.is_some()) {
            // Across its target from the rest of the party, so cones and cleaves miss them; and with the player when
            // they've run on ahead (unless the player is the one it follows only because they're the tank.)
            // (In a boss fight the bots keep round it as it stands: only the players have to be out of the front.)
            let party: Vec<ObjectId> = members
                .iter()
                .copied()
                .filter(|id| id != bot_id && !(boss_fight && bots.iter().any(|(bot, _)| bot == id)))
                .collect();
            Placement {
                anchors: if leader_is_tank || boss_fight {
                    Vec::new()
                } else {
                    vec![leader]
                },
                within: TANK_KEEP_UP,
                opposite: Some((party, tank_spot_beyond(target_hitbox))),
                holds_its_side: boss_fight,
                ..Default::default()
            }
        } else if let Some(spot) = spot {
            Placement {
                hold: Some(spot),
                ..Default::default()
            }
        } else if bot.attack_range > MELEE_RANGE {
            Placement {
                anchors: vec![follow],
                within: RANGED_STAY_WITHIN,
                ..Default::default()
            }
        } else if let Some(tank) = tank.filter(|tank| tank != bot_id) {
            // A melee damage dealer fights from behind what the tank holds, out of its frontal cones: retail's Duty
            // Support Lancer was caught by Ifrit's Incinerate (a cone on the tank) only after the tank had fallen, where
            // Kawari's stood in front and took 15 of them (Bob's bundles of 2026-10-28.)
            Placement {
                behind: Some((tank, target_hitbox + MELEE_BEHIND)),
                ..Default::default()
            }
        } else {
            Placement::default()
        };

        // A party NPC fights with its own kit (`party_npc::Kit`), and talks now and then.
        if let Some(state) = &bot.party_npc {
            let mut state = state.clone();
            let here = spawn.common.position.0;
            let distance = engaged
                .iter()
                .find(|enemy| enemy.id == target)
                .map(|enemy| {
                    Vec3A::new(enemy.position.x - here.x, 0.0, enemy.position.z - here.z).length()
                })
                .unwrap_or(f32::INFINITY);
            let special = specials.iter().any(|(id, ..)| id == bot_id);
            if special {
                state.used_gcd(now);
            } else if !busy {
                let provoking = provokes
                    .iter()
                    .find(|(id, _)| id == bot_id)
                    .map(|(_, enemy)| *enemy);
                if let Some(enemy) = provoking
                    && sees_actor(enemy)
                    && let Some(provoke) = state.provoke(now)
                {
                    kit_actions.push((*bot_id, provoke, enemy));
                } else if let Some(defensive) = state.defensive(now, engaged.len()) {
                    kit_actions.push((*bot_id, defensive, *bot_id));
                } else if let Some((action, on_self)) = {
                    let in_sight = sees_actor(target);
                    state.choose(
                        now,
                        in_sight && distance <= bot.attack_range + target_hitbox + PARTY_NPC_REACH,
                        in_sight && distance <= TANK_PULL_RANGE,
                    )
                } {
                    kit_actions.push((*bot_id, action, if on_self { *bot_id } else { target }));
                }
            }
            if let Some(line) = state.chatter(now) {
                lines.push((*bot_id, line));
            }
            npc_states.push((*bot_id, state));
        }
    }

    for (bot_id, spot) in boss_spots {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.boss_spot = spot;
        }
    }
    for (bot_id, dodge) in dodges {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.dodge = dodge;
        }
    }
    for (bot_id, until, action, recast) in braces {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.braced_for = Some(until);
            bot.brace_ready
                .insert(action, now + Duration::from_secs_f32(recast.max(BOT_PACE)));
        }
    }
    for (bot_id, state) in npc_states {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.party_npc = Some(state);
        }
    }
    for (bot_id, action, target) in kit_actions {
        npc_use_action(network, game_data, instance, bot_id, action, target);
    }
    for (bot_id, line) in lines {
        party_npc::yell(network, instance, bot_id, line);
    }

    for (bot_id, since) in walled {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.walled_since = since;
        }
    }
    for (bot_id, since) in far {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.far_since = since;
        }
    }
    // Put there at once (ActorSetPos, as the director's `warp_bnpc`), with the warp-in effect a zoning player shows.
    for (bot_id, position, rotation) in catch_ups {
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorSetPos(
            kawari::ipc::zone::ActorSetPos {
                position: Position(position),
                rotation,
                ..Default::default()
            },
        ));
        let mut network = network.lock();
        network.send_to_instance(
            ObjectId::default(),
            instance,
            FromServer::PacketSegment(ipc, bot_id),
            DestinationNetwork::ZoneClients,
        );
        network.send_ac_in_range_inclusive_instance(
            instance,
            bot_id,
            ActorControlCategory::ZoneIn {
                warp_finish_anim: 1,
                raise_anim: 0,
                unk1: 0,
            },
        );
    }
    for (bot_id, path, moved, reaimed) in walks {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.path = path;
            bot.reaimed = reaimed;
            bot.walking_itself = true;
        }
        if let Some((position, rotation)) = moved {
            network.lock().send_in_range_instance(
                bot_id,
                instance,
                FromServer::ActorMove(
                    bot_id,
                    Position(position),
                    rotation,
                    MoveAnimationType::empty(),
                    MoveAnimationState::None,
                    JumpState::NoneOrFalling,
                    Some((NPC_RUN_SPEED * 10.0) as u8),
                ),
                DestinationNetwork::ZoneClients,
            );
        }
    }
    // Fighting: NPCs' own walking (chasing its target) takes over again.
    for bot_id in fighting {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.walking_itself = false;
            bot.path.clear();
        }
    }
    for (bot_id, answers) in tank_answers {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.answers = answers;
        }
    }
    for (bot_id, enemy) in repulls {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.pulled.remove(&enemy);
        }
    }
    for (bot_id, enemy) in provokes {
        if let Some(NetworkedActor::Npc { enmity, .. }) = instance.actors.get_mut(&enemy) {
            let top = enmity.values().copied().max().unwrap_or(0);
            let tank = enmity.entry(bot_id).or_insert(0);
            *tank = (*tank).max(top).saturating_add(PROVOKE_ENMITY);
        }
    }
    // Tanks' pulls and area attacks, on their GCD: the rotation is told, so it doesn't use another at once.
    for (bot_id, action, target, close) in specials {
        npc_use_action(network, game_data, instance, bot_id, action, target);
        let mechanics = game_data.lock().get_action_mechanics(action);
        if let Some(NetworkedActor::Npc {
            rotation_state,
            timeline,
            ..
        }) = instance.actors.get_mut(&bot_id)
            && let Some(rotation) = &timeline.rotation
        {
            rotation_state.record(rotation, action, target, now, mechanics);
        }
        // Its tank stance: each enemy its area attack reaches is kept on it.
        for enemy in &close {
            if let Some(NetworkedActor::Npc { enmity, .. }) = instance.actors.get_mut(enemy) {
                let top = enmity
                    .iter()
                    .filter(|(hated, _)| **hated != bot_id)
                    .map(|(_, amount)| *amount)
                    .max()
                    .unwrap_or(0);
                let tank = enmity.entry(bot_id).or_insert(0);
                *tank = (*tank).max(top.saturating_add(TANK_STANCE_ENMITY));
            }
        }
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.next_special = now + Duration::from_secs_f32(BOT_PACE);
            bot.pulled.insert(target);
            bot.pulled.extend(close.iter().copied());
        }
    }
    for bot_id in area_heals_used {
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.next_area_heal += 1;
        }
    }
    for (bot_id, heal, patient) in heals {
        npc_use_action(network, game_data, instance, bot_id, heal, patient);
        // Its GCD goes on the heal, so its rotation doesn't cast over it.
        let mechanics = game_data.lock().get_action_mechanics(heal);
        if let Some(NetworkedActor::Npc {
            rotation_state,
            timeline,
            ..
        }) = instance.actors.get_mut(&bot_id)
            && let Some(rotation) = &timeline.rotation
        {
            rotation_state.record(rotation, heal, patient, now, mechanics);
        }
        let cast = game_data
            .lock()
            .get_casttime(heal)
            .map(|(_, ms)| ms)
            .unwrap_or(0) as f32
            / 1000.0;
        if let Some(bot) = instance.party_bots.get_mut(&bot_id) {
            bot.next_heal = now + Duration::from_secs_f32(cast.max(BOT_PACE));
        }
    }
}

/// Where a bot goes for the soonest stack being cast on one of the rest (`Danger::stack`), and until when: `None` to
/// hold (well inside it already), else where its target is now. Nothing for its own (it stays put) or with none.
fn stack_spot(
    dangers: &[Danger],
    bot_id: ObjectId,
    here: Vec3A,
) -> Option<(Option<Vec3A>, Instant)> {
    let danger = dangers
        .iter()
        .filter(|danger| danger.stack && danger.follows != Some(bot_id))
        .min_by_key(|danger| danger.until)?;
    let to = (!danger.catches(here, -STACK_INSIDE)).then_some(danger.aimed_at);
    Some((to, danger.until))
}

/// Whether `danger` is a knockback (`Danger::knockback`) that catches every point round the edge of `arena`: no getting
/// out of it on the floor, only where its throw lands (`braced_spot`.)
fn braces_for(danger: &Danger, arena: &dodge::Arena) -> bool {
    danger.knockback > 0.0
        && arena
            .edge()
            .iter()
            .all(|point| danger.catches(Vec3A::new(point.x, danger.caster.y, point.z), 0.0))
}

/// Where a bot at `here` stands for the soonest knockback it can't get out of on the boss room's floor (`braces_for`),
/// and until when: `None` to hold (its throw from here lands on the floor), else the nearest point towards the caster,
/// on the same line, from which it does (half a yalm at a time; the caster's own spot if none). The Praetorium's second
/// boss in the middle of a 20-yalm floor throwing 12: within 7.5 of him (retail's party stood 1.7 to 8.5 from him,
/// capture 35e30205.)
fn braced_spot(
    dangers: &[Danger],
    arena: &dodge::Arena,
    here: Vec3A,
) -> Option<(Option<Vec3A>, Instant)> {
    let danger = dangers
        .iter()
        .filter(|danger| braces_for(danger, arena) && danger.catches(here, 0.0))
        .min_by_key(|danger| danger.until)?;
    let lands = |at: Vec3A| {
        crate::server::action::knocked_back_to(danger.caster, at, danger.rotation, danger.knockback)
    };
    if arena.holds(lands(here)) {
        return Some((None, danger.until));
    }
    let source = Vec3A::new(danger.caster.x, here.y, danger.caster.z);
    let away = Vec3A::new(here.x - source.x, 0.0, here.z - source.z);
    let distance = away.length();
    let away = away.try_normalize().unwrap_or(Vec3A::new(
        danger.rotation.sin(),
        0.0,
        danger.rotation.cos(),
    ));
    let mut out = distance;
    while out > 0.0 {
        out = (out - 0.5).max(0.0);
        let at = source + away * out;
        if arena.holds(lands(at)) {
            return Some((Some(at), danger.until));
        }
    }
    Some((Some(source), danger.until))
}

/// What kind of attack a bot of this class or job makes, as a reflection tells them apart: a caster's or healer's
/// spells, an archer's or machinist's or dancer's shots; a melee or a tank, neither.
fn attack_kind_of(class_job: u8) -> Option<crate::server::reflect::AttackKind> {
    match class_job {
        // Conjurer, Thaumaturge, Arcanist, White Mage, Black Mage, Summoner, Scholar, Astrologian, Red Mage, Sage,
        // Pictomancer.
        6 | 7 | 26 | 24 | 25 | 27 | 28 | 33 | 35 | 40 | 42 => {
            Some(crate::server::reflect::AttackKind::Magic)
        }
        _ if crate::server::reflect::shoots(class_job) => {
            Some(crate::server::reflect::AttackKind::PhysicalRanged)
        }
        _ => None,
    }
}

/// `chosen`, unless it would turn the bot's attacks back on it and another of those fighting the party wouldn't: then
/// the nearest such other (Leviathan's tail for a caster, his head for an archer.)
fn away_from_reflection(engaged: &[Engaged], chosen: ObjectId, class_job: u8) -> ObjectId {
    let Some(kind) = attack_kind_of(class_job) else {
        return chosen;
    };
    let turns_back = |id: ObjectId| {
        engaged
            .iter()
            .find(|enemy| enemy.id == id)
            .is_some_and(|enemy| crate::server::reflect::turns_back(&enemy.statuses, kind))
    };
    if !turns_back(chosen) {
        return chosen;
    }
    let from = engaged
        .iter()
        .find(|enemy| enemy.id == chosen)
        .map(|enemy| enemy.position)
        .unwrap_or_default();
    engaged
        .iter()
        .filter(|enemy| enemy.id != chosen && !turns_back(enemy.id))
        .min_by(|a, b| {
            a.position
                .distance(from)
                .total_cmp(&b.position.distance(from))
        })
        .map(|enemy| enemy.id)
        .unwrap_or(chosen)
}

/// Of the enemies fighting the party (or that the director has them fight), the one the director last had the damage
/// dealers go for first (`Instance::party_focus`.)
fn focused(engaged: &[Engaged], focus: &[ObjectId]) -> Option<ObjectId> {
    focus
        .iter()
        .rev()
        .find(|id| engaged.iter().any(|enemy| enemy.id == **id))
        .copied()
}

/// Whether attacking an enemy does anything: it can be hit, and isn't held at its health floor by the director and at
/// it (the Praetorium's four at 1 HP wait up to 2.2 s to go; Bob's bots kept hitting them, 2026-11-27.)
pub(crate) fn worth_attacking(instance: &Instance, id: ObjectId, hp: u32) -> bool {
    !crate::server::npc_behavior::cannot_be_targeted(instance, id)
        && instance
            .health_floors
            .get(&id)
            .is_none_or(|floor| hp > *floor)
}

/// Whether an Action row is one a job reaches through another it knows (`GameData::class_followups`): its job's (or
/// base class's), learned by `level`, no player action of its own (a hotbar's), no PvP.
pub(crate) fn is_followup(
    is_player_action: bool,
    is_pvp: bool,
    learned_at: u8,
    class: i8,
    classjob: u8,
    parent: u8,
    level: u8,
) -> bool {
    !is_player_action
        && !is_pvp
        && learned_at <= level
        && class >= 0
        && (class as u8 == classjob || class as u8 == parent)
}

/// Whether an enemy after `after` is held by a tank of the party (`tanks`) other than `tank`: then it's not `tank`'s to
/// pull, provoke or keep with its stance. Two tank bots took Leviathan's head from each other (Bob's run of 2026-12-10).
pub(crate) fn held_by_another_tank(
    after: Option<ObjectId>,
    tank: ObjectId,
    tanks: &HashSet<ObjectId>,
) -> bool {
    after.is_some_and(|holder| holder != tank && tanks.contains(&holder))
}

/// What the tank is attacking, if it's fighting the party: a tank bot's own target, or the player's.
fn tank_target(
    engaged: &[Engaged],
    tank: ObjectId,
    bots: &[(ObjectId, PartyBot)],
    leader_target: Option<ObjectId>,
) -> Option<ObjectId> {
    let is_bot = bots.iter().any(|(id, _)| *id == tank);
    if is_bot {
        // The tank bot's target is the enemy most after it (it pulls them onto itself.)
        engaged
            .iter()
            .find(|enemy| enemy.after == Some(tank))
            .map(|enemy| enemy.id)
            .or_else(|| engaged.first().map(|enemy| enemy.id))
    } else {
        leader_target.filter(|id| engaged.iter().any(|enemy| enemy.id == *id))
    }
}

#[cfg(test)]
mod tests {
    /// Retail's level 50 Duty Support Conjurer healed everyone (29321, then 29320) with most of the party hurt and
    /// the lowest alone otherwise (Bob's Chronofoil capture 9ba7d981 of 2026-11-17, the Porta Decumana.)
    #[test]
    fn a_healer_heals_everyone_when_most_are_hurt() {
        let heals = [29321, 29320];
        // One hurt, or two: the single heal's business.
        assert_eq!(
            area_heal_due(&heals, 0, &[40.0, 100.0, 100.0, 100.0], 85.0),
            None
        );
        assert_eq!(
            area_heal_due(&heals, 0, &[40.0, 60.0, 100.0, 90.0], 85.0),
            None
        );
        // Three of the four: its area heals, in turn.
        assert_eq!(
            area_heal_due(&heals, 0, &[60.0, 58.0, 63.0, 82.0], 85.0),
            Some(29321)
        );
        assert_eq!(
            area_heal_due(&heals, 1, &[70.0, 66.0, 59.0, 90.0], 85.0),
            Some(29320)
        );
        assert_eq!(
            area_heal_due(&heals, 2, &[70.0, 66.0, 59.0, 90.0], 85.0),
            Some(29321)
        );
        // A healer without any (the earlier sets' Conjurer) never does.
        assert_eq!(area_heal_due(&[], 0, &[10.0, 10.0, 10.0, 10.0], 85.0), None);
    }

    use super::*;

    /// Bob, 2026-11-26, on the Praetorium's Death Claw: "dps should turn focus to it, and attack it when it appears".
    /// The Whorleater (Hard) (Bob's Chronofoil captures of 2026-12-09; The Scrub's guide: "the magic DPS can only
    /// attack the head. The ranged DPS can only attack the tail"): a Black Mage bot on the tail (477, which turns
    /// spells back) goes for the head; a Machinist's on the head (478, shots) for the tail; a Warrior's keeps to either.
    #[test]
    fn bots_keep_off_a_part_that_turns_their_attacks_back() {
        let part = |id: u32, statuses: Vec<u16>| Engaged {
            id: ObjectId(id),
            position: Vec3A::ZERO,
            after: None,
            hitbox: 0.5,
            rotation: 0.0,
            statuses,
        };
        let engaged = [part(1, vec![478]), part(2, vec![477])];
        assert_eq!(away_from_reflection(&engaged, ObjectId(2), 25), ObjectId(1));
        assert_eq!(away_from_reflection(&engaged, ObjectId(1), 25), ObjectId(1));
        assert_eq!(away_from_reflection(&engaged, ObjectId(1), 31), ObjectId(2));
        assert_eq!(away_from_reflection(&engaged, ObjectId(2), 21), ObjectId(2));
        // With nothing else to fight, it fights on.
        assert_eq!(
            away_from_reflection(&engaged[1..], ObjectId(2), 25),
            ObjectId(2)
        );
    }

    /// Retail's damage dealer hit each 2.3 and 4.8 s after it came (capture 35e30205).
    #[test]
    fn damage_dealers_go_for_the_focus() {
        let enemy = |id: u32| Engaged {
            id: ObjectId(id),
            position: Vec3A::ZERO,
            after: None,
            hitbox: 0.5,
            rotation: 0.0,
            statuses: Vec::new(),
        };
        let engaged = [enemy(1), enemy(2)];
        assert_eq!(focused(&engaged, &[]), None);
        assert_eq!(focused(&engaged, &[ObjectId(2)]), Some(ObjectId(2)));
        // One that's gone isn't gone after.
        assert_eq!(focused(&engaged, &[ObjectId(3)]), None);
        // The last named first, whatever was named before (Garuda, then her second sister), then those before it.
        assert_eq!(
            focused(&engaged, &[ObjectId(1), ObjectId(2)]),
            Some(ObjectId(2))
        );
        assert_eq!(
            focused(&engaged, &[ObjectId(2), ObjectId(1)]),
            Some(ObjectId(1))
        );
        assert_eq!(
            focused(&engaged, &[ObjectId(1), ObjectId(3)]),
            Some(ObjectId(1))
        );
    }

    /// Bob's mark of 2026-11-26: "bots are not avoiding the electrocution radius". The Praetorium's second boss in the
    /// middle of his 20-yalm floor (the ring) throws everyone 12 yalms (Augmented Suffering, row 156): a bot 16 out goes
    /// in to where the throw keeps it on the floor (within 7.5 of him, retail's party 1.7 to 8.5); one 3 out holds; a
    /// knockback that can be walked out of, or no floor, is a danger like any other. The floor keeps walks on it too.
    #[test]
    fn a_knockback_is_braced_for_on_the_floor() {
        use crate::gamedata::AreaShape;
        use crate::server::director::ArenaFloor;
        let now = Instant::now();
        let middle = Vec3A::new(-164.0, -104.2, 0.0);
        let arena = dodge::Arena::from_floor(&ArenaFloor {
            x: -164.0,
            z: 0.0,
            half_x: 20.0,
            half_z: 20.0,
            round: true,
        });
        let suffering = Danger {
            action_id: 28476,
            shape: AreaShape::Circle {
                radius: 40.0,
                on_target: false,
            },
            caster_id: ObjectId(9),
            caster: middle,
            rotation: 0.0,
            aimed_at: middle,
            follows: None,
            caster_radius: 0.5,
            until: now + Duration::from_secs(4),
            stack: false,
            knockback: 12.0,
            shelters: Default::default(),
        };
        assert!(braces_for(&suffering, &arena));
        let out = middle + Vec3A::new(16.0, 0.0, 0.0);
        let (to, _) = braced_spot(&[suffering], &arena, out).unwrap();
        let to = to.unwrap();
        let from_him = Vec3A::new(to.x - middle.x, 0.0, to.z - middle.z).length();
        assert!((7.0..=7.5).contains(&from_him), "{to:?}");
        assert!(to.z.abs() < 1e-4 && to.x > middle.x);
        assert_eq!(
            braced_spot(&[suffering], &arena, middle + Vec3A::new(3.0, 0.0, 0.0)).map(|(to, _)| to),
            Some(None)
        );
        let small = Danger {
            shape: AreaShape::Circle {
                radius: 8.0,
                on_target: false,
            },
            ..suffering
        };
        assert!(!braces_for(&small, &arena));
        assert_eq!(braced_spot(&[small], &arena, out), None);
        // Walks stop on the floor, half a yalm in from its edge (19.5 from the middle, short of the ring at 20.)
        let kept = arena.keep_inside(middle + Vec3A::new(0.0, 0.0, 30.0));
        assert!(
            (kept.z - 19.5).abs() < 1e-4 && kept.y == middle.y,
            "{kept:?}"
        );
        let inside = middle + Vec3A::new(5.0, 0.0, 5.0);
        assert_eq!(arena.keep_inside(inside), inside);
    }

    /// Bob's mark of 2026-11-26: "bots don't run to target of augmented shatter". Retail's party all stood in it
    /// (capture 35e30205: four hit, 2-3 yalms apart.)
    #[test]
    fn the_rest_go_into_a_stack() {
        use crate::gamedata::AreaShape;
        let now = Instant::now();
        let target = Vec3A::new(10.0, 0.0, 0.0);
        let stack = Danger {
            action_id: 28477,
            shape: AreaShape::Circle {
                radius: 6.0,
                on_target: true,
            },
            caster_id: ObjectId(9),
            caster: Vec3A::ZERO,
            rotation: 0.0,
            aimed_at: target,
            follows: Some(ObjectId(1)),
            caster_radius: 0.0,
            until: now + Duration::from_secs(4),
            stack: true,
            knockback: 0.0,
            shelters: Default::default(),
        };
        // Its target stays where it is.
        assert_eq!(stack_spot(&[stack], ObjectId(1), target), None);
        // Another, away from it, goes to it; one well inside it holds.
        let far = Vec3A::new(-10.0, 0.0, 0.0);
        assert_eq!(
            stack_spot(&[stack], ObjectId(2), far).and_then(|(to, _)| to),
            Some(target)
        );
        assert_eq!(
            stack_spot(&[stack], ObjectId(2), Vec3A::new(8.0, 0.0, 0.0)).map(|(to, _)| to),
            Some(None)
        );
        // Anything else isn't a stack.
        let spread = Danger {
            stack: false,
            ..stack
        };
        assert_eq!(stack_spot(&[spread], ObjectId(2), far), None);
    }

    #[test]
    fn every_race_the_creator_offers() {
        // Two rows as CharaMakeType has them: a Hrothgar woman and a Viera man, with their own lists.
        let creator = [
            CreatorLook {
                race: Race::Hrothgar as u8,
                tribe: Tribe::Hellion as u8,
                gender: Gender::Female as u8,
                faces: vec![1, 2, 3, 4, 5],
                hairstyles: vec![201, 202],
                race_features: vec![1, 2, 3, 4],
            },
            CreatorLook {
                race: Race::Viera as u8,
                tribe: Tribe::Veena as u8,
                gender: Gender::Male as u8,
                faces: vec![1, 2, 3, 4],
                hairstyles: vec![],
                race_features: vec![1, 2],
            },
        ];
        let mut seen = HashSet::new();
        for _ in 0..200 {
            let look = look_from(&creator);
            seen.insert((look.race as u8, look.gender as u8));
            match look.race {
                Race::Hrothgar => {
                    assert_eq!((look.tribe, look.gender), (Tribe::Hellion, Gender::Female));
                    assert!((1..=5).contains(&look.face));
                    assert!([201, 202].contains(&look.hair));
                }
                Race::Viera => {
                    assert_eq!((look.tribe, look.gender), (Tribe::Veena, Gender::Male));
                    // No hairstyle list: the safe 1-4.
                    assert!((1..=4).contains(&look.hair));
                    assert!((1..=2).contains(&look.race_feature_type));
                }
                other => panic!("{other:?} isn't in the creator's list"),
            }
        }
        assert_eq!(seen.len(), 2);
        // Without the creator's data: the first six races.
        let look = look_from(&[]);
        assert!((1..=6).contains(&(look.race as u8)));
    }

    #[test]
    fn a_kept_friends_look_comes_back_the_same() {
        let look = CustomizeData {
            race: Race::Viera,
            tribe: Tribe::Rava,
            gender: Gender::Male,
            hair: 7,
            ..Default::default()
        };
        let text = look_to_hex(&look);
        assert_eq!(text.len(), 52);
        assert_eq!(
            look_from_hex(&text).map(|back| look_to_hex(&back)),
            Some(text)
        );
        assert!(look_from_hex("zz").is_none());
    }

    #[test]
    fn examine_laid_out_as_retail() {
        let common = CommonSpawn {
            classjob_id: 38,
            level: 60,
            glasses_ids: [460, 0],
            max_health_points: 8863,
            max_resource_points: 10000,
            second_model_stain_ids: [0, 0, 0, 0x66, 6, 0, 0, 0, 0, 0],
            ..Default::default()
        };
        let mut equipped = EquippedStorage::default();
        equipped.main_hand.item_id = 27358;
        equipped.head = Item {
            item_id: 49700,
            glamour_id: 14841,
            stains: [6, 0x5f],
            quantity: 1,
            ..Default::default()
        };
        equipped.soul_crystal.item_id = 25217;
        let stats = BaseParameters {
            strength: 199,
            dexterity: 800,
            haste: 100,
            ..Default::default()
        };
        let (first, second) = examine_bytes(&common, 886, Some(&equipped), 201, Some(&stats));
        // The whole packet is these, the name (32 bytes) between: 640 + 32 + 272 = 944, as retail's.
        assert_eq!(first.len() + 32 + second.len(), 944);
        assert_eq!(&first[0..4], &[4, 1, 38, 60]);
        assert_eq!(u16::from_le_bytes([first[6], first[7]]), 886);
        assert_eq!(u16::from_le_bytes([first[72], first[73]]), 201);
        let u32_at =
            |bytes: &[u8], at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        // Slots of 40 bytes from 80: the main hand first, the head third, the soul crystal last.
        assert_eq!(u32_at(&first, 80), 27358);
        assert_eq!(u32_at(&first, 80 + 2 * 40), 49700);
        assert_eq!(u32_at(&first, 80 + 2 * 40 + 4), 14841);
        assert_eq!(&first[80 + 2 * 40 + 38..80 + 2 * 40 + 40], &[6, 0x5f]);
        assert_eq!(u32_at(&first, 80 + 13 * 40), 25217);
        // After the name: the dyes at 772 and facewear at 782 of the packet; the stats from 816.
        assert_eq!(second[100 + 3], 0x66);
        assert_eq!(u16::from_le_bytes([second[110], second[111]]), 460);
        assert_eq!(u32_at(&second, 816 - 672), 199);
        assert_eq!(u32_at(&second, 816 - 672 + 4), 800);
        assert_eq!(u32_at(&second, 816 - 672 + 6 * 4), 8863);
        assert_eq!(u32_at(&second, 816 - 672 + 25 * 4), 100);
        // A player examined has no gear or stats on the server's side: those stay 0.
        let (first, second) = examine_bytes(&common, 0, None, 0, None);
        assert_eq!(u32_at(&first, 80), 0);
        assert_eq!(u32_at(&second, 816 - 672), 0);
        assert_eq!(
            bot_content_id(&Instance::default(), ObjectId(0x1234_5678)),
            0x00B0_0000_1234_5678
        );
    }

    #[test]
    fn a_bot_shown_as_a_player() {
        let npc = SpawnNpc {
            common: CommonSpawn {
                object_kind: ObjectKind::BattleNpc(BattleNpcSubKind::Chocobo),
                owner_id: ObjectId(0x1000_0001),
                name: "Rana Velis".to_string(),
                level: 18,
                classjob_id: 1,
                health_points: 400,
                max_health_points: 450,
                battalion: 0,
                ..Default::default()
            },
            character_data_flags: CharacterDataFlag::from_bits_retain(0x1),
            ..Default::default()
        };
        let shown = ShownAsPlayer {
            account_id: BOT_ID_BASE | 0x1234_5678,
            content_id: BOT_ID_BASE | 0x1234_5678,
            world_id: 40,
            handler_id: HandlerId(0x8003_0004),
            online_status: None,
            title_id: 0,
            pose: 0,
        };
        let spawn = player_spawn(&npc, &shown);
        assert_eq!(
            spawn.common.object_kind,
            ObjectKind::Player(PlayerSubKind::Player)
        );
        assert_eq!(spawn.common.owner_id, ObjectId::default());
        assert_eq!(spawn.common.display_flags, DisplayFlag::UNK1);
        assert_eq!(spawn.common.handler_id, HandlerId(0x8003_0004));
        assert_eq!(spawn.content_id, BOT_ID_BASE | 0x1234_5678);
        assert_eq!((spawn.current_world_id, spawn.home_world_id), (40, 40));
        assert_eq!(spawn.online_status, OnlineStatus::PartyMember);
        // What the client sees of it is the NPC's as it is now.
        assert_eq!(spawn.common.name, "Rana Velis");
        assert_eq!(
            (spawn.common.health_points, spawn.common.max_health_points),
            (400, 450)
        );
        assert_eq!((spawn.common.level, spawn.common.classjob_id), (18, 1));
        for word in ["player", "chocobo", "partymember"] {
            assert_eq!(BotLook::from_word(word).map(BotLook::word), Some(word));
        }
        // A hat it can't show is hidden, as with the headgear button.
        let mut hatless = npc.clone();
        hatless.common.display_flags = DisplayFlag::HIDE_HEAD;
        assert_eq!(
            player_spawn(&hatless, &shown).common.display_flags,
            DisplayFlag::UNK1 | DisplayFlag::HIDE_HEAD
        );
    }

    #[test]
    fn race_and_sex_gear() {
        // A Viera woman's wearable rows, say: everyone's (1), women's (3) and Viera women's own (19).
        let wearable = HashSet::from([1, 3, 19]);
        assert!(can_wear(&wearable, 0));
        assert!(can_wear(&wearable, 1));
        assert!(can_wear(&wearable, 19));
        // Men's, or another race's own (a Miqo'te loincloth): left out.
        assert!(!can_wear(&wearable, 2));
        assert!(!can_wear(&wearable, 11));
        // Without the sheet, anything (as before.)
        assert!(can_wear(&HashSet::new(), 11));
    }

    #[test]
    fn a_healer_finds_its_raise() {
        let cure = ClassAction {
            heals: true,
            hostile: false,
            ..action(120, 2, true, 0)
        };
        let raise = ClassAction {
            hostile: false,
            range: 30,
            ..action(125, 12, true, 0)
        };
        assert_eq!(raise_action(&[cure, raise]), Some((125, 30.0)));
        assert_eq!(raise_action(&[cure]), None);
    }

    fn action(id: u32, level: u8, gcd: bool, combo_from: u32) -> ClassAction {
        ClassAction {
            id,
            level,
            gcd,
            combo_from,
            hostile: true,
            single_target: true,
            heals: false,
            over_time: false,
            area: false,
            range: -1,
            potency: 0,
            dot_seconds: None,
            recast: 2.5,
            mp_cost: 0,
        }
    }

    /// A gladiator tank's area combo is Total Eclipse (around itself, on the GCD, following nothing) and its pull Shield
    /// Lob (its single-target GCD reaching 20); Prominence follows Total Eclipse, so it isn't the starter.
    #[test]
    fn tank_area_combo_and_pull() {
        let mut total_eclipse = action(7381, 6, true, 0);
        total_eclipse.area = true;
        total_eclipse.single_target = false;
        total_eclipse.range = 0;
        let mut prominence = action(16457, 40, true, 7381);
        prominence.area = true;
        prominence.single_target = false;
        let mut shield_lob = action(24, 15, true, 0);
        shield_lob.range = 20;
        let actions = [action(9, 1, true, 0), total_eclipse, prominence, shield_lob];
        assert_eq!(tank_aoe_action(&actions), Some(7381));
        assert_eq!(tank_pull_action(&actions), Some(24));
        assert_eq!(tank_pull_action(&actions[..1]), None);
    }

    /// A gladiator's combo runs to its end (each step before the one it follows), abilities come first, and the
    /// combo's starter is the filler, last.
    #[test]
    fn combos_run_to_their_end() {
        let actions = [
            action(9, 1, true, 0),    // Fast Blade
            action(15, 4, true, 9),   // Riot Blade, after Fast Blade
            action(21, 26, true, 15), // Rage of Halone, after Riot Blade
            action(23, 50, false, 0), // Circle of Scorn (an ability)
        ];
        let rotation = build_rotation(&actions);
        let order: Vec<u32> = rotation.actions.iter().map(|a| a.action).collect();
        assert_eq!(order, vec![23, 21, 15, 9]);
        assert_eq!(rotation.pace, BOT_PACE);
    }

    /// A conjurer's filler is its strongest plain spell (Stone II over Stone), Aero (a damage over time) is re-applied
    /// as it wears off, and heals aren't attacks.
    #[test]
    fn filler_and_damage_over_time() {
        let mut heal = action(120, 2, true, 0);
        heal.hostile = false;
        heal.heals = true;
        let mut stone = action(119, 1, true, 0);
        stone.potency = 140;
        let mut aero = action(121, 4, true, 0);
        aero.potency = 50;
        aero.dot_seconds = Some(30.0);
        let mut stone_ii = action(127, 22, true, 0);
        stone_ii.potency = 200;
        let actions = [stone, aero, stone_ii, heal];
        let rotation = build_rotation(&actions);
        let entries: Vec<(u32, Option<f32>)> = rotation
            .actions
            .iter()
            .map(|a| (a.action, a.refresh))
            .collect();
        assert_eq!(entries, vec![(121, Some(28.0)), (127, None)]);
        assert_eq!(heal_action(&actions), Some(120));

        // Afflatus Solace needs a Lily: the higher level heal isn't the bot's.
        let mut solace = action(16531, 52, true, 0);
        solace.hostile = false;
        solace.heals = true;
        assert_eq!(heal_action(&[heal, solace]), Some(120));

        // Nor is its raise its heal (a Sage's Egeiro, level 12, over Diagnosis, level 2: Bob's run of 2026-12-05),
        // nor one that only heals over time before one that heals at once (Regen, 35, over Cure II, 30.)
        let mut diagnosis = action(24284, 2, true, 0);
        diagnosis.hostile = false;
        diagnosis.heals = true;
        let mut egeiro = action(24287, 12, true, 0);
        egeiro.hostile = false;
        egeiro.heals = true;
        assert_eq!(heal_action(&[diagnosis, egeiro]), Some(24284));
        let mut cure_ii = action(135, 30, true, 0);
        cure_ii.hostile = false;
        cure_ii.heals = true;
        let mut regen = action(137, 35, true, 0);
        regen.hostile = false;
        regen.heals = true;
        regen.over_time = true;
        assert_eq!(heal_action(&[heal, cure_ii, regen]), Some(135));
        // With nothing else, the one over time.
        assert_eq!(heal_action(&[regen]), Some(137));
        // For everyone round it: Medica (10) before Medica II (50, which heals over time too); no single one.
        let mut medica = action(124, 10, true, 0);
        medica.hostile = false;
        medica.heals = true;
        medica.single_target = false;
        medica.area = true;
        let mut medica_ii = ClassAction {
            id: 133,
            level: 50,
            over_time: true,
            ..medica
        };
        assert_eq!(
            area_heal_action(&[heal, cure_ii, medica, medica_ii]),
            Some(124)
        );
        medica_ii.over_time = false;
        assert_eq!(area_heal_action(&[medica, medica_ii]), Some(133));
        assert_eq!(area_heal_action(&[heal, cure_ii]), None);
        assert_eq!(lasting_list(124), &[124]);
    }

    /// The numbers come from the action scripts themselves.
    #[test]
    fn reads_scripts() {
        let aero = "-- Aero (Lv. 4)\nPOTENCY = 50\nDOT_POTENCY = 30\nDURATION = 30.0\n\nfunction doAction(player, in_combo)\n    effects:damage_over_time(EFFECT_AERO, DURATION, 1)\nend\n";
        assert_eq!(script_facts(aero), (50, Some(30.0)));
        assert_eq!(script_facts("POTENCY = 140\n"), (140, None));
    }

    /// Up to ten bots behind one player all get their own spot, behind them and apart from each other.
    #[test]
    fn duty_finder_fills_the_other_roles() {
        let light_party = PartyRoles {
            members: 4,
            tanks: 1,
            healers: 1,
            melee: 1,
            ranged: 1,
        };
        assert_eq!(roles_left(light_party, ROLE_HEALER), [1, 0, 1, 1]);
        assert_eq!(roles_left(light_party, ROLE_TANK), [0, 1, 1, 1]);
        assert_eq!(roles_left(light_party, ROLE_RANGED), [1, 1, 1, 0]);
        // A DPS takes the other kind's place when theirs is already filled.
        let two_melee = PartyRoles {
            melee: 2,
            ranged: 0,
            ..light_party
        };
        assert_eq!(roles_left(two_melee, ROLE_RANGED), [1, 1, 1, 0]);
    }

    #[test]
    fn a_bot_walks_on_the_ground_its_player_walked_on() {
        // Bob, 2026-11-21, Castrum Meridianum's road: "Thalvath Mos is standing in the air everyone else isn't" (the
        // server had him 0.75 to 1.0 over the road the player walked on, on something over it.)
        let quad = |v: &mut Vec<[f32; 3]>, t: &mut Vec<[u32; 3]>, y: f32| {
            let i = v.len() as u32;
            v.extend([
                [-10.0, y, -10.0],
                [10.0, y, -10.0],
                [10.0, y, 10.0],
                [-10.0, y, 10.0],
            ]);
            t.extend([[i, i + 1, i + 2], [i, i + 2, i + 3]]);
        };
        let (mut v, mut t) = (Vec::new(), Vec::new());
        quad(&mut v, &mut t, 88.0); // the road
        quad(&mut v, &mut t, 88.8); // something a little over it
        let count = t.len();
        let collision = Collision::build(v, t, vec![0; count], vec![0; count], 0.75, 0.4, 55.0);
        let trail = vec![Vec3A::new(0.0, 88.0, 0.0), Vec3A::new(1.0, 88.0, 0.0)];
        // On the thing over the road, by where the player walked: down on the road.
        let lifted = Vec3A::new(1.5, 88.8, 0.5);
        assert_eq!(
            on_the_players_ground(Some(&collision), &trail, lifted),
            Vec3A::new(1.5, 88.0, 0.5)
        );
        // On the road already, or far from where they walked, or no collision: as it is.
        let on_road = Vec3A::new(1.5, 88.0, 0.5);
        assert_eq!(
            on_the_players_ground(Some(&collision), &trail, on_road),
            on_road
        );
        let away = Vec3A::new(6.0, 88.8, 6.0);
        assert_eq!(on_the_players_ground(Some(&collision), &trail, away), away);
        assert_eq!(on_the_players_ground(None, &trail, lifted), lifted);

        // Bob's mark of 2026-11-23, "characters are in the air": the bots 0.38 to 0.5 over it, which the 0.5 before
        // left be. And a slope the player walked a little lower on (no floor under the bot but its own): as it is.
        let (mut v, mut t) = (Vec::new(), Vec::new());
        quad(&mut v, &mut t, 70.85); // the road
        quad(&mut v, &mut t, 71.3); // the surface over it
        let count = t.len();
        let collision = Collision::build(v, t, vec![0; count], vec![0; count], 0.75, 0.4, 55.0);
        let trail = vec![Vec3A::new(0.0, 70.88, 0.0)];
        let put = on_the_players_ground(Some(&collision), &trail, Vec3A::new(0.5, 71.3, 0.5));
        assert!((put.y - 70.85).abs() < 0.01, "{put}");
        let (mut v, mut t) = (Vec::new(), Vec::new());
        quad(&mut v, &mut t, 71.3);
        let count = t.len();
        let slope = Collision::build(v, t, vec![0; count], vec![0; count], 0.75, 0.4, 55.0);
        let on_it = Vec3A::new(0.5, 71.3, 0.5);
        assert_eq!(on_the_players_ground(Some(&slope), &trail, on_it), on_it);
    }

    #[test]
    fn a_bot_held_up_follows_the_way_its_player_walked() {
        // Bob's marks of 2026-11-20 in Castrum Meridianum: "player NPCs couldn't path through wall barrier" (the way
        // into the first boss's room, which the collision and navmesh have shut.) The player walked in along x.
        let trail: Vec<Vec3A> = (0..20).map(|x| Vec3A::new(x as f32, 0.0, 0.0)).collect();
        let spot = Vec3A::new(15.0, 0.0, 1.0);
        let path = along_the_trail(&trail, Vec3A::new(3.2, 0.0, 1.0), spot).unwrap();
        // From the step nearest it, on to the step nearest its spot, then the spot.
        assert_eq!(path.front().copied(), Some(Vec3A::new(3.0, 0.0, 0.0)));
        assert_eq!(
            path.iter().rev().nth(1).copied(),
            Some(Vec3A::new(15.0, 0.0, 0.0))
        );
        assert_eq!(path.back().copied(), Some(spot));
        assert_eq!(path.len(), 14);
        // Nowhere near the way they walked: not this.
        assert!(along_the_trail(&trail, Vec3A::new(3.0, 0.0, 9.0), spot).is_none());
        assert!(along_the_trail(&[], Vec3A::ZERO, spot).is_none());
    }

    #[test]
    fn the_diamond_as_retails_duty_support() {
        // Bob's capture: the player a healer; the tank 2 yalms ahead, the Lancer and Thaumaturge 1 ahead, 1.72 aside.
        let (tank, lancer, thaum) = (ObjectId(1), ObjectId(2), ObjectId(3));
        let spots = diamond_spots(
            ROLE_HEALER,
            &[
                (tank, ROLE_TANK),
                (thaum, ROLE_RANGED),
                (lancer, ROLE_MELEE),
            ],
        );
        assert_eq!(spots[&tank], (2.0, 0.0));
        assert_eq!(spots[&lancer], (1.0, 1.72));
        assert_eq!(spots[&thaum], (1.0, -1.72));

        // The player a tank: everyone behind them, the healer at the back.
        let healer = ObjectId(4);
        let spots = diamond_spots(
            ROLE_TANK,
            &[
                (healer, ROLE_HEALER),
                (lancer, ROLE_MELEE),
                (thaum, ROLE_RANGED),
            ],
        );
        assert_eq!(spots[&healer], (-2.0, 0.0));
        assert_eq!(spots[&lancer], (-1.0, 1.72));
        assert_eq!(spots[&thaum], (-1.0, -1.72));

        // Two melee bots for a ranged player: the second takes the other side; more than the diamond stand behind.
        let bots: Vec<(ObjectId, u8)> = (10..16).map(|i| (ObjectId(i), ROLE_MELEE)).collect();
        let spots = diamond_spots(ROLE_RANGED, &bots);
        assert_eq!(spots[&ObjectId(10)], (0.0, 3.44));
        let all: Vec<(f32, f32)> = bots.iter().map(|(id, _)| spots[id]).collect();
        for (i, a) in all.iter().enumerate() {
            assert!(a.0.hypot(a.1) >= 1.5, "spot {i} is on the player");
            for (j, b) in all.iter().enumerate().skip(i + 1) {
                assert!(
                    (a.0 - b.0).hypot(a.1 - b.1) >= 1.0,
                    "spots {i} and {j} overlap"
                );
            }
        }
    }

    #[test]
    fn spots_turn_with_the_player() {
        let here = Vec3A::new(10.0, 5.0, -3.0);
        // Facing +Z: ahead is +Z, the melee side +X.
        let spot = spot_around(here, 0.0, 2.0, 1.0);
        assert!((spot - Vec3A::new(11.0, 5.0, -1.0)).length() < 1e-5);
        // Facing +X (a quarter turn): ahead is +X, the melee side -Z.
        let spot = spot_around(here, std::f32::consts::FRAC_PI_2, 2.0, 1.0);
        assert!((spot - Vec3A::new(12.0, 5.0, -4.0)).length() < 1e-5);
    }

    #[test]
    fn class_names_match_loosely() {
        assert_eq!(normalise("White Mage"), "whitemage");
        assert_eq!(normalise("whitemage"), "whitemage");
        assert_eq!(normalise("WHM"), "whm");
    }

    /// Names keep within retail's 20 characters, as two words.
    #[test]
    fn names_are_two_words() {
        for _ in 0..200 {
            let name = random_name();
            assert!(name.len() <= 20, "{name}");
            assert_eq!(name.split(' ').count(), 2, "{name}");
        }
    }
}

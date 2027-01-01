use std::{
    collections::{HashMap, HashSet, VecDeque},
    f32::consts::PI,
    sync::Arc,
    time::{Duration, Instant},
};

use glam::Vec3A;
use kawari::{
    common::{
        AUTO_ATTACK_RATE, AutoAttackClock, JumpState, MOB_WANDER_JITTER, MOB_WANDER_TIME,
        MoveAnimationState, MoveAnimationType, ObjectId, ObjectTypeId, ObjectTypeKind, Position,
        STRIKING_DUMMY_NAME_ID, TimepointData, TimepointFacing, TimepointTarget,
    },
    ipc::zone::{
        ActionRequest, ActionType, ActorControlCategory, ActorSetPos, BattleNpcSubKind,
        CharacterDataFlag, ObjectKind, ServerZoneIpcData, ServerZoneIpcSegment,
    },
};
use parking_lot::Mutex;

use crate::{
    ClientId, FromServer, GameData,
    navmesh::{MAX_OFF_MESH_GAP, WANDER_RADIUS},
    server::{
        actor::{NetworkedActor, NpcCast, NpcState, NpcTarget, set_shared_group_timeline_state},
        first_attack,
        instance::Instance,
        modifiers,
        network::{DestinationNetwork, NetworkState},
        party_bot::KnownAction,
        rotation::{COMBO_WINDOW, RotationState, Situation},
        task::QueuedTaskData,
    },
    status_effects::StatusEffects,
};

/// How far around a target (or a bot) its area attacks count enemies, in yalms: the usual 5-yalm circle.
const BOT_AREA_REACH: f32 = 5.0;
/// A GCD action's recast when the sheet doesn't say (2.5 s.)
const BOT_GCD: f32 = 2.5;

/// The GCD a bot's GCD action starts, from its recast: its recast when shorter (Heat Blast's 1.5 s), else the GCD's 2.5
/// s, also when the action has a cooldown of its own (`bot_choice`.)
fn gcd_started_by(recast: f32) -> f32 {
    if recast > 0.0 {
        recast.min(BOT_GCD)
    } else {
        BOT_GCD
    }
}

/// What a party bot with a rotation script sees around it (`bot_choice`), worked out before NPCs act.
struct BotSurroundings {
    target_statuses: Vec<(u16, f32, bool)>,
    near_target: u32,
    near_self: u32,
    distance: f32,
    gauge: Vec<(&'static str, i32)>,
    known: Vec<KnownAction>,
}

/// What a party bot's rotation script (`bot_rotation`) picks now, if it can be used now: an action it knows, off
/// cooldown, a GCD action only when its GCD is back and an ability only between them; on its target, or on itself
/// for one used on itself.
fn bot_choice(
    id: ObjectId,
    spawn: &kawari::ipc::zone::SpawnNpc,
    statuses: &StatusEffects,
    state: &RotationState,
    around: &BotSurroundings,
    situation: &Situation,
    target: ObjectId,
) -> Option<(u32, ObjectId)> {
    let now = situation.now;
    let since = |at: Instant| now.saturating_duration_since(at).as_secs_f32();
    let last_gcd = state.last_gcd();
    // The GCD a GCD action starts: its recast, up to the GCD's own. One with a cooldown of its own (Hot Shot's 40 s, Drill's
    // 20 s) starts the 2.5 s GCD like the rest; taking its 40 s as the GCD kept Bob's Machinist bot from its every other
    // weaponskill (Bob's mark of 2026-11-23 in Castrum Meridianum, "the machinist doesn't seem to be using any moves":
    // Hot Shot 13 times in 860 s, Split Shot never.)
    let recast_of = |action: u32| {
        around
            .known
            .iter()
            .find(|known| known.id == action)
            .map(|known| gcd_started_by(known.recast))
            .unwrap_or(BOT_GCD)
    };
    let (gcd_left, since_gcd) = match last_gcd {
        Some((action, at)) => ((recast_of(action) - since(at)).max(0.0), since(at)),
        None => (0.0, 99.0),
    };
    // The combo goes by its combo steps (`RotationState::last_combo`): the GCD actions outside combos between leave it be.
    let combo = state
        .last_combo()
        .filter(|(_, at)| now.saturating_duration_since(*at) <= COMBO_WINDOW)
        .map(|(action, _)| action)
        .unwrap_or(0);
    let known: Vec<(u32, bool, f32, u32)> = around
        .known
        .iter()
        .map(|known| {
            // A GCD action's own recast is the GCD's (`gcd_left`); one with a longer recast of its own counts it.
            let left = state
                .used_at(known.id)
                .filter(|_| !known.gcd || known.recast > BOT_GCD)
                .map(|at| (known.recast - since(at)).max(0.0))
                .unwrap_or(0.0);
            (known.id, known.gcd, left, known.mp_cost)
        })
        .collect();
    let own_statuses = statuses
        .data()
        .iter()
        .map(|effect| {
            let left = statuses
                .time_left(effect.effect_id)
                .map(|left| if left <= 0.0 { 999.0 } else { left })
                .unwrap_or(0.0);
            (effect.effect_id, left, effect.param)
        })
        .collect();
    let view = crate::server::bot_rotation::BotView {
        bot_id: id.0,
        classjob: spawn.common.classjob_id,
        level: spawn.common.level,
        mp: spawn.common.resource_points as u32,
        max_mp: spawn.common.max_resource_points as u32,
        hp: situation.self_hp,
        target_hp: situation.target_hp,
        gcd_left,
        since_gcd,
        weaves: state.weaves(),
        combo,
        known,
        statuses: own_statuses,
        target_statuses: around.target_statuses.clone(),
        near_target: around.near_target,
        near_self: around.near_self,
        distance: around.distance,
        gauge: around.gauge.clone(),
        in_combat: 0.0,
    };
    let (action, on_self) = crate::server::bot_rotation::choose(&view)?;
    let known = around.known.iter().find(|known| known.id == action)?;
    // One on its target has to reach it from here (it may act from beyond its attack range: `BOT_ROTATION_REACH`.)
    if !on_self
        && known.hostile
        && crate::server::party_bot::out_of_reach(known.range, around.distance)
    {
        return None;
    }
    let left = view
        .known
        .iter()
        .find(|(id, _, _, _)| *id == action)
        .map(|(_, _, left, _)| *left)
        .unwrap_or(0.0);
    let timely = if known.gcd {
        gcd_left <= 0.25 && left <= 0.25
    } else {
        left <= 0.25
    };
    // Its MP has to cover the cost, but for the Thaumaturge's and Black Mage's (their gauge changes it: their script
    // checks.)
    let gauge_costs = matches!(spawn.common.classjob_id, 7 | 25);
    if !timely || (!gauge_costs && known.mp_cost > spawn.common.resource_points as u32) {
        return None;
    }
    let target = if on_self || !known.hostile {
        id
    } else {
        target
    };
    Some((action, target))
}

/// How far (`rotation_distance`) a party bot with a rotation script looks to act on its target: a ranged attack's 25
/// yalms between the edges.
const BOT_ROTATION_REACH: f32 = 26.0;

/// How far a bot's rotation sees its target (`BotView::distance`, `View:in_melee`): from its edge, as if its hitbox were
/// a player's (`PLAYER_HITBOX_RADIUS`), so a big one's edge is as near as a small one's.
pub fn rotation_distance(ground: f32, target_hitbox: f32) -> f32 {
    let player = crate::server::action::PLAYER_HITBOX_RADIUS;
    (ground - (target_hitbox - player).max(0.0)).max(0.0)
}

/// How often NPCs auto-attack, in half-second ticks: every 3 seconds, which is what Kawari Bestiary recorded enemies
/// doing on retail (their hits landed 3.0-3.1 seconds apart.)
const NPC_AUTO_ATTACK_TICKS: i64 = AUTO_ATTACK_RATE * 2;

/// When an auto-attack on retail's clock goes off, if this tick is its time: due before the next tick, it goes off then
/// (after the returned delay, the task tick's to 20 ms), so retail's 5.08 s comes out 5.08 and not 5.0 or 5.5.
pub(crate) fn swing_in(due: Option<Instant>, now: Instant, tick: Duration) -> Option<Duration> {
    let due = due?;
    (due < now + tick).then(|| due.saturating_duration_since(now))
}

/// Starts an NPC's auto-attack clock as it takes someone on (`AutoAttackClock::first`), unless it's running already.
pub(crate) fn start_auto_attack_clock(
    due: &mut HashMap<ObjectId, Instant>,
    id: ObjectId,
    clock: &AutoAttackClock,
    now: Instant,
) {
    due.entry(id)
        .or_insert_with(|| now + Duration::from_secs_f32(clock.first.unwrap_or(clock.every)));
}

/// An NPC on retail's auto-attack clock used `action_id`: its next auto-attack comes that action's own time after it
/// (`AutoAttackClock::after`), if it has one.
pub fn auto_attack_after_action(
    instance: &mut Instance,
    id: ObjectId,
    action_id: u32,
    now: Instant,
) {
    let Some(NetworkedActor::Npc { timeline, .. }) = instance.find_actor(id) else {
        return;
    };
    let Some(after) = timeline
        .auto_attack
        .as_ref()
        .and_then(|clock| clock.after.get(&action_id))
    else {
        return;
    };
    let due = now + Duration::from_secs_f32(*after);
    set_auto_attack_due(instance, id, due);
}

/// Sets when an NPC on retail's auto-attack clock next swings (`director:auto_attack_in`): a swing already on its way
/// for this tick (`swing_in`) is called off, so a boss's special that takes an auto-attack's place goes alone, as
/// retail's Leviathan's 1867 did 5.08 s after his last swing (Bob's Chronofoil capture 1890bb0c, three times of three.)
pub fn set_auto_attack_due(instance: &mut Instance, id: ObjectId, due: Instant) {
    instance.auto_attack_due.insert(id, due);
    let Some(NetworkedActor::Npc { timeline, .. }) = instance.find_actor(id) else {
        return;
    };
    let timeline = timeline.clone();
    let now = Instant::now();
    let on_its_way = |task: &crate::server::task::QueuedTask| {
        task.from_actor_id == id
            && task.point > now
            && matches!(&task.data, QueuedTaskData::CastAction { request, .. }
                if timeline.is_autoattack(request.action_id) && request.action_type == ActionType::Action)
    };
    if !instance.queued_tasks.iter().any(on_its_way) {
        return;
    }
    instance.queued_tasks.retain(|task| !on_its_way(task));
    if let Some(NetworkedActor::Npc { cast, .. }) = instance.find_actor_mut(id)
        && cast
            .as_ref()
            .is_some_and(|cast| timeline.is_autoattack(cast.action_id))
    {
        *cast = None;
    }
}

/// How long an NPC that lost its target waits before sheathing its weapon.
const NPC_SHEATHE_DELAY: Duration = Duration::from_secs(2);

/// How close (in yalms) a player has to come for an aggressive enemy to notice them: within its sight, a ±45° cone in
/// front of it, up to 15 yalms; all round within `AGGRO_PROXIMITY`. From Bob's Chronofoil captures (98 enemies that
/// came at him on their own: 2-18 yalms, median 9; every one from behind was within about 11.)
const AGGRO_RANGE: f32 = 15.0;
/// How close an aggressive enemy notices players whichever way it faces.
const AGGRO_PROXIMITY: f32 = 11.0;
/// Half the width of an aggressive enemy's sight, in radians (45°.)
const AGGRO_SIGHT_HALF_ANGLE: f32 = PI / 4.0;

/// Aggressive enemies ignore players this many levels or more above them: on retail they still came at Bob 7 and 8
/// levels above them, never 9 or more (195 close passes.)
const AGGRO_LEVEL_GAP: u8 = 9;

/// How fast enemies move, in yalms a second: walking about while idle, and running (chasing, going home.) Retail's
/// ActorMove speed byte is this in tenths (20 and 60), Bob's Chronofoil captures.
const NPC_WALK_SPEED: f32 = 2.0;
pub const NPC_RUN_SPEED: f32 = 6.0;
/// An enemy's cast bar is this much shorter than the action's cast time, which it still lands at: retail's ActorCast
/// carried the Action sheet's time minus 0.3 s for 99 % of 8,392 enemy casts (Bob's Chronofoil captures.)
pub const NPC_CAST_BAR_SHORTER_BY: f32 = 0.3;

/// The cast time an NPC's ActorCast shows for an action taking `cast_time` seconds.
pub fn npc_cast_bar_time(cast_time: f32) -> f32 {
    if cast_time > NPC_CAST_BAR_SHORTER_BY {
        cast_time - NPC_CAST_BAR_SHORTER_BY
    } else {
        cast_time
    }
}

/// In an NPC's `timeline_hp_done`: it has struck its pose this fight (`TimepointData::Pose`.) The other bits are its
/// timeline's points, by index.
pub(crate) const POSED: u64 = 1 << 63;
/// A pose's NpcYell carries a number under this after the line (retail's 24: 0 to 98, no two alike but three.)
const POSE_ROLLS: u32 = 100;

/// Whether a pose that has come due is struck: the first of a fight is, and no other (`done` is the NPC's
/// `timeline_hp_done`, cleared as a fight begins.)
pub(crate) fn strike_pose(done: &mut u64) -> bool {
    if *done & POSED != 0 {
        return false;
    }
    *done |= POSED;
    true
}

/// Whether an NPC first seen hurt at `since` (never, if `None`) has been so for `seconds` (`Timepoint::struck_for`.)
pub(crate) fn struck_for(since: Option<Instant>, now: Instant, seconds: f32) -> bool {
    since.is_some_and(|since| now.duration_since(since).as_secs_f32() >= seconds)
}

/// What a pose sends: its line (NpcYell, under `name_id`) and the line's action timeline, from the NPC.
pub(crate) fn pose_messages(
    actor_id: ObjectId,
    name_id: u32,
    line: kawari::common::PoseLine,
    roll: u32,
) -> [FromServer; 2] {
    [
        FromServer::PacketSegment(
            ServerZoneIpcSegment::new(ServerZoneIpcData::NpcYell {
                object_id: ObjectTypeId {
                    object_id: actor_id,
                    object_type: ObjectTypeKind::None,
                },
                name_id,
                npc_yell_id: line.yell,
                param1: roll,
                param2: 0,
                param3: 0,
                param4: 0,
            }),
            actor_id,
        ),
        FromServer::ActorControl(
            actor_id,
            ActorControlCategory::PlayActionTimeline {
                timeline_id: line.timeline,
            },
        ),
    ]
}

/// How much of a second one behaviour tick is (`SERVER_TICK_MILLISECONDS`.)
pub const BEHAVIOR_TICK_SECONDS: f32 = 0.5;

/// Seconds in `BEHAVIOR_TICK_SECONDS`, to the nearest.
pub(crate) fn in_ticks(seconds: f32) -> i64 {
    (seconds.max(0.0) / BEHAVIOR_TICK_SECONDS).round() as i64
}

/// One tick on a timeline's clock, unless it stands still for some yet (`Instance::timeline_stopped`), which is then one
/// tick less.
fn advance_clock(position: &mut i64, stopped: Option<&mut i64>) {
    match stopped {
        Some(ticks) if *ticks > 0 => *ticks -= 1,
        _ => *position += 1, // NOTE: change if the length of a server tick changes
    }
}

/// How far (in yalms) an enemy will chase from where it spawned before giving up, going home and healing up.
/// TODO: per enemy, from Kawari Recorder's "World" recording (gave up at ~N yalms from spawn.)
const LEASH_DISTANCE: f32 = 40.0;
/// How many behaviour ticks (half a second each) an NPC waits at a wall (or a drop) before walking on along its path,
/// as party bots do (`party_bot::WALL_PATIENCE`, 2 s). Yda stood 16 yalms from the beast she was sent after for the rest
/// of Brotherly Love's battle (Bob's bundles 20261030-110117 and -110334): her path ended where the navmesh did, the
/// rest went straight, and the collision stopped every step of it; with the path never used up she never planned
/// another. Retail's NPCs aren't held up like that: its server walks them on the navmesh alone. Open-world enemies too
/// (a Ziz in the North Shroud stood 8.5 yalms short of the player it was after, never attacking, for as long as he
/// watched: Bob's bundle 20261101-215226). Out there a path keeps to the navmesh but for at most its last
/// `MAX_OFF_MESH_GAP` yalms (where there's no mesh to the one it's after), so walking on keeps them to where the
/// navmesh says they can go, not through the world's walls or off its cliffs.
const NPC_WALL_PATIENCE_TICKS: u32 = 4;

/// How long (in behaviour ticks) an enemy goes without reaching the one it's after, who's beyond `LEASH_DISTANCE` of
/// its home, before giving up: 7 s, the shortest chase before retail's enemies gave up (Bob's Chronofoil captures.)
const GIVE_UP_UNREACHED_TICKS: i64 = 14;

/// How close to home an enemy that gave up has to get before it pays attention again.
const HOME_DISTANCE: f32 = 3.0;
/// An NPC this close (yalms, across the ground) to the spot it walks to has got there.
const ARRIVE_DISTANCE: f32 = 0.5;
/// Path points closer than this (yalms, across the ground) to where an NPC stands are where it already is.
const MIN_STEP: f32 = 0.05;
/// A path that ends less than this much nearer (yalms, across the ground) to an NPC's spot than where it stands gets it
/// no closer: it has arrived.
const NO_CLOSER_MARGIN: f32 = 0.1;
/// How long an open-world NPC leaves alone someone it couldn't get to (no navmesh path, or one that gets it no closer):
/// the Brass Blade at Scorpion Crossing kept noticing a monster it couldn't reach, walked back to its post, noticed it
/// again, and stepped between its post (off the navmesh) and the mesh's edge every half second (Bob's bundle of
/// 2026-10-25.)
const UNREACHABLE_FOR: Duration = Duration::from_secs(60);

/// Whether an open-world NPC still leaves alone someone it couldn't get to (`UNREACHABLE_FOR`): until its time is up,
/// unless it's been hurt since (its HP, `hp_now`, under what it had then, `hp_then`) or is gone. Hurt, it fights back:
/// Bob's marks of 2026-12-10 in Western La Noscea (1359, server capture zone-1796928844, "enemies not aggrosing when
/// attacked a complete regression of basic enemy havior", "enemy didn't attack just stayed in place as I killed
/// them"): 3957875862 lost him while he flew and took his Aero 30 s later without a move, and 1974890513, stopped a
/// rise short of him, stood while he killed it.
fn still_left_alone(now: Instant, until: Instant, hp_then: u32, hp_now: Option<u32>) -> bool {
    until > now && hp_now.is_some_and(|hp| hp >= hp_then)
}

/// The distance between two points across the ground: the navmesh's heights are a little off the NPCs' (a quarter
/// yalm on a flat test mesh), so a path to where it stands starts that far above it.
fn flat_distance(a: Vec3A, b: Vec3A) -> f32 {
    Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length()
}
/// How far an open-world enemy steps down off a ledge (yalms; a guess): it doesn't throw itself off a cliff after
/// someone, as retail's keep to their navmesh. Bots, pets and everyone in duties go down as far as a player would.
const OPEN_WORLD_MAX_DROP: f32 = 3.0;

/// The most a walker held up at a wall goes up in one step where only the navmesh has ground (`up_the_navmesh`),
/// yalms: half a second's run up the steepest bank it's been seen to take, and some. Retail's lancer rose 1.4 yalms in
/// 1.2 across (Every Little Thing She Does Is Magitek, three runs.)
const NAVMESH_RISE: f32 = 4.0;

/// Where a walker held up at `here`, with no floor of the collision to go on to (`past_a_wall`), goes on to all the
/// same: the navmesh's ground where its path leads (`ground`: `Navmesh::ground_under` its path's next point), unless
/// a gimmick the director put up is between (`sealed`), it's more than `NAVMESH_RISE` up, or more than `max_drop`
/// down.
///
/// The collision takes a bank steeper than the zone's slope limit for a wall and has no floor on it; Recast makes
/// ground of it where each cell is no more than a step over the last, which is how retail's navmesh takes its NPCs up
/// one. In Every Little Thing She Does Is Magitek the reaper stands on a rise (3.3 over the enemies' -0.3): retail's
/// lancer ran straight up its bank to it in three runs, from 1.1 to 2.5 in 1.2 yalms; Kawari's, its path up the same
/// bank, stood at the foot of it for the whole battle, the only one of the six with a reason to go up (Bob's marks of
/// 2026-11-14: "still getting stuck on the wall ... he is the only one doing it").
pub fn up_the_navmesh(
    ground: Option<Vec3A>,
    sealed: bool,
    here: Vec3A,
    max_drop: f32,
) -> Option<Vec3A> {
    let ground = ground?;
    (!sealed && ground.y <= here.y + NAVMESH_RISE && ground.y >= here.y - max_drop)
        .then_some(ground)
}

/// How far below its path a walker that goes anywhere (bots, pets, NPCs in duties) may step down: as far as its path
/// goes down, and this much more (a guess, the open world's.) Off the path's height it stopped there instead of
/// dropping, so it no longer fell where the collision has no floor under its way: Bob's Haukke Manor bundle of
/// 2026-11-02, where the tank bot and three enemies, cutting a corner of their path at (-32, 0, 45), stepped into the
/// sunken space beside it (floor at -3.2, no railing in Kawari's collision) and on down to the cellar 18.8 yalms under
/// the player, which on retail no one ever reached (four runs.)
pub const PATH_DROP_MARGIN: f32 = 3.0;

/// The deepest drop a walker going anywhere takes, stepping from `here` towards a point of its path at `along`.
pub fn path_max_drop(here: Vec3A, along: Vec3A) -> f32 {
    (here.y - along.y).max(0.0) + PATH_DROP_MARGIN
}

/// Where a walker held up by a wall at `here` goes on to, its patience run out, towards `along` (a point of its path):
/// there, on the floor no higher than a step over the higher of the two and no deeper than `max_drop` under `here`.
/// None where a gimmick the director put up stands between (`Collision::crosses_sealed`), or there's no such floor:
/// put on the path's height over a hole, it sank to the floor below the next tick; Bob's Haukke Manor bundle
/// 20261103-051833, where bots and enemies walked on past a shelf by the sunken space at (-32, 0, 45) and on down to
/// the cellar, as they did through the doors it shows shut.
pub fn past_a_wall(
    collision: &crate::collision::Collision,
    here: Vec3A,
    along: Vec3A,
    max_drop: f32,
) -> Option<Vec3A> {
    if collision.crosses_sealed(here, along) {
        return None;
    }
    let y = collision.floor(
        along.x,
        along.z,
        here.y.max(along.y) + collision.climb,
        here.y - max_drop,
    )?;
    Some(Vec3A::new(along.x, y, along.z))
}

/// One of a link family fighting (`link_target`.)
#[derive(Clone, Copy)]
pub struct LinkMember {
    pub family: u8,
    pub position: Vec3A,
    pub target: ObjectId,
}

/// Whom an NPC of link family `family` (SpawnNpc's `link_family`, 0 none) at `position` joins, pulled with its family:
/// the target of the nearest of its family fighting within `range` yalms (`link_range`), while fewer than `max_links`
/// others (`max_links`) besides the first are fighting. Retail's linked enemies (the client draws the lines between them)
/// all went for the party at the same moment: Castrum Meridianum's two families by the first boss, five (limit 4,
/// range 50) at 33.8 s and six (limit 5) at 41.0 s (Bob's Chronofoil capture 281f92fb); Kawari's had to be pulled one by
/// one (Bob's marks of 2026-11-23, "I had to manually aggro each so the tether didn't work as intended".)
pub fn link_target(
    fighting: &[LinkMember],
    family: u8,
    range: u8,
    max_links: u8,
    position: Vec3A,
) -> Option<ObjectId> {
    if family == 0 {
        return None;
    }
    let family_fighting: Vec<&LinkMember> = fighting
        .iter()
        .filter(|member| member.family == family)
        .collect();
    // The first, and up to `max_links` others (0: no limit given.)
    if max_links != 0 && family_fighting.len() > max_links as usize {
        return None;
    }
    family_fighting
        .into_iter()
        .filter(|member| Vec3A::distance(member.position, position) <= range as f32)
        .min_by(|a, b| {
            Vec3A::distance(a.position, position).total_cmp(&Vec3A::distance(b.position, position))
        })
        .map(|member| member.target)
}

/// Whether the navmesh lets a walker held up by a wall at `here` go on past it to `to`: when there's navmesh at `to`,
/// only if the navmesh joins the two directly (a path no longer than twice the distance and 2 yalms, ending there): a
/// wall in the collision the navmesh doesn't have (a bump, a gimmick the director hasn't touched). One the navmesh goes
/// round, or keeps apart, is a real wall, and it stays one: Bob's mark of 2026-11-22 in Castrum Meridianum, "allies and
/// boss left the damn arena": dodging out past the Magitek Vanguard F-1's ring, three bots walked through his arena's
/// side after their 2 s and he followed them, again and again. Where there's no navmesh at `to` (a path's tail past
/// where the navmesh ends: Yda's in Brotherly Love), it goes on as before.
pub fn navmesh_lets_past(navmesh: &crate::navmesh::Navmesh, here: Vec3A, to: Vec3A) -> bool {
    if !navmesh.is_available() || navmesh.ground_under(to).is_none() {
        return true;
    }
    joins_directly(here, to, &navmesh.calculate_path(here, to, 0.0))
}

/// Whether the navmesh's `path` from `here` to `to` joins them directly: it ends there, and is no longer than twice the
/// distance and 2 yalms (`navmesh_lets_past`.)
pub fn joins_directly(here: Vec3A, to: Vec3A, path: &[Vec3A]) -> bool {
    let Some(end) = path.last() else {
        return false;
    };
    let mut length = 0.0;
    let mut from = here;
    for point in path {
        length += Vec3A::distance(from, *point);
        from = *point;
    }
    flat_distance(*end, to) <= NAVMESH_PAST_END && length <= flat_distance(here, to) * 2.0 + 2.0
}

/// How near (yalms) the navmesh's path past a wall has to end to where the walker would go (`navmesh_lets_past`.)
const NAVMESH_PAST_END: f32 = 1.0;

/// How near (yalms) where it's going a way has to end to get there (`straight_on`, `by_the_footsteps`): the navmesh
/// keeps a walker's width from walls, and someone standing against one is that much off it.
const WAY_REACHES: f32 = 2.0;

/// Whether a walker can go straight on from `from` to `to` over the zone's collision, as a player would walk it
/// (`Collision::walk`): it gets within `WAY_REACHES` of `to`. Without a collision, it can.
///
/// Where the navmesh stops short of where a walker in a duty is going (Detour's partial path: no way there on it), it
/// went straight on, however far and through whatever was there (`MAX_OFF_MESH_GAP` is endless in content: the
/// navmesh has holes the arenas don't). Through a wall that was forever: Bob's mark of 2026-11-24 in the Praetorium,
/// "Orra Fenra never cleared the exit of the walkway and is now broken" (in combat, "they go pure stupid and ... run at
/// a wall forever"): the tank bot outside the walkway and an enemy inside, 7 yalms apart, each went at the other
/// through the wall between them for two minutes. It goes straight on only where it can.
pub fn straight_on(
    collision: Option<&crate::collision::Collision>,
    from: Vec3A,
    to: Vec3A,
    max_drop: f32,
) -> bool {
    match collision {
        Some(collision) => flat_distance(collision.walk(from, to, max_drop).at, to) <= WAY_REACHES,
        None => true,
    }
}

/// Whether someone standing at `from` has a target at `to` in reach and in sight.
fn reaches_from(
    collision: Option<&crate::collision::Collision>,
    from: Vec3A,
    to: Vec3A,
    reach: f32,
) -> bool {
    Vec3A::distance(from, to) <= reach && in_sight(collision, from, to)
}

/// A walker's way from `a` to `b` for `by_the_footsteps`: the navmesh's path when it gets there, or as far as it goes
/// and then straight on where the collision lets it walk (`straight_on`); None where neither does.
pub fn walkers_way(
    navmesh: &crate::navmesh::Navmesh,
    collision: Option<&crate::collision::Collision>,
    a: Vec3A,
    b: Vec3A,
) -> Option<Vec<Vec3A>> {
    let (mut corners, short) = navmesh.find_path(a, b);
    let end = corners.last().copied().unwrap_or(a);
    if !corners.is_empty() && !short && flat_distance(end, b) <= WAY_REACHES {
        return Some(corners);
    }
    straight_on(collision, end, b, path_max_drop(end, b)).then(|| {
        corners.push(b);
        corners
    })
}

/// How many of its player's footsteps nearest it a bot tries to get to (`by_the_footsteps`.)
const FOOTSTEP_JOIN_TRIES: usize = 6;

/// A party bot's way to `goal` where it has none of its own, the way its player walked (`trail`, their footsteps,
/// oldest first; `Instance::footsteps`): to the nearest footstep it has a way to, along the footsteps (on or back) to
/// the one nearest `goal`, and on to `goal` if there's a way from there. `way(a, b)` is a walker's way from `a` to `b`
/// (the corners after `a`), or None. None when it gets to none of the footsteps, or would end no nearer `goal` than it
/// is. The ground its player crossed is ground the client let them cross: a bot cut off from whom it fights (the
/// Praetorium's walkway and the ground outside it, Bob's mark of 2026-11-24) goes round by where they went, as it does
/// out of combat (`party_bot::along_the_trail`).
pub fn by_the_footsteps(
    trail: &[Vec3A],
    here: Vec3A,
    goal: Vec3A,
    mut way: impl FnMut(Vec3A, Vec3A) -> Option<Vec<Vec3A>>,
) -> Option<VecDeque<Vec3A>> {
    let (to_goal, _) = trail
        .iter()
        .enumerate()
        .map(|(index, step)| (index, flat_distance(*step, goal)))
        .min_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))?;
    let mut nearest: Vec<usize> = (0..trail.len()).collect();
    nearest.sort_by(|a, b| {
        flat_distance(trail[*a], here)
            .total_cmp(&flat_distance(trail[*b], here))
            .then(b.cmp(a))
    });
    let (join, to_join) = nearest
        .into_iter()
        .take(FOOTSTEP_JOIN_TRIES)
        .find_map(|index| way(here, trail[index]).map(|corners| (index, corners)))?;
    let steps: Vec<Vec3A> = if join <= to_goal {
        trail[join..=to_goal].to_vec()
    } else {
        trail[to_goal..=join].iter().rev().copied().collect()
    };
    let last = trail[to_goal];
    let on = way(last, goal);
    if on.is_none() && flat_distance(last, goal) + WAY_REACHES >= flat_distance(here, goal) {
        return None;
    }
    let mut path: VecDeque<Vec3A> = VecDeque::new();
    for point in to_join
        .into_iter()
        .chain(steps)
        .chain(on.into_iter().flatten())
    {
        if path
            .back()
            .is_none_or(|previous: &Vec3A| flat_distance(*previous, point) >= MIN_STEP)
        {
            path.push_back(point);
        }
    }
    Some(path)
}

/// How near (yalms) an NPC that fights from a spot (`Timeline::fights_from`) has to be to it to stand there: retail's
/// Magitek Vanguard F-1 stood within a few centimetres of its arena's middle.
const FIGHTS_FROM_ARRIVE: f32 = 0.5;

/// Where an NPC fighting someone stays (`Timeline::fights_from`), if it holds a spot.
pub fn holds_spot(timeline: &kawari::common::Timeline, target: &NpcTarget) -> Option<Vec3A> {
    match (timeline.fights_from, target) {
        (Some(spot), NpcTarget::Actor(_)) => Some(Vec3A::from_array(spot)),
        _ => None,
    }
}

/// Whether an NPC at `from` sees whom it's after at `to`, on its instance's `collision` (`Collision::sees`): through a
/// wall, a floor or a door the director shut, it doesn't act on them; it walks on until it does. Without a collision
/// (not made yet) it sees everyone. Bob's Haukke Manor bundles 20261103-051638 and -051833: bots and enemies attacked
/// through walls.
pub fn in_sight(collision: Option<&crate::collision::Collision>, from: Vec3A, to: Vec3A) -> bool {
    collision.is_none_or(|collision| collision.sees(from, to))
}
/// NPC actions that leap their user to its target, how long after the hit it lands (seconds) and how far short of the
/// target's middle (yalms). Retail's Duty Support
/// Marauder opens a pull with 29291 from about 10 yalms off: the hit (a 1.1 s lock), then 0.58 s later ActorControl
/// 239 (`SnapNextMove`) and an ActorMove (speed 60) to beside its target, three times out of three in Bob's Copperbell
/// Mines capture (bd298651 visit 0.5, 2026-10-25). Kawari sent the hit and left him where he was, so the client played
/// the leap and put him back: "he jumps to the enemy and teleports back" (Bob, 2026-10-26.)
/// He landed 1.1, 2.1 and 2.4 yalms short. X'rhun's 7877 (The Crimson Duelist, quest battle 161, BNpcBase 6798: the Red
/// Mage's Corps-a-corps) the same way 0.44 to 0.46 s after the hit, nine times of nine, 0.65 to 1.1 yalms short but for
/// one who had moved (Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
pub const NPC_LEAPS: [(u32, f32, f32); 2] = [(29291, 0.58, 2.0), (7877, 0.45, 1.0)];
/// The landing's ActorMove speed byte (retail's.)
const LEAP_MOVE_SPEED: u8 = 60;
/// How long after its cast ends an NPC keeps the facing it cast with (seconds): its hit goes out the tick after, and
/// turning back to its target in between swung Kottos' Catapult the tank's way (Bob's bundle of 2026-10-26.)
const KEEP_CAST_FACING: f32 = 0.6;
/// How many NPCs that can't wander an instance logs (the rest are only counted.)
const STUCK_WANDERERS_LOGGED: usize = 5;

/// A timeline action an NPC is walking into reach to use (`TimepointData::Action`'s `reach`): retail's Notorious Biggs
/// boss left the fighter it fought, walked 3.4-4.1 s to whoever its 1068 was for and cast it from 9.1-10.5 yalms (Bob's
/// Chronofoil captures 689b15da, da424662, 898dd0b9: four runs.) While it's walking it neither auto-attacks nor
/// uses the rest of its timeline, which comes once it's done, as after a cast.
#[derive(Debug, Clone)]
pub struct PendingAction {
    /// The timepoint's action.
    pub data: TimepointData,
    /// Whom it's for (chosen when it came due: `TimepointTarget::Other` picks once.)
    pub on: ObjectId,
    /// How near it has to be (yalms, centre to centre.)
    pub reach: f32,
    /// When it came due.
    pub since: Instant,
}

/// How long an NPC keeps walking to use a timeline action before it gives it up (whom it's for out of its way: rooted,
/// or always running off.) Retail's walks took 3.4-4.1 s.
const PENDING_ACTION_PATIENCE: Duration = Duration::from_secs(10);

/// How far past its own edge an enemy swings (`reach_from_edge`.)
const SWINGS_PAST_ITS_EDGE: f32 = 2.5;

/// How far (centre to centre) a big enemy swings from, standing, when its timeline doesn't say (`attack_range` is the one
/// for everyone, 5 yalms): `SWINGS_PAST_ITS_EDGE` past its hitbox. Retail's furthest swings at someone standing still, 98 of
/// 100, were 2.5 to 4.1 yalms past the edges of fourteen enemies of 1.5 to 5.25 yalms (Bob's Chronofoil captures, 15 to 200
/// swings each: the Navel (Hard)'s Titan, 5.25, from 8.0; the Bowl of Embers (Hard)'s Ifrit, 5.0, from 8.0.) At 5 from his
/// middle Titan walked onto his tank, inside him, and his cones went wherever the tank's next step was (2027-01-01.)
pub fn reach_from_edge(attack_range: f32, hitbox: f32) -> f32 {
    if attack_range == kawari::common::MINIMUM_PATHFINDING_DISTANCE {
        attack_range.max(hitbox + SWINGS_PAST_ITS_EDGE)
    } else {
        attack_range
    }
}

/// How near (centre to centre) an NPC with this `attack_range` gets to a target with a hitbox of `target_hitbox`:
/// its range is measured to a player-sized target (as the timelines' were, from where retail's stopped), and a bigger
/// one is reached that much sooner, from its edge. Retail's Notorious Biggs escort stopped 3.0-3.7 yalms from the
/// small enemies and 5.5-5.7 from the big ones (1655, 1657), and the fighter and conjurer likewise (Bob's Chronofoil
/// captures 689b15da, da424662, 898dd0b9: four runs); Kawari's stood 3.5 from both.
pub fn reach_for_size(attack_range: f32, target_hitbox: Option<f32>) -> f32 {
    let player = crate::server::action::PLAYER_HITBOX_RADIUS;
    attack_range + target_hitbox.map_or(0.0, |radius| (radius - player).max(0.0))
}

/// An NPC at `here` walking to use a timeline action (`pending`): the action and whom it's for once they're within its
/// reach (it's no longer pending then); nothing while it's still on its way. It gives up (no longer pending, nothing to
/// use) when they're gone or it has walked for `PENDING_ACTION_PATIENCE`.
pub fn pending_action_ready(
    pending: &mut Option<PendingAction>,
    here: Vec3A,
    positions: &HashMap<ObjectId, Vec3A>,
) -> Option<(TimepointData, ObjectId)> {
    let waiting = pending.as_ref()?;
    let there = positions.get(&waiting.on).copied();
    if there.is_some_and(|at| Vec3A::distance(here, at) <= waiting.reach) {
        let done = pending.take()?;
        return Some((done.data, done.on));
    }
    if there.is_none() || waiting.since.elapsed() >= PENDING_ACTION_PATIENCE {
        *pending = None;
    }
    None
}

/// The range of an action the Action sheet gives as -1: its user's weapon's, a melee one's (yalms.)
const WEAPON_RANGE: f32 = 3.0;
/// How much further than an action's range, edge to edge, an NPC still uses it (yalms): where it stops isn't exact.
const ACTION_RANGE_SLACK: f32 = 1.0;

/// Whether a pull-relative timeline's action on someone else is left out because they're beyond the action's own
/// range (the Action sheet's, between the two hitboxes' edges as the client measures it; -1 is a weapon's reach, 0 an
/// action centred on its user, which has no such range) or out of sight. These actions were used on their second
/// "whether in reach or not": an enemy lancer that a wall kept 33 yalms from the reaper it was sent after used its
/// weaponskills (range 3) on it from there, facing the wall (Every Little Thing She Does Is Magitek, Bob's marks of
/// 2026-11-14: "Eques is attacking something but he's facing the wall?"); retail's used every one from 4.5 yalms
/// (three runs). A boss's spell on a tank who has stepped back still comes: its range is the spell's.
pub fn out_of_action_range(
    range: i8,
    distance: f32,
    own_hitbox: f32,
    target_hitbox: f32,
    in_sight: bool,
) -> bool {
    if range == 0 {
        return false;
    }
    let range = if range < 0 {
        WEAPON_RANGE
    } else {
        range as f32
    };
    !in_sight || distance > range + own_hitbox + target_hitbox + ACTION_RANGE_SLACK
}

/// The entries of an enemy's rotation it can use on its target from where it stands, `distance` yalms off (flat,
/// centre to centre): those whose Action-sheet range reaches, between the hitboxes' edges (`out_of_action_range`).
/// Retail's wavetooth Sahagin cast 2214 (range 25) at its target from 18 to 21 yalms as it came, standing for each
/// cast and walking on to its target after (Bob's Chronofoil captures 2f153964 and a992d4c2, The Whorleater (Hard));
/// Kawari's walked all the way to the tank first. A heal goes on its own side, not on that target, so it stays; a
/// `Rotation::ring` keeps its order, its next step waiting till it reaches (`ring_reaches`.)
pub(crate) fn reaching_rotation(
    rotation: &kawari::common::Rotation,
    mut range_of: impl FnMut(u32) -> i8,
    distance: f32,
    own_hitbox: f32,
    target_hitbox: f32,
) -> kawari::common::Rotation {
    let mut reaching = rotation.clone();
    reaching.actions.retain(|entry| {
        if entry.heals_below.is_some() {
            return true;
        }
        let range = range_of(entry.action);
        // (0: centred on itself, nothing to reach; -1: a weapon's, its attack range.)
        range > 0 && !out_of_action_range(range, distance, own_hitbox, target_hitbox, true)
    });
    reaching
}

/// Whether a ring's step chosen from out of its attack range (`reaching_rotation`) can be used from there: X'rhun cast at
/// the summoner from 18.5 yalms, then leapt in with 7877 (The Crimson Duelist, Bob's Chronofoil capture 5f05f877.)
pub(crate) fn ring_reaches(
    rotation: &kawari::common::Rotation,
    action: u32,
    range: i8,
    distance: f32,
    own_hitbox: f32,
    target_hitbox: f32,
) -> bool {
    rotation.actions.iter().any(|entry| entry.action == action)
        || range > 0 && !out_of_action_range(range, distance, own_hitbox, target_hitbox, true)
}

/// Whether an NPC that would auto-attack now does: not one whose director has stopped them
/// (`director:hold_attacks`.) Cape Westwind's boss swung at whoever stood by him while he knelt with the four out
/// (eight times in 21 s, Bob's mark of 2026-11-18: "boss is using melee when he shouldn't"); retail's never did
/// there or in his last part.
pub(crate) fn auto_attacks(held: bool) -> bool {
    !held
}

/// Whether an NPC is spawned onto a layout object (`SpawnNpc::gimmick_id`), and so stays as that object is.
pub(crate) fn attached_to_layout(actor: &NetworkedActor) -> bool {
    matches!(actor, NetworkedActor::Npc { spawn, .. } if spawn.gimmick_id != 0)
}

/// Whom an NPC is after and where they stand (`place_of`), for one that plans no way to them (`stays_put`.)
pub(crate) fn target_place(
    actor: &NetworkedActor,
    place_of: impl Fn(ObjectId) -> Option<Vec3A>,
) -> Option<(ObjectId, Vec3A)> {
    match actor {
        NetworkedActor::Npc {
            navmesh_target: Some(NpcTarget::Actor(target)),
            ..
        } => place_of(*target).map(|position| (*target, position)),
        _ => None,
    }
}

/// Whether an NPC never moves or turns: one on a layout object (`attached_to_layout`), or one whose timeline says so
/// (`Timeline::fixed`.)
pub(crate) fn stays_put(actor: &NetworkedActor) -> bool {
    attached_to_layout(actor)
        || matches!(actor, NetworkedActor::Npc { timeline, .. } if timeline.fixed)
}

/// An NPC beginning a cast turns to it: an ActorMove where it stands with the cast's facing, as retail sends with
/// each of a boss's ActorCasts (Cape Westwind's, Bob's Chronofoil capture 178b0de0 of 2026-11-18: one with every
/// cast, same position, new rotation.) With every one: the first version sent it only when the NPC's facing
/// differed, and by then the cast had already been given to the NPC as its facing, so none ever went out (Bob's
/// next test: "attack still doesn't perfectly align with aoe"; no ActorMove with any of 28874's four casts.) The cast's own rotation only aims the marker; the body turned only if the
/// walk happened to turn it, and one kept where it stands (`root_bnpc`: Cape Westwind's boss while the four are out)
/// never did, so his 28874's marker lay towards the player while he swung where he'd been left facing (Bob's mark,
/// 2026-11-18: "he is showing his boss aoe in the right spot then shooting it in the wrong spot".)
pub(crate) fn face_for_cast(
    network: &mut NetworkState,
    instance: &mut Instance,
    id: ObjectId,
    rotation: f32,
) {
    // (Not one that stays put: `stays_put`.)
    if instance.find_actor(id).is_some_and(stays_put) {
        return;
    }
    let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor_mut(id) else {
        return;
    };
    spawn.common.rotation = rotation;
    let position = spawn.common.position;
    network.send_in_range_instance(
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

/// Whether an NPC's chosen rotation action (`cast_time` in ms) begins this tick: not a cast on a tick it took a step
/// (the step's ActorMove went out with it and the client walked it into its cast bar), but the next, standing, as
/// retail's casters had stopped first. Instant ones go at once.
pub(crate) fn begins_now(stepped: bool, cast_time: u32) -> bool {
    !stepped || cast_time == 0
}

/// Whether an NPC stays where it is this tick: held by its director or an action's lock (`busy_bnpc`, `root_bnpc`,
/// `action::stand_through_lock`) or a status, or in a cast (`cast`: when its bar ends, and whether it's an
/// auto-attack, whose swing holds no one) and `KEEP_CAST_FACING` after it. Both passes ask: the one that moves it,
/// and the one that takes it further along its path for the next tick. Only the first did until 2026-11-18, so an
/// NPC held for a few seconds had its whole path behind it when it was let go and covered it in one ActorMove: Cape
/// Westwind's boss, 5.5 s after beginning 28868 in the middle, was on the player's own spot 13.9 yalms away (Bob's
/// mark: "still teleporting to ring end and ring center".)
pub(crate) fn stands_still(held: bool, cast: Option<(Instant, bool)>, now: Instant) -> bool {
    held || cast.is_some_and(|(until, autoattack)| {
        let keep = if autoattack { 0.0 } else { KEEP_CAST_FACING };
        until + Duration::from_secs_f32(keep) > now
    })
}

/// Whether an instance's NPCs act with no navmesh (`npc_behavior`): in a duty (its ContentFinderCondition) they do.
pub fn runs_without_navmesh(content_finder_condition_id: u16) -> bool {
    content_finder_condition_id != 0
}

/// Updates NPCs in this instance.
pub fn npc_behavior(
    network: Arc<Mutex<NetworkState>>,
    game_data: Arc<Mutex<GameData>>,
    instance: &mut Instance,
    haters: &mut HashMap<ObjectId, Vec<ObjectId>>,
) {
    // Without a navmesh, the open world's NPCs stand still (they'd walk through its walls and off its cliffs); a
    // duty's fight goes on, walking straight (`Navmesh::find_path`). Bob's mark of 2026-12-10 in The Whorleater (Hard):
    // kawari-navimesh couldn't build its barge (no list.pcb), and from the pull on neither Leviathan nor the seven bots
    // did anything ("this fight is well and thuroughly broken like nothing before").
    if instance.enemy_ai_disabled
        || (!instance.navmesh.is_available()
            && !runs_without_navmesh(instance.content_finder_condition_id))
    {
        return;
    }
    // Before the duty begins, or while a player a director moved is still arriving, everyone waits
    // (`Instance::everyone_waits`.)
    let everyone_waits = instance.everyone_waits();

    let mut actor_moves = Vec::new();
    let mut target_actor_pos = HashMap::new();
    let enemies = instance.find_possible_enemies();
    let untargetable = unnoticed(instance);
    let now = Instant::now();
    let paralysis_locked: HashSet<ObjectId> = instance
        .actors
        .keys()
        .filter(|id| instance.paralysis.locked(**id, now))
        .copied()
        .collect();
    // Players on a mount: no one attacks them until they get off. Retail's ambush in Bob's capture 1fac2416 (a quest's
    // EVENTRANGE ridden into, mounted): its enemies came out at once, and the first of them acted 2.4 s after he got off,
    // 5.3 s after they came; none touched him meanwhile. Kawari's hit the mounted player half a second after they came
    // (Bob's bundle 20261110-120801, By the Lights of Ishgard.)
    let mounted_players: HashSet<ObjectId> = instance
        .actors
        .iter()
        .filter(|(_, actor)| {
            matches!(actor, NetworkedActor::Player { .. })
                && actor.get_common_spawn().mode == kawari::common::CharacterMode::Mounted
        })
        .map(|(id, _)| *id)
        .collect();
    // Those in a granite gaol: an enemy turns to whoever it hates most of the rest, and with no one else it neither swings
    // nor acts (`modifiers::in_a_gaol`: the Navel (Hard)'s Titan at the Sage once his Paladin was in one, and at no one for
    // 19 s with both.)
    let gaoled: HashSet<ObjectId> = instance
        .actors
        .iter()
        .filter(|(_, actor)| actor.status_effects().is_some_and(modifiers::in_a_gaol))
        .map(|(id, _)| *id)
        .collect();
    let levels: HashMap<ObjectId, u8> = instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, actor)| (*id, actor.get_common_spawn().level))
        .collect();
    // Everyone's health in %, for rotations that wait for a target (or themselves) to be low.
    let health_percent: HashMap<ObjectId, f32> = instance
        .actors
        .iter()
        .filter(|(_, actor)| {
            matches!(
                actor,
                NetworkedActor::Player { .. } | NetworkedActor::Npc { .. }
            )
        })
        .map(|(id, actor)| {
            let common = actor.get_common_spawn();
            let percent = if common.max_health_points == 0 {
                100.0
            } else {
                common.health_points as f32 * 100.0 / common.max_health_points as f32
            };
            (*id, percent)
        })
        .collect();
    // Each side's living battle NPCs by BNpcBase, one of each (the lowest layout ID), for rotation entries used
    // `on_ally` (the Akoman's drain on a yodomi, quest battle 17): (hostile, base) -> (layout, actor). The side is
    // the battalion's (at war with the players' or not, `action::at_war`), not the HOSTILE flag, which allies have too.
    let players_enemies = game_data
        .lock()
        .get_battalion_enemies(crate::server::action::PLAYER_BATTALION);
    let mut allies_by_base: HashMap<(bool, u32), (u32, ObjectId)> = HashMap::new();
    // And each living battle NPC's side, layout ID and health in %, lowest layout ID first, for entries with
    // `ally_hp_below`.
    let mut side_health: Vec<(bool, u32, ObjectId, f32)> = Vec::new();
    for (id, actor) in &instance.actors {
        if let NetworkedActor::Npc { spawn, .. } = actor
            && matches!(spawn.common.object_kind, ObjectKind::BattleNpc(_))
            && spawn.common.health_points > 0
        {
            let hostile = crate::server::action::at_war(&players_enemies, actor);
            side_health.push((
                hostile,
                spawn.common.layout_id,
                *id,
                spawn.common.health_points as f32 * 100.0
                    / spawn.common.max_health_points.max(1) as f32,
            ));
            let key = (hostile, spawn.common.base_id);
            let layout = spawn.common.layout_id;
            if allies_by_base
                .get(&key)
                .is_none_or(|(existing, _)| layout < *existing)
            {
                allies_by_base.insert(key, (layout, *id));
            }
        }
    }
    side_health.sort_by_key(|(_, layout, _, _)| *layout);
    // Every battle NPC's hitbox bigger than a player's: one going for it stops that much further off
    // (`reach_for_size`.)
    let big_hitboxes: HashMap<ObjectId, f32> = instance
        .actors
        .iter()
        .filter_map(|(id, actor)| match actor {
            NetworkedActor::Npc { timeline, .. }
                if timeline.hitbox_radius > crate::server::action::PLAYER_HITBOX_RADIUS =>
            {
                Some((*id, timeline.hitbox_radius))
            }
            _ => None,
        })
        .collect();
    // Everyone's position, for NPCs told to stay near someone (the director's `keep_near`.)
    let positions: HashMap<ObjectId, Vec3A> = instance
        .actors
        .iter()
        .filter(|(_, actor)| {
            matches!(
                actor,
                NetworkedActor::Player { .. } | NetworkedActor::Npc { .. }
            )
        })
        .map(|(id, actor)| (*id, actor.get_common_spawn().position.0))
        .collect();
    // The players' positions, for an area an NPC aims at the nearest one (`TimepointFacing::Player`.)
    let player_positions: Vec<Vec3A> = instance
        .actors
        .values()
        .filter(|actor| {
            matches!(actor, NetworkedActor::Player { .. })
                && actor.get_common_spawn().health_points > 0
        })
        .map(|actor| actor.get_common_spawn().position.0)
        .collect();
    // And their health in %, for a rotation's heals (`RotationAction::heals_below`.)
    let players_health: Vec<(ObjectId, f32)> = instance
        .actors
        .iter()
        .filter(|(_, actor)| {
            matches!(actor, NetworkedActor::Player { .. })
                && actor.get_common_spawn().health_points > 0
        })
        .map(|(id, _)| (*id, health_percent.get(id).copied().unwrap_or(100.0)))
        .collect();
    // Who everyone is targeting, for NPCs placed behind the tank's target.
    let targets: HashMap<ObjectId, ObjectId> = instance
        .actors
        .iter()
        .filter(|(_, actor)| {
            matches!(
                actor,
                NetworkedActor::Player { .. } | NetworkedActor::Npc { .. }
            )
        })
        .map(|(id, actor)| (*id, actor.get_common_spawn().target_id.object_id))
        .filter(|(_, target)| target.is_valid())
        .collect();
    let mut gave_up = Vec::new();
    let in_content = instance.content_id != 0 || instance.content_finder_condition_id != 0;
    // In content an NPC that can't path to its target walks the rest of the way straight, however far: our navmesh has
    // holes the arenas don't, and an ally or add stuck at one stalls the whole battle (2026-10-16 bundle).
    let max_off_mesh_gap = if in_content {
        f32::INFINITY
    } else {
        MAX_OFF_MESH_GAP
    };

    let busy_now = Instant::now();
    instance.busy_npcs.retain(|_, until| *until > busy_now);
    let mut struck_since = std::mem::take(&mut instance.struck_since);
    let mut bots_going_to = std::mem::take(&mut instance.bots_going_to);
    instance.timeline_held.retain(|_, until| *until > busy_now);
    instance.rooted_npcs.retain(|_, until| *until > busy_now);
    stand_no_longer(instance, busy_now);
    instance.npc_locks.retain(|_, until| *until > busy_now);
    instance.npc_arrivals.retain(|_, until| *until > busy_now);
    let mut arrivals: Vec<(ObjectId, Instant)> = Vec::new();
    // NPCs whose step a wall or a drop cut short this tick: their path goes on from where they stopped.
    let mut walled: HashSet<ObjectId> = HashSet::new();
    // Party bots going round the way their player walked instead (`by_the_footsteps`): their new path.
    let mut reroutes: HashMap<ObjectId, VecDeque<Vec3A>> = HashMap::new();
    // Every NPC a wall stopped this tick, whether or not it then walked on through it (`NPC_WALL_PATIENCE_TICKS`.)
    let mut blocked: HashSet<ObjectId> = HashSet::new();

    // Each party bot's player's footsteps (`Instance::footsteps`), for its way round where it has none
    // (`by_the_footsteps`.)
    // Where every player walked (`party_bot::record_footstep`): an enemy chasing one goes round by their way where the
    // navmesh stops short and a wall is between (below).
    let walkers: Vec<(ObjectId, Vec3A)> = instance
        .actors
        .iter()
        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
        .map(|(id, actor)| (*id, actor.position().0))
        .collect();
    let here: HashSet<ObjectId> = instance.actors.keys().copied().collect();
    instance.footsteps.retain(|player, _| here.contains(player));
    for (player, position) in walkers {
        crate::server::party_bot::record_footstep(instance, player, position);
    }
    let player_trails: HashMap<ObjectId, Vec<Vec3A>> = instance
        .footsteps
        .iter()
        .map(|(player, steps)| (*player, steps.iter().copied().collect()))
        .collect();
    let bot_trails: HashMap<ObjectId, Vec<Vec3A>> = instance
        .party_bots
        .iter()
        .filter_map(|(id, bot)| {
            let steps = instance.footsteps.get(&bot.leader)?;
            Some((*id, steps.iter().copied().collect()))
        })
        .collect();
    // const pass
    for (id, actor) in &instance.actors {
        // Kept busy by its director (`director:busy_bnpc`): it stays as it is. Kept where it stands
        // (`director:root_bnpc`): it doesn't move (its actions are the mut pass's.)
        if instance.busy_npcs.contains_key(id)
            || instance.rooted_npcs.contains_key(id)
            || instance.standing_till_hit.contains_key(id)
        {
            continue;
        }
        // Part of a layout object (its SpawnNpc's `gimmick_id`: the client sets it on that object's model): it never
        // moves or turns. Retail's cermet blast door in the Praetorium (BNpcBase 14616, on SharedGroup 4189149) sent no
        // ActorMove in its whole fight (capture 35e30205); Kawari's walked and turned 18 times (Bob's mark of
        // 2026-11-26: "treated as an enemy npc rather than a stationary door").
        // It still acts on whom it's after (the mut pass), so where they stand is noted here all the same, as for a
        // party bot below: left out, its target had no place and nothing was in its reach. Leviathan's head
        // (`fixed` since 2026-12-10) swung once in 140 s and his tail twice, each on the one bot a Wavespine Sahagin
        // was after too, which noted that bot's place for them (Bob's run of 2026-12-12, server capture
        // zone-1797067401; retail's head swung 107 times and his tail 126 in seven pulls.)
        if stays_put(actor) {
            if let Some((target, position)) = target_place(actor, |id| {
                instance
                    .find_actor(id)
                    .map(|target| target.get_common_spawn().position.0)
            }) {
                target_actor_pos.insert(target, position);
            }
            continue;
        }
        // A director's helper does only what it's told (`director:hold_bnpc`); a world bot only what `world_bots.rs`
        // has it do.
        // Before the duty begins, everyone waits (`Instance::awaiting_commence`.)
        if instance.held_npcs.contains(id) || instance.world_bots.contains(id) || everyone_waits {
            continue;
        }
        // A party bot out of combat walks itself (server/party_bot.rs.) One waiting out an area attack still acts
        // (the mut pass), so where its target stands is noted here all the same: left out, its target had no place,
        // nothing was in its reach, and the party stood at their spots through the Stone Vigil's whirlwinds without
        // an attack or a spell for 24 s (Bob's bundle 20261110-182408: "bots don't attack during dodging"; retail's
        // Duty Support members and players alike kept on, 9-23 actions each in the same stretch.)
        if instance
            .party_bots
            .get(id)
            .is_some_and(|bot| bot.walking_itself)
        {
            if let NetworkedActor::Npc {
                navmesh_target: Some(NpcTarget::Actor(target)),
                ..
            } = actor
                && let Some(target_actor) = instance.find_actor(*target)
            {
                target_actor_pos.insert(*target, target_actor.get_common_spawn().position.0);
            }
            continue;
        }
        if let NetworkedActor::Npc {
            navmesh_path: current_path,
            navmesh_path_lerp: current_path_lerp,
            navmesh_target: current_target,
            spawn,
            last_position,
            state,
            timeline,
            cast,
            placement,
            status_effects,
            returning_home,
            home,
            ..
        } = actor
            && let Some(current_target) = current_target
            && !stands_still(
                false,
                cast.as_ref()
                    .map(|cast| (cast.until, timeline.is_autoattack(cast.action_id))),
                Instant::now(),
            )
            // Stunned, asleep or bound: it doesn't move.
            && !modifiers::is_rooted(status_effects)
            && *state != NpcState::Dead
            && *state != NpcState::AoeTest
            && spawn.common.health_points > 0
            && spawn.common.name_id != STRIKING_DUMMY_NAME_ID
        {
            let target_pos;
            let use_min_distance;
            match current_target {
                NpcTarget::Actor(actor) => {
                    if let Some(target_actor) = instance.find_actor(*actor) {
                        target_pos = target_actor.get_common_spawn().position.0;
                    } else {
                        // If we can't find the target actor for some reason (despawn, disconnect, left zone), fall back on a sane-ish destination
                        target_pos = last_position.unwrap_or(spawn.common.position.0);
                    }
                    use_min_distance = true;
                }
                NpcTarget::Position(position) => {
                    target_pos = *position;
                    use_min_distance = false;
                }
            }

            let distance = Vec3A::distance(spawn.common.position.0, target_pos);
            let min_distance = if use_min_distance {
                timeline.attack_range
            } else {
                0.0
            };

            let rotate = |from_pos: Vec3A, to_pos: Vec3A| {
                let rotation = f32::atan2(to_pos.x - from_pos.x, to_pos.z - from_pos.z);
                if rotation >= PI { -PI } else { rotation }
            };

            // If we are in distance, rotate towards target (unless it has to get back near someone first.)
            // Somewhere to be first (near its anchors, behind the tank's target): keep walking there.
            let own_target = match current_target {
                NpcTarget::Actor(actor) => positions.get(actor).copied(),
                NpcTarget::Position(_) => None,
            };
            let strayed = !placement.is_empty()
                && placement
                    .goal(
                        spawn.common.position.0,
                        &positions,
                        &targets,
                        own_target,
                        timeline.attack_range,
                    )
                    .is_some();
            // In reach of who it's after only where it sees them (`in_sight`): out of sight it walks on towards them.
            let in_reach = distance <= min_distance
                && (!use_min_distance
                    || in_sight(
                        instance.collision.as_deref(),
                        spawn.common.position.0,
                        target_pos,
                    ));
            // One that fights from a spot (`holds_spot`) stands there once it's got there, turning to whom it fights;
            // until then it walks there.
            let holds = holds_spot(timeline, current_target);
            let stands = match holds {
                Some(spot) => {
                    current_path.is_empty()
                        || flat_distance(spawn.common.position.0, spot) <= FIGHTS_FROM_ARRIVE
                }
                None => in_reach && !(strayed && !current_path.is_empty()),
            };
            let (position, rotation) = if stands {
                // Standing on the spot it walked to keeps its facing (atan2(0, 0) turned it north there.)
                let rotation = if flat_distance(spawn.common.position.0, target_pos) < MIN_STEP {
                    spawn.common.rotation
                } else {
                    rotate(spawn.common.position.0, target_pos)
                };
                (Some(spawn.common.position), Some(rotation))
            } else if !current_path.is_empty() {
                // otherwise, Follow current path
                let next_position = current_path[0];

                let current_position = last_position.unwrap_or(spawn.common.position.0);
                // A step that goes nowhere keeps its facing (atan2(0, 0) turned NPCs north at the start and end of
                // every walk, 2026-10-19 bundle.)
                let rotation = if flat_distance(current_position, next_position) < MIN_STEP {
                    spawn.common.rotation
                } else {
                    rotate(current_position, next_position)
                };

                let along = Vec3A::lerp(current_position, next_position, *current_path_lerp);
                // Walked as a player walks, on the zone's collision: on the floor (not the straight line between
                // two corners of its path, through a hill or over a dip), stopped by walls (not up them), and
                // down off a ledge rather than through the air (Bob's Copperbell Mines bundle of 2026-10-26.)
                let position = match &instance.collision {
                    Some(collision) => {
                        let goes_anywhere = instance.party_bots.contains_key(id)
                            || spawn.common.owner_id.is_valid()
                            || in_content;
                        let max_drop = if goes_anywhere {
                            path_max_drop(spawn.common.position.0, along)
                        } else {
                            OPEN_WORLD_MAX_DROP
                        };
                        let walk = collision.walk(spawn.common.position.0, along, max_drop);
                        let held_for = instance.walled_ticks.get(id).copied().unwrap_or_default();
                        // Where its player walked, the client had no wall: a party bot goes on through what the
                        // zone's collision has there without waiting, as out of combat (`party_bot::TRODDEN_WITHIN`;
                        // a gimmick the director put up still stops it.)
                        // One its director put off the navmesh, in the arena's edge (the Howling Eyes' plume at
                        // (22.3, -0.1), where retail's ran straight in), goes onto it at once.
                        let from_the_edge = in_content
                            && !instance.party_bots.contains_key(id)
                            && put_in_the_edge(&instance.navmesh, *home, spawn.common.position.0);
                        let walled_for = if from_the_edge
                            || bot_trails.get(id).is_some_and(|trail| {
                                trail.iter().any(|step| {
                                    flat_distance(*step, spawn.common.position.0)
                                        <= crate::server::party_bot::TRODDEN_WITHIN
                                })
                            }) {
                            held_for.max(NPC_WALL_PATIENCE_TICKS)
                        } else {
                            held_for
                        };
                        if walk.blocked {
                            blocked.insert(*id);
                        }
                        // A gimmick the director put up (a sealed room's wall, a locked door) stops it for good, as
                        // it stops a player; so does one between it and where it'd go on to, and a drop there it
                        // wouldn't step down (`past_a_wall`.)
                        let past = (walk.blocked
                            && !walk.sealed
                            && walled_for >= NPC_WALL_PATIENCE_TICKS
                            && navmesh_lets_past(
                                &instance.navmesh,
                                spawn.common.position.0,
                                along,
                            ))
                        .then(|| {
                            let here = spawn.common.position.0;
                            past_a_wall(collision, here, along, max_drop).or_else(|| {
                                up_the_navmesh(
                                    instance.navmesh.ground_under(along),
                                    collision.crosses_sealed(here, along),
                                    here,
                                    max_drop,
                                )
                            })
                        })
                        .flatten();
                        // A party bot held up off its player's way goes round by it, once its patience runs out
                        // (`by_the_footsteps`): stepping round the wall's end took Orra Fenra back and forth beside
                        // the Praetorium's walkway for two minutes (Bob's mark of 2026-11-24.)
                        let rerouted = (past.is_none()
                            && walk.blocked
                            && !walk.sealed
                            && held_for == NPC_WALL_PATIENCE_TICKS)
                            .then(|| bot_trails.get(id))
                            .flatten()
                            .zip(current_path.back().copied())
                            .and_then(|(trail, goal)| {
                                by_the_footsteps(trail, spawn.common.position.0, goal, |a, b| {
                                    walkers_way(&instance.navmesh, Some(collision), a, b)
                                })
                            });
                        let rerouting = rerouted.is_some();
                        if let Some(path) = rerouted {
                            reroutes.insert(*id, path);
                        }
                        // Not through it: round it, as a player steps round the end of a wall its way met head-on
                        // (`Collision::round_the_corner`; never past a gimmick the director put up.)
                        let round = (past.is_none()
                            && !rerouting
                            && goes_anywhere
                            && walk.blocked
                            && !walk.sealed
                            && walled_for >= NPC_WALL_PATIENCE_TICKS
                            && !collision.crosses_sealed(spawn.common.position.0, next_position))
                        .then(|| collision.round_the_corner(walk.at, next_position, max_drop))
                        .flatten();
                        if walk.blocked && held_for == NPC_WALL_PATIENCE_TICKS {
                            tracing::info!(
                                "NPC {} (layout {}) held up by a wall at {:?} for {} ticks: {}",
                                id.0,
                                spawn.common.layout_id,
                                spawn.common.position.0,
                                held_for,
                                if past.is_some() {
                                    "walking on through"
                                } else if rerouting {
                                    "round the way its player walked"
                                } else if round.is_some() {
                                    "stepping round it"
                                } else {
                                    "it stays (a gimmick the director put up, a wall the navmesh goes round, or no floor and no navmesh it would step onto, there)"
                                }
                            );
                        }
                        if let Some(round) = round {
                            // Still held up: it steps round again next tick if the way's still blocked.
                            walled.insert(*id);
                            Position(round)
                        } else if let Some(past) = past {
                            Position(past)
                        } else {
                            if walk.blocked {
                                walled.insert(*id);
                            }
                            Position(walk.at)
                        }
                    }
                    None => Position(along),
                };
                // Not moved yet (a new path's first tick): nothing to send. Retail's first ActorMove of a walk is
                // already a step; one that only turns it where it stands makes the client play a step on the
                // spot, the "looping walk" of Bob's 2026-10-20 bundle.
                if position == spawn.common.position {
                    (None, None)
                } else {
                    (Some(position), Some(rotation))
                }
            } else {
                (None, None)
            };

            if let NpcTarget::Actor(actor) = current_target {
                target_actor_pos.insert(*actor, target_pos);
            }

            // Only when it moved or turned: an ActorMove to where it already stands makes the client play a step
            // (To Guard a Guardian's masked mage flickered between walking and standing, 2026-10-17 bundle.)
            if let Some(position) = position
                && let Some(rotation) = rotation
                && (position != spawn.common.position
                    || (rotation - spawn.common.rotation).abs() > 0.01)
            {
                // Idle enemies walk about; everyone else runs (retail's speed bytes 20 and 60.)
                let walking = is_walking(state, *returning_home, current_target);
                let (anim_type, speed) = if let Some(speed) = way_speed(instance, id, state) {
                    // On its way for a FATE (`fate_cast`): a walk at 2, a run above.
                    let anim_type = if speed > NPC_WALK_SPEED {
                        MoveAnimationType::empty()
                    } else {
                        MoveAnimationType::WALKING_OR_LANDING
                    };
                    (anim_type, speed)
                } else if walking {
                    (MoveAnimationType::WALKING_OR_LANDING, NPC_WALK_SPEED)
                } else {
                    (MoveAnimationType::empty(), run_speed(timeline))
                };
                actor_moves.push((
                    *id,
                    FromServer::ActorMove(
                        *id,
                        position,
                        rotation,
                        anim_type,
                        MoveAnimationState::None,
                        JumpState::NoneOrFalling,
                        Some((speed * 10.0) as u8),
                    ),
                ));
            }
        }
    }

    // How long each has been stopped by a wall, in a row.
    instance.walled_ticks.retain(|id, _| blocked.contains(id));
    for id in &blocked {
        *instance.walled_ticks.entry(*id).or_default() += 1;
    }

    let mut newly_acquired_targets = Vec::new();
    let mut new_action_requests = Vec::new();
    // How long after this tick each auto-attack on retail's clock is due (`swing_in`.)
    let mut swing_delays: HashMap<ObjectId, f32> = HashMap::new();
    // Lock-on markers to put over targets as casts begin: (target, Lockon row.)
    let mut new_lockons: Vec<(ObjectId, u32)> = Vec::new();
    let mut new_timeline_states = Vec::new();
    // Poses struck this tick (`TimepointData::Pose`): who, its BNpcName, the line, and how long it holds.
    let mut new_poses: Vec<(ObjectId, u32, kawari::common::PoseLine, f32)> = Vec::new();
    let mut dropped_targets = Vec::new();
    // Idle NPCs that couldn't wander (off the navmesh, or no path to the spot): (actor, layout ID, where.)
    let mut cant_wander: Vec<(ObjectId, u32, Vec3A)> = Vec::new();
    // (NPC, whom it couldn't get to) this tick (`UNREACHABLE_FOR`.)
    let mut unreachable: Vec<(ObjectId, ObjectId)> = Vec::new();
    let now = Instant::now();
    let actors = &instance.actors;
    instance.unreachable.retain(|(npc, _), (until, hp)| {
        still_left_alone(
            now,
            *until,
            *hp,
            actors
                .get(npc)
                .map(|npc| npc.get_common_spawn().health_points),
        )
    });

    // What party bots with a rotation script (`bot_rotation`) see of their targets and surroundings, worked out before
    // the mutable pass: their target's statuses, how many enemies are close to it and to them, how far it is, and
    // their own gauge and actions.
    let mut bot_surroundings: HashMap<ObjectId, BotSurroundings> = HashMap::new();
    for (id, bot) in &instance.party_bots {
        let Some(NetworkedActor::Npc { spawn, .. }) = instance.actors.get(id) else {
            continue;
        };
        if !crate::server::bot_rotation::has(spawn.common.classjob_id) {
            continue;
        }
        let target = spawn.common.target_id.object_id;
        let target_actor = instance.actors.get(&target);
        let target_statuses = target_actor
            .and_then(|actor| actor.status_effects())
            .map(|effects| {
                effects
                    .data()
                    .iter()
                    .map(|effect| {
                        let left = effects
                            .time_left(effect.effect_id)
                            .map(|left| if left <= 0.0 { 999.0 } else { left })
                            .unwrap_or(0.0);
                        (effect.effect_id, left, effect.source_actor_id == *id)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let here = spawn.common.position.0;
        let there = target_actor.map(|actor| actor.position().0).unwrap_or(here);
        let target_hitbox = match target_actor {
            Some(NetworkedActor::Npc { timeline, .. }) => timeline.hitbox_radius,
            _ => 0.5,
        };
        let ground = |a: Vec3A, b: Vec3A| Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length();
        let (mut near_target, mut near_self) = (0, 0);
        for (other_id, other) in &instance.actors {
            if let NetworkedActor::Npc {
                spawn: other_spawn, ..
            } = other
                && matches!(other_spawn.common.object_kind, ObjectKind::BattleNpc(_))
                && other_spawn.common.health_points > 0
                && !instance.party_bots.contains_key(other_id)
                && crate::server::action::at_war(&players_enemies, other)
                && other_spawn
                    .character_data_flags
                    .contains(kawari::ipc::zone::CharacterDataFlag::HOSTILE)
                // Only what its area attacks would hit: not a director's helpers or one out of reach (the Praetorium's
                // swords and blades.)
                && !crate::server::action::beyond_area_actions(instance, *other_id, other)
            {
                let at = other_spawn.common.position.0;
                if target_actor.is_some() && ground(at, there) <= BOT_AREA_REACH {
                    near_target += 1;
                }
                if ground(at, here) <= BOT_AREA_REACH {
                    near_self += 1;
                }
            }
        }
        bot_surroundings.insert(
            *id,
            BotSurroundings {
                target_statuses,
                near_target,
                near_self,
                // From its target's edge, as if its hitbox were a player's (0.5): the Praetorium's last boss's four
                // have a model's hitbox big enough that melee bots stood where `View:in_melee` (6 yalms, middle to
                // middle) said they weren't, and used Unmend and Harpe all through the part (Bob's run of
                // 2026-11-27: 31 and 32 times.)
                distance: rotation_distance(ground(here, there), target_hitbox),
                gauge: bot.gauge.named(),
                known: bot.known.clone(),
            },
        );
    }

    // Who sees whom, on the collision as it is this tick (`in_sight`.)
    let sight = instance.collision.clone();
    // Boss rooms whose NPCs keep to them (`Room`), and whom each room's fight is with: a member's target, for the
    // others to be pulled with it.
    let rooms = instance.rooms.clone();
    // The floor of the boss room being fought (`dodge::arena`): the party bots' walks stop on it.
    let arena = crate::server::dodge::arena(instance);
    // What lies on the ground (`dodge::Hazard`): the party bots' walks stop short of it and go round it.
    let hazards = crate::server::dodge::hazards(instance, now);
    let room_of = |layout_id: u32| {
        rooms
            .iter()
            .position(|room| layout_id != 0 && room.members.contains(&layout_id))
    };
    let room_targets: HashMap<usize, ObjectId> = instance
        .actors
        .values()
        .filter_map(|actor| match actor {
            NetworkedActor::Npc { spawn, state, .. }
                if *state == NpcState::Hate
                    && spawn.common.health_points > 0
                    && spawn.common.target_id.object_id.is_valid() =>
            {
                Some((
                    room_of(spawn.common.layout_id)?,
                    spawn.common.target_id.object_id,
                ))
            }
            _ => None,
        })
        .collect();
    // Link families (SpawnNpc's `link_family`, `link_range`, `max_links`, from the zone's data): while one of a family is
    // fighting, the rest of it within the family's range join it on its target, up to its limit (`link_target`).
    let fighting_links: Vec<LinkMember> = instance
        .actors
        .values()
        .filter_map(|actor| match actor {
            NetworkedActor::Npc { spawn, state, .. }
                if spawn.link_family != 0
                    && *state == NpcState::Hate
                    && spawn.common.health_points > 0
                    && spawn.common.target_id.object_id.is_valid() =>
            {
                Some(LinkMember {
                    family: spawn.link_family,
                    position: spawn.common.position.0,
                    target: spawn.common.target_id.object_id,
                })
            }
            _ => None,
        })
        .collect();
    // How fast each of a FATE's NPCs on its way goes (`fate_cast`.)
    let way_speeds: HashMap<ObjectId, f32> = instance
        .actors
        .iter()
        .filter_map(|(id, actor)| match actor {
            NetworkedActor::Npc { state, .. } => Some((*id, way_speed(instance, id, state)?)),
            _ => None,
        })
        .collect();
    // mut pass
    for (id, actor) in &mut instance.actors {
        // A director's helper does only what it's told: it neither moves, notices, fights nor follows a timeline
        // (`director:hold_bnpc`; retail's boss helpers stood where they were put and only cast.) Nor does a world bot.
        // Before the duty begins, everyone waits (`Instance::awaiting_commence`.)
        if instance.held_npcs.contains(id) || instance.world_bots.contains(id) || everyone_waits {
            continue;
        }
        // A bot walking itself is left alone, unless it's waiting out an area attack, where it still acts (it doesn't
        // move: the const pass above leaves it alone.)
        if instance
            .party_bots
            .get(id)
            .is_some_and(|bot| bot.walking_itself && !bot.dodge.is_some_and(|dodge| dodge.holding))
        {
            continue;
        }
        if let NetworkedActor::Npc {
            state,
            navmesh_path: current_path,
            navmesh_path_lerp: current_path_lerp,
            navmesh_target: current_target,
            spawn,
            last_position,
            timeline_position,
            timeline_checked,
            timeline_anchor,
            timeline_hp_done,
            timeline,
            enmity,
            autoattack_timing,
            currently_invulnerable,
            last_wander_timestamp,
            home,
            home_rotation,
            returning_home,
            cast,
            parameters,
            rotation_state,
            placement,
            status_effects,
            pending_action,
            ..
        } = actor
            && *state != NpcState::Dead
            && *state != NpcState::AoeTest
            && spawn.common.health_points > 0
            // A called retainer stands where they appeared until they're sent away.
            && spawn.common.object_kind != ObjectKind::Retainer
        {
            // Where the const pass just moved it: everything below goes from there. From where it stood a tick
            // before, a Brass Blade at Scorpion Crossing that had reached its post (off the navmesh) still looked
            // 0.63 yalms off it, planned the last step again from the mesh's edge, and walked edge, post, edge every
            // half second, facing the same way, forever (Bob's bundle of 2026-10-25.)
            // Whether it took a step this tick (not only turned): a cast waits for the next (`stepped`, below.)
            let mut stepped = false;
            for msg in &actor_moves {
                if let (_, FromServer::ActorMove(msg_id, pos, rotation, .., speed)) = msg
                    && *id == *msg_id
                {
                    let step = flat_distance(spawn.common.position.0, pos.0);
                    if step >= MIN_STEP {
                        stepped = true;
                        arrivals.push((*id, busy_now + step_takes(step, *speed)));
                    }
                    spawn.common.position = *pos;
                    spawn.common.rotation = *rotation;
                }
            }
            if walled.contains(id) {
                *last_position = Some(spawn.common.position.0);
                *current_path_lerp = 0.0;
            }
            if let Some(path) = reroutes.remove(id) {
                *current_path = path;
            }

            // NOTE: this is *intentional* as I believe in retail the timing of actions are dependent on when the actor spawned
            // This doesn't have an effect if you re-aggro them or whatever.
            // (Unless its clock stands still: `Instance::timeline_stopped`.)
            advance_clock(timeline_position, instance.timeline_stopped.get_mut(id));
            // A pull-relative timeline starts when the fight does, and again at the next one.
            if timeline.from_pull && *state != NpcState::Hate {
                let start = in_ticks(timeline.start(fastrand::f32()));
                *timeline_position = start;
                *timeline_checked = start;
                instance.timeline_stopped.remove(id);
                *timeline_anchor = None;
                *timeline_hp_done = 0;
                struck_since.remove(id);
            }

            rotation_state.in_battle(*state == NpcState::Hate, Instant::now());

            // Kept busy by its director: its timeline counts on (above), but it does nothing of its own.
            if instance.busy_npcs.contains_key(id) {
                continue;
            }
            // Its timeline held by its director (`director:hold_timeline`): what comes due waits, taken when the hold
            // ends, while it moves and auto-attacks as ever.
            let timeline_held = instance.timeline_held.contains_key(id);

            // Enemies stand still (and keep their target) while they cast.
            // (The cast stays recorded afterwards, for the action to land where it was aimed.)
            if cast.is_some_and(|cast| cast.until > Instant::now()) {
                continue;
            }

            // Stunned or asleep: it does nothing at all until that wears off (or, asleep, it's hit.)
            if modifiers::is_incapacitated(status_effects) {
                continue;
            }
            // A party bot just raised moves but doesn't attack (`modifiers::holds_actions`.)
            let holds_actions = modifiers::holds_actions(status_effects);

            // Chased too far from home: give up, go back and heal up, paying no attention to anyone on the way. That's
            // also when the one it's after is that far from its home and it hasn't reached them for a while (out of
            // reach, no attack for `GIVE_UP_UNREACHED_TICKS`): an enemy that can't find a path (no navmesh route, so
            // it never moves) would otherwise keep them in combat forever, wherever they went in the zone. Only then:
            // a Qiqirn Eggdigger hit from 10 yalms by a player standing 41 yalms from its home gave up at once,
            // every time it was hit, and stood still (Bob's 2026-10-22 bundle).
            let from_home = Vec3A::distance(spawn.common.position.0, *home);
            let target_from_home = match current_target {
                Some(NpcTarget::Actor(target)) => enemies
                    .iter()
                    .find(|(id, _, _)| id == target)
                    .filter(|(_, position, _)| {
                        *autoattack_timing >= GIVE_UP_UNREACHED_TICKS
                            && Vec3A::distance(position.0, spawn.common.position.0)
                                > timeline.attack_range
                    })
                    .map(|(_, position, _)| Vec3A::distance(position.0, *home)),
                _ => None,
            };
            // Only out in the world: enemies in content (a quest battle, a duty) fight to the end, as on retail, and the
            // ones there chasing across the arena used to give up and run home at full health mid-fight.
            // (Nor do a FATE's who came for its own side: FATE 466's took on what they were to destroy 42 to 69 yalms off.)
            let is_wild_enemy = !in_content
                && !instance.fate_cast.contains_key(id)
                && !spawn.common.owner_id.is_valid()
                && spawn.common.object_kind == ObjectKind::BattleNpc(BattleNpcSubKind::Enemy);
            if is_wild_enemy
                && *state == NpcState::Hate
                && (from_home > LEASH_DISTANCE
                    || target_from_home.is_some_and(|distance| distance > LEASH_DISTANCE))
            {
                enmity.clear();
                dropped_targets.push(*id);
                *state = NpcState::natural_state_of(spawn);
                *current_target = Some(NpcTarget::Position(*home));
                spawn.common.target_id = ObjectTypeId::default();
                current_path.clear();
                *current_path_lerp = 0.0;
                *returning_home = true;
                // No instant heal: like retail, it regenerates 10 % a tick on the way (`server_logic_tick`.)
                gave_up.push(*id);
            }
            if *returning_home {
                enmity.clear();
                if from_home <= HOME_DISTANCE {
                    *returning_home = false;
                    *last_wander_timestamp = Instant::now();
                } else if current_target.is_none() {
                    *current_target = Some(NpcTarget::Position(*home));
                }
            }

            // switch to the next node if we passed this one
            if *current_path_lerp >= 1.0 {
                *current_path_lerp = 0.0;
                if !current_path.is_empty() {
                    *last_position = current_path.pop_front();
                }
            }

            // Go after whoever we hate the most (that's still around), sticking with our current target on a tie. Once
            // the fight is over no one does (a damage over time or a heal would start it again.)
            if instance.fight_over {
                enmity.clear();
            }
            enmity.retain(|actor, _| {
                enemies.iter().any(|(id, _, _)| id == actor)
                    && !instance.unreachable.contains_key(&(*id, *actor))
            });
            let current_actor = match current_target {
                Some(NpcTarget::Actor(actor)) if *state == NpcState::Hate => Some(*actor),
                _ => None,
            };
            // (Its director's word first: `Instance::fixed_targets`.)
            let fixed = instance.fixed_targets.get(id).copied();
            let most_hated = whom_it_goes_for(fixed, enmity, &gaoled, current_actor);
            if let Some(actor) = most_hated
                && Some(actor) != current_actor
            {
                *state = NpcState::Hate;
                *current_target = Some(NpcTarget::Actor(actor));

                spawn.common.target_id.object_id = actor;
                // Going after someone else mid-fight only turns it (SetTarget); taking the fight up draws and goes
                // into battle as well (see where they're sent.)
                newly_acquired_targets.push((*id, current_actor.is_none()));

                // Head for the new target from where we are, instead of finishing the old path.
                current_path.clear();
                *current_path_lerp = 0.0;
                *autoattack_timing = 0;
                // On retail's clock, taking the fight up starts it; turning to someone else leaves it be (Leviathan
                // turned to his tank a second after taking the party on, his first swing 2.1 s after that.)
                if let Some(clock) = &timeline.auto_attack {
                    if clock.second.is_some() && !instance.auto_attack_due.contains_key(id) {
                        instance.first_swings.insert(*id);
                    }
                    start_auto_attack_clock(
                        &mut instance.auto_attack_due,
                        *id,
                        clock,
                        Instant::now(),
                    );
                }
            }

            // Striking dummies only take hits: they keep whoever attacks them on their enmity list (so you stay in
            // combat), but never move, turn or fight back, and forget about you once their enmity is reset.
            if spawn.common.name_id == STRIKING_DUMMY_NAME_ID {
                current_path.clear();
                if most_hated.is_none() && current_target.is_some() {
                    if *state == NpcState::Hate {
                        dropped_targets.push(*id);
                    }
                    *current_target = None;
                    *state = NpcState::natural_state_of(spawn);
                    spawn.common.target_id = ObjectTypeId::default();
                }
                continue;
            }

            // Aggressive enemies notice players who come close, whether they're standing around or wandering, unless
            // they're far above them. Guards (character data flags 0x4) notice monsters the same way, never players:
            // retail's Lalafell Brass Blade by Horizon took on a monster 14.5 yalms from his post and one more after
            // it, then walked back (Bob's Chronofoil capture of 2026-10-21).
            let guard = spawn
                .character_data_flags
                .contains(CharacterDataFlag::GUARD);
            if *state == NpcState::Wander
                && !*returning_home
                && !instance.fight_over
                && !instance.unaware_npcs.contains(&spawn.common.layout_id)
                // Nor one nobody can reach yet, on its way for a FATE: it takes someone on at its end (`fate_cast`.)
                && !instance
                    .fate_cast
                    .get(id)
                    .is_some_and(|member| member.out_of_reach)
                && (guard
                    || spawn
                        .character_data_flags
                        .contains(CharacterDataFlag::HOSTILE))
            {
                let mut game_data = game_data.lock();
                let possible_enemies =
                    game_data.get_battalion_enemies(spawn.common.battalion as u32);
                let room = room_of(spawn.common.layout_id);
                // Pulled with the rest of its room: their target is its own (`Room`.) Or with its link family.
                let pulled_with = room
                    .and_then(|room| room_targets.get(&room).copied())
                    .or_else(|| {
                        link_target(
                            &fighting_links,
                            spawn.link_family,
                            spawn.link_range,
                            spawn.max_links,
                            spawn.common.position.0,
                        )
                    });

                for (target_id, position, battalion) in &enemies {
                    if pulled_with.is_some_and(|with| with != *target_id) {
                        continue;
                    }
                    let joins = pulled_with == Some(*target_id);
                    // A room's NPC notices only whoever is inside it (`Room::holds`.)
                    if !joins && room.is_some_and(|room| !rooms[room].holds(position.0)) {
                        continue;
                    }
                    if !possible_enemies[*battalion as usize] || untargetable.contains(target_id) {
                        continue;
                    }
                    if guard && levels.contains_key(target_id) {
                        continue;
                    }
                    if instance.unreachable.contains_key(&(*id, *target_id)) {
                        continue;
                    }
                    if levels.get(target_id).is_some_and(|level| {
                        *level >= spawn.common.level.saturating_add(AGGRO_LEVEL_GAP)
                    }) {
                        continue;
                    }
                    // A FATE's enemy leaves be whoever is above its FATE's level and hasn't synced (`fate::beyond`.)
                    if levels.get(target_id).is_some_and(|level| {
                        crate::server::fate::beyond_fate(
                            &instance.fates,
                            spawn.common.fate_id as u32,
                            *level,
                        )
                    }) {
                        continue;
                    }

                    // Only whom it can see (`in_sight`): a wall or a door the director keeps shut hides them. The Stone
                    // Vigil's 1466 behind the second boss's way on (2001879, shut until the boss falls) noticed the party
                    // through it and pulled them away from the boss to a door they couldn't pass (Bob's bundles
                    // 20261107-214952 and 20261107-221820); on retail it waited until the door opened.
                    // Other NPCs it may notice from further off, all round (`Timeline::notices_at`.)
                    let from_afar = timeline.notices_at.is_some_and(|range| {
                        !levels.contains_key(target_id)
                            && Vec3A::distance(spawn.common.position.0, position.0) <= range
                    });
                    if joins
                        || (from_afar
                            || can_notice(
                                spawn.common.position.0,
                                spawn.common.rotation,
                                position.0,
                            ))
                            && in_sight(sight.as_deref(), spawn.common.position.0, position.0)
                    {
                        enmity.entry(*target_id).or_insert(1);
                        *autoattack_timing = 0;
                        if let Some(clock) = &timeline.auto_attack {
                            if clock.second.is_some() && !instance.auto_attack_due.contains_key(id)
                            {
                                instance.first_swings.insert(*id);
                            }
                            start_auto_attack_clock(
                                &mut instance.auto_attack_due,
                                *id,
                                clock,
                                Instant::now(),
                            );
                        }
                        *state = NpcState::Hate;
                        *current_target = Some(NpcTarget::Actor(*target_id));
                        current_path.clear();
                        *current_path_lerp = 0.0;

                        spawn.common.target_id.object_id = *target_id;
                        newly_acquired_targets.push((*id, true));
                        break;
                    }
                }
            }

            if current_target.is_none() {
                if *state == NpcState::Follow {
                    *current_target = Some(NpcTarget::Actor(spawn.common.owner_id));
                }

                // One on a patrol goes round its path, a point after the other, noticing whoever comes near as it does
                // (`Zone::patrols`.)
                let layout_id = spawn.common.layout_id;
                if *state == NpcState::Wander
                    && let Some(point) =
                        next_on_patrol(&instance.zone, &mut instance.patrol_points, *id, layout_id)
                {
                    *current_target = Some(NpcTarget::Position(point));
                }

                // A duty's NPCs stand where they're put until something starts them, but for those retail's were seen to
                // wander (`Zone::wanderers`.)
                let wanders = instance.zone.wanderers.get(&layout_id).copied();
                if *state == NpcState::Wander
                    && (!in_content || wanders.is_some())
                    && current_target.is_none()
                    && !stands_at_post(&instance.zone, spawn)
                    && Instant::now().duration_since(*last_wander_timestamp) > MOB_WANDER_TIME
                {
                    // Wander around home, rather than drifting further away each time.
                    match instance
                        .navmesh
                        .find_wander_position(*home, wanders.unwrap_or(WANDER_RADIUS))
                    {
                        Some(spot) => *current_target = Some(NpcTarget::Position(spot)),
                        None => cant_wander.push((*id, spawn.common.layout_id, *home)),
                    }
                    *last_wander_timestamp = Instant::now()
                        + Duration::from_millis(fastrand::u64(
                            0..=MOB_WANDER_JITTER.as_millis() as u64,
                        ));
                }

                if let NpcState::OnPath { layout_id, index } = *state {
                    if let Some(path) = instance.zone.cached_paths.get(&layout_id) {
                        if let Some(control_point) = path.parent_data.control_points.get(index) {
                            // TODO: take into account the position/rotation/scale of the object
                            *current_target = Some(NpcTarget::Position(Vec3A::from_array(
                                control_point.position,
                            )));
                        } else {
                            tracing::warn!("Control point {index} out of range for {layout_id}!");
                        }
                    } else {
                        tracing::warn!("Failed to find path {layout_id}?");
                    }
                }
            } else if !current_path.is_empty()
                && !stands_still(
                    instance.busy_npcs.contains_key(id)
                        || instance.rooted_npcs.contains_key(id)
                        || instance.standing_till_hit.contains_key(id)
                        || modifiers::is_rooted(status_effects),
                    cast.as_ref()
                        .map(|cast| (cast.until, timeline.is_autoattack(cast.action_id))),
                    Instant::now(),
                )
            {
                let next_position = current_path[0];
                let current_position = last_position.unwrap_or(spawn.common.position.0);
                let distance = Vec3A::distance(current_position, next_position);
                let speed = if let Some(speed) = way_speeds.get(id).copied() {
                    speed
                } else if is_walking(state, *returning_home, current_target.as_ref().unwrap()) {
                    NPC_WALK_SPEED
                } else {
                    run_speed(timeline)
                };
                let mut step = speed * BEHAVIOR_TICK_SECONDS;
                // A faster runner stops at its reach, as retail's Shiva did (4.4 to 4.6 yalms from her tank each time):
                // half a second of hers is six yalms, onto whom she's after.
                if timeline.run_speed.is_some()
                    && placement.is_empty()
                    && pending_action.is_none()
                    && let Some(NpcTarget::Actor(actor)) = current_target.as_ref()
                    && let Some(after) = positions.get(actor)
                {
                    step = step_to_reach(
                        step,
                        Vec3A::distance(spawn.common.position.0, *after),
                        timeline.attack_range,
                    );
                }

                *current_path_lerp = f32::clamp(*current_path_lerp + (step / distance), 0.0, 1.0);
            }

            let mut reset_target = false;
            let mut reset_target_for_path = false;
            // Guards, and NPCs that never wander, stand at a post: after a fight they walk back to it.
            let stands_at_post = stands_at_post(&instance.zone, spawn);
            let was_after_someone = matches!(current_target, Some(NpcTarget::Actor(_)));
            let can_take_action; // FIXME: this is kind of stupid because enemies can do ranged attacks, etc.
            // A party bot with a rotation script (`bot_rotation`) uses it from farther than its attack range: what it
            // picks has to reach (`bot_choice`), so a melee bot kept off its target (out of an area attack, or held off)
            // uses its ranged attack (Unmend, Harpe) rather than standing idle (Bob, 2026-11-27: "they would also try
            // their best to use distance attacks if they can't get in close".)
            let mut reaches_with_rotation = false;
            // What of an enemy's rotation reaches its target from out of its reach (`reaching_rotation`.)
            let mut from_afar: Option<kawari::common::Rotation> = None;
            if let Some(current_target) = current_target {
                let target_pos;
                match &current_target {
                    NpcTarget::Actor(actor) => {
                        // Check if the enemy is still valid
                        reset_target = !enemies.iter().any(|(id, _, _)| *id == *actor);
                        if target_actor_pos.contains_key(actor) {
                            target_pos = Some(target_actor_pos[actor]);
                        } else {
                            target_pos = None;
                        }
                    }
                    NpcTarget::Position(position) => {
                        target_pos = Some(*position);
                    }
                }

                // Walking into reach to use a timeline action (`PendingAction`): towards whom it's for, as near as
                // its reach, rather than whom it fights.
                let (target_pos, reach) = match (pending_action.as_ref(), target_pos) {
                    (Some(pending), Some(fighting)) => (
                        Some(positions.get(&pending.on).copied().unwrap_or(fighting)),
                        pending.reach,
                    ),
                    (_, target_pos) => {
                        let size = match current_target {
                            NpcTarget::Actor(actor) => big_hitboxes.get(actor).copied(),
                            NpcTarget::Position(_) => None,
                        };
                        (target_pos, reach_for_size(timeline.attack_range, size))
                    }
                };
                if !reset_target && let Some(target_pos) = target_pos {
                    let distance = Vec3A::distance(spawn.common.position.0, target_pos);
                    // Somewhere it should be first (near its anchors, behind the tank's target): go there.
                    let strayed_to = if placement.is_empty() {
                        None
                    } else {
                        placement.goal(
                            spawn.common.position.0,
                            &positions,
                            &targets,
                            Some(target_pos),
                            timeline.attack_range,
                        )
                    };
                    // In reach: in range, and in sight (`in_sight`): out of sight it walks on towards them (a player
                    // round a corner draws a caster after them, as on retail) and doesn't act on them.
                    let in_reach = distance <= reach
                        && (matches!(current_target, NpcTarget::Position(_))
                            || in_sight(sight.as_deref(), spawn.common.position.0, target_pos));
                    // One that fights from a spot (`holds_spot`) plans only its way there.
                    let holds = holds_spot(timeline, current_target);
                    // A bot's way is looked for again once it should be somewhere else: kept to its end, it took an
                    // off-tank 24 yalms off to where Titan had been as he was led the other way (Bob's run of
                    // 2027-01-01.)
                    if instance.party_bots.contains_key(id)
                        && matches!(current_target, NpcTarget::Actor(_))
                        && holds.is_none()
                    {
                        let wanted = strayed_to
                            .unwrap_or_else(|| placement.chase_goal(target_pos, &positions));
                        let elsewhere = bots_going_to.get(id).is_some_and(|going| {
                            flat_distance(*going, wanted) > crate::server::placement::SPOT_TOLERANCE
                        });
                        if current_path.is_empty() || elsewhere {
                            bots_going_to.insert(*id, wanted);
                        }
                        if elsewhere && !current_path.is_empty() {
                            current_path.clear();
                            *last_position = Some(spawn.common.position.0);
                            *current_path_lerp = 0.0;
                        }
                    }
                    let needs_repath = match (holds, &*current_target) {
                        (Some(spot), _) => {
                            current_path.is_empty()
                                && flat_distance(spawn.common.position.0, spot) > FIGHTS_FROM_ARRIVE
                        }
                        (None, NpcTarget::Actor(_)) => {
                            current_path.is_empty() && (!in_reach || strayed_to.is_some())
                        }
                        (None, NpcTarget::Position(_)) => current_path.is_empty(),
                    };
                    can_take_action = in_reach && pending_action.is_none();
                    reaches_with_rotation = pending_action.is_none()
                        && matches!(current_target, NpcTarget::Actor(_))
                        && bot_surroundings
                            .get(id)
                            .is_some_and(|around| around.distance <= BOT_ROTATION_REACH)
                        && in_sight(sight.as_deref(), spawn.common.position.0, target_pos);
                    // An enemy out of its reach uses what of its rotation reaches from here (`reaching_rotation`.)
                    if !in_reach
                        && pending_action.is_none()
                        && !bot_surroundings.contains_key(id)
                        && timeline.rotation.is_some()
                        && let NpcTarget::Actor(actor) = current_target
                        && in_sight(sight.as_deref(), spawn.common.position.0, target_pos)
                    {
                        let player = crate::server::action::PLAYER_HITBOX_RADIUS;
                        let rotation = timeline.rotation.as_ref().unwrap();
                        let mut game_data = game_data.lock();
                        let reaching = reaching_rotation(
                            rotation,
                            |action| {
                                game_data
                                    .get_action_info(action)
                                    .map_or(0, |info| info.range)
                            },
                            flat_distance(spawn.common.position.0, target_pos),
                            timeline.hitbox_radius.max(player),
                            big_hitboxes.get(actor).copied().unwrap_or(player),
                        );
                        if !reaching.actions.is_empty() || !reaching.ring.is_empty() {
                            reaches_with_rotation = true;
                            from_afar = Some(reaching);
                        }
                    }

                    let current_pos = spawn.common.position.0;
                    // Standing in range of who it's after: forget the path, so it sets off from where it stands when
                    // they move. The old one kept advancing while it stood, and it jumped back and forth along it
                    // when it ran again (2026-10-19 bundle.)
                    if matches!(current_target, NpcTarget::Actor(_))
                        && holds.is_none()
                        && in_reach
                        && strayed_to.is_none()
                        && !current_path.is_empty()
                    {
                        current_path.clear();
                        *last_position = Some(current_pos);
                        *current_path_lerp = 0.0;
                    }
                    // A pet following its owner goes wherever they went: where the navmesh doesn't reach (a hole, or
                    // off its edge), it walks the rest of the way straight. Left to the navmesh, Carbuncle stopped at
                    // the mesh's edge in Lower La Noscea and stepped back and forth there while Kuina stood 17-68
                    // yalms off (Bob's 2026-10-22 bundle.)
                    let following_owner = spawn.common.owner_id.is_valid()
                        && matches!(current_target, NpcTarget::Actor(actor) if *actor == spawn.common.owner_id);
                    if needs_repath {
                        // A chase goes no further than its placement lets it stay (`Placement::chase_goal`.)
                        let chase_to = if matches!(current_target, NpcTarget::Actor(_))
                            && !placement.is_empty()
                        {
                            placement.chase_goal(target_pos, &positions)
                        } else {
                            target_pos
                        };
                        let goal = holds.unwrap_or(strayed_to.unwrap_or(chase_to));
                        // A room's NPC goes no further than its room's edge after anyone (`Room::keep_inside`.)
                        let goal = match room_of(spawn.common.layout_id) {
                            Some(room) => rooms[room].keep_inside(goal),
                            None => goal,
                        };
                        // A party bot's goes no further than the boss room's floor (`Arena::keep_inside`), as a
                        // player keeps off what's past it: the Praetorium's bots walked into its ring after the Death
                        // Claws and the boss on his edge (Bob's mark of 2026-11-26.)
                        let goal = match &arena {
                            Some(arena) if instance.party_bots.contains_key(id) => {
                                arena.keep_inside(goal)
                            }
                            _ => goal,
                        };
                        // Nor into what lies on the ground (`dodge::keep_out`): its edge, as a player after a boss
                        // standing in a pool.
                        let over_hazards =
                            !hazards.is_empty() && instance.party_bots.contains_key(id);
                        let goal = if over_hazards {
                            crate::server::dodge::keep_out(goal, current_pos, &hazards)
                        } else {
                            goal
                        };
                        let gap = if following_owner {
                            f32::INFINITY
                        } else {
                            max_off_mesh_gap
                        };
                        let (mut navmesh_path, mut short) =
                            instance.navmesh.find_path(current_pos, goal);
                        if short
                            && in_content
                            && !instance.party_bots.contains_key(id)
                            && put_in_the_edge(&instance.navmesh, *home, current_pos)
                            && let Some(way) = crate::navmesh::way_from_the_edge(
                                current_pos,
                                |near| instance.navmesh.ground_under(near),
                                |near| {
                                    let (path, short) = instance.navmesh.find_path(near, goal);
                                    (!short && !path.is_empty()).then_some(path)
                                },
                            )
                        {
                            navmesh_path = way;
                            short = false;
                        }
                        let mut path: VecDeque<Vec3A> = navmesh_path.into();
                        // In content no path at all (e.g. starting off the navmesh, among a tree's roots) means walking
                        // straight there: dropping the target there sent To Guard a Guardian's second wave wandering
                        // back to where they appeared, around the tree (2026-10-17 bundle).
                        // Party bots likewise, anywhere: the open world's navmesh has holes too (none around
                        // Summerford Farms' houses), and a bot that can't find a path stood still while its party walked
                        // off (Bob's 2026-10-21 bundle: 550 failed paths, both ends off the mesh.)
                        // And where the navmesh stops short, straight on from there if it's within `gap`.
                        let party_bot = instance.party_bots.contains_key(id);
                        let end = path.back().copied().unwrap_or(current_pos);
                        let straight_on_wanted = if path.is_empty() {
                            in_content || party_bot || following_owner
                        } else {
                            short && Vec3A::distance(end, goal) <= gap
                        };
                        // Only where it can walk it (`straight_on`): otherwise a party bot goes round the way its
                        // player walked (`by_the_footsteps`), and anyone else as near as the navmesh goes.
                        let mut stopped_short = false;
                        if straight_on_wanted {
                            let max_drop = if in_content || party_bot || following_owner {
                                path_max_drop(end, goal)
                            } else {
                                OPEN_WORLD_MAX_DROP
                            };
                            // Where the navmesh ends is near enough to whom it's after: it stops there. Its spot beyond
                            // is past the arena's edge (Garuda at the north wall of the Howling Eye (Hard), Bob's run
                            // of 2026-12-31: the bots' spots behind her were outside it, and each went off round the
                            // arena in his footsteps.)
                            let near_enough = matches!(current_target, NpcTarget::Actor(_))
                                && reaches_from(
                                    sight.as_deref(),
                                    end,
                                    target_pos,
                                    timeline.attack_range,
                                );
                            if straight_on(sight.as_deref(), end, goal, max_drop) {
                                path.push_back(goal);
                            } else if near_enough {
                                stopped_short = true;
                            } else {
                                let navmesh = &instance.navmesh;
                                let way = |a: Vec3A, b: Vec3A| {
                                    walkers_way(navmesh, sight.as_deref(), a, b)
                                };
                                // A bot goes round by its leader's way; an enemy after a player by that player's
                                // (Bob's marks of 2026-12-10 in Western La Noscea, 1359: open-world and quest enemies
                                // stood "as near as the navmesh goes", 4-6 yalms short of him, never attacking).
                                let trail = if party_bot {
                                    bot_trails.get(id)
                                } else if let NpcTarget::Actor(actor) = current_target {
                                    player_trails.get(actor)
                                } else {
                                    None
                                };
                                let round = trail.and_then(|trail| {
                                    by_the_footsteps(trail, current_pos, goal, way)
                                });
                                if flat_distance(current_pos, end) > 1.0 || round.is_some() {
                                    tracing::info!(
                                        "NPC {} (layout {}) at {current_pos}: the navmesh stops at {end} on its way to {goal}, and a wall is between; {}",
                                        id.0,
                                        spawn.common.layout_id,
                                        if round.is_some() {
                                            "round the way its player walked"
                                        } else {
                                            "as near as the navmesh goes"
                                        }
                                    );
                                }
                                match round {
                                    Some(round) => path = round,
                                    None => stopped_short = true,
                                }
                            }
                        }
                        // And round it, not through it (`dodge::way_round`.)
                        if over_hazards {
                            path = crate::server::party_bot::round_hazards(
                                &instance.navmesh,
                                arena.as_ref(),
                                &hazards,
                                current_pos,
                                path.into(),
                            )
                            .into();
                        }
                        let found_path = !path.is_empty() || stopped_short;
                        // Detour's path starts where it stands: no step there.
                        while path
                            .front()
                            .is_some_and(|point| flat_distance(*point, current_pos) < MIN_STEP)
                        {
                            path.pop_front();
                        }
                        // Got to the spot it was walking to: it's done. Kept, the spot made it plan a path to where
                        // it stood forever, so it never wandered again and walked on the spot after a chase
                        // (2026-10-19 bundle.) The spot can be off the navmesh (a spawn point by a wall, where the
                        // mesh is eroded), and the path there then starts at the nearest navmesh point and comes
                        // back, so being there is what counts; that walked a Brass Blade by Horizon out and back
                        // every half second, forever (2026-10-20 bundle.)
                        // And a path whose end is no nearer the spot than where it stands gets it no closer: that's as
                        // near as the navmesh goes. From each of two points by a level 6 pugil's spot (its spawn
                        // point, off the mesh) the path's end was the other one, 0.75 yalms off, so it stepped between
                        // them every half second for 16 minutes (Bob's 2026-10-21 bundle.)
                        let no_closer = path.back().is_some_and(|end| {
                            flat_distance(*end, goal) + NO_CLOSER_MARGIN
                                >= flat_distance(current_pos, goal)
                        });
                        let arrived = matches!(current_target, NpcTarget::Position(_))
                            && !matches!(state, NpcState::OnPath { .. })
                            && (flat_distance(current_pos, goal) <= ARRIVE_DISTANCE
                                || (found_path && (path.is_empty() || no_closer)));
                        if arrived {
                            reset_target_for_path = true;
                            path.clear();
                        }

                        *current_path = path.clone();
                        // Start the new path from where we actually are.
                        *last_position = Some(current_pos);
                        *current_path_lerp = 0.0;

                        // Someone it can't get any nearer to, out in the world: it leaves them alone for a while
                        // (`UNREACHABLE_FOR`) instead of noticing them again at once.
                        let open_world_chase = matches!(current_target, NpcTarget::Actor(_))
                            && !in_content
                            && !party_bot
                            && !following_owner;
                        if open_world_chase
                            && (!found_path || (no_closer && distance > timeline.attack_range))
                            && let NpcTarget::Actor(actor) = current_target
                        {
                            unreachable.push((*id, *actor));
                            reset_target = true;
                        }

                        // Drop the current target if we can't path to them too
                        if !found_path && !arrived {
                            reset_target = true;
                            if *state == NpcState::Wander
                                && !*returning_home
                                && matches!(current_target, NpcTarget::Position(_))
                            {
                                cant_wander.push((*id, spawn.common.layout_id, current_pos));
                            }
                        }

                        if let NpcState::OnPath { layout_id, index } = state {
                            *index += 1;
                            // NOTE: Currently loops for now, although we probably don't want that forever
                            if let Some(path) = instance.zone.cached_paths.get(layout_id)
                                && *index + 1 > path.parent_data.control_points.len()
                            {
                                *index = 0;
                            }
                            reset_target_for_path = true;
                        }
                    }
                } else {
                    can_take_action = false;
                }
            } else {
                can_take_action = false;
            }
            // Not for a second after seizing up with paralysis (`server/paralysis.rs`.)
            let paralysed = paralysis_locked.contains(id);
            let at_mounted = mounted_players.contains(&spawn.common.target_id.object_id)
                || gaoled.contains(&spawn.common.target_id.object_id);
            let rotation_can_act = (can_take_action || reaches_with_rotation)
                && !paralysed
                && !at_mounted
                && !holds_actions
                // (Its rotation waits with the rest: Axe in the Stone's first big megalocrab and its 567.)
                && !timeline_held;
            let can_take_action = can_take_action && !paralysed && !at_mounted && !holds_actions;

            // Only update the timeline on exact second marks. A timeline that always plays (Sastasha's giant clams opening
            // and closing) runs whether or not the NPC is fighting; its actions still need a target. Nothing read the
            // flag before, so the clams never moved (Bob's bundle of 2026-10-23.)
            // A pull-relative timeline (`Timeline::from_pull`): every point due since it last looked, to the half
            // second, on whom it says. One on someone else needs them within the action's range and in sight
            // (`out_of_action_range`.)
            let mut used_timeline = false;
            if timeline.from_pull
                && !paralysed
                && !at_mounted
                && *state == NpcState::Hate
                && spawn.common.target_id.object_id.is_valid()
            {
                // An action it's been walking into reach for (`PendingAction`): used once there, given up after a
                // while; until then nothing else from its timeline comes (it comes after, as after a cast.)
                let ready =
                    pending_action_ready(pending_action, spawn.common.position.0, &positions);
                if ready.is_some() {
                    // It casts where it got to (retail's stayed there, the fighter coming to it.)
                    current_path.clear();
                }
                let mut due: Vec<(TimepointData, bool)> = Vec::new();
                if pending_action.is_none() && !timeline_held {
                    let from = *timeline_checked as f32 * BEHAVIOR_TICK_SECONDS;
                    let to = *timeline_position as f32 * BEHAVIOR_TICK_SECONDS;
                    *timeline_checked = *timeline_position;
                    // A health threshold crossed comes first, and only one a tick (it's a cast); one that restarts
                    // the clock takes the timed points' place this tick.
                    let hp = health_percent.get(id).copied().unwrap_or(100.0);
                    if hp < 100.0 {
                        struck_since.entry(*id).or_insert(now);
                    }
                    let struck = struck_since.get(id).copied();
                    let crossed = timeline
                        .timepoints
                        .iter()
                        .enumerate()
                        .find(|(index, point)| {
                            (point.hp_below.is_some_and(|below| hp <= below)
                                || point
                                    .struck_for
                                    .is_some_and(|seconds| struck_for(struck, now, seconds)))
                                && *timeline_hp_done & (1 << index) == 0
                        });
                    due = if let Some((index, point)) = crossed {
                        *timeline_hp_done |= 1 << index;
                        vec![(point.data.clone(), point.restarts)]
                    } else {
                        timeline
                            .points_between_after(from, to, *timeline_anchor)
                            .into_iter()
                            .map(|point| (point.data.clone(), point.restarts))
                            .collect()
                    };
                    let acts = |(data, _): &(TimepointData, bool)| {
                        matches!(data, TimepointData::Action { .. })
                    };
                    if !timeline.lingers.is_empty() && due.iter().any(acts) {
                        let ticks = in_ticks(timeline.linger(fastrand::f32()));
                        *instance.timeline_stopped.entry(*id).or_default() += ticks;
                    }
                }
                let forced = ready.map(|(data, on)| {
                    due.insert(0, (data, false));
                    on
                });
                for (index, (data, restarts)) in due.into_iter().enumerate() {
                    let forced_on = if index == 0 { forced } else { None };
                    let original = data.clone();
                    if restarts && let TimepointData::Action { action_id, .. } = &data {
                        *timeline_anchor = Some(*action_id);
                        *timeline_position = 0;
                        *timeline_checked = 0;
                    }
                    match data {
                        TimepointData::Action {
                            action_id,
                            lockon,
                            target,
                            facing: faces,
                            reach,
                        } => {
                            let fighting = spawn.common.target_id.object_id;
                            let on = forced_on.unwrap_or_else(|| match target {
                                TimepointTarget::Target => fighting,
                                TimepointTarget::Itself | TimepointTarget::Nobody => *id,
                                TimepointTarget::Other => {
                                    let others: Vec<ObjectId> = enmity
                                        .keys()
                                        .copied()
                                        .filter(|other| *other != fighting)
                                        .collect();
                                    fastrand::choice(&others).copied().unwrap_or(fighting)
                                }
                            });
                            // Too far from whom it's for, or a wall between them: left out
                            // (`out_of_action_range`.)
                            if forced_on.is_none()
                                && reach.is_none()
                                && on != *id
                                && let Some(there) = positions.get(&on).copied()
                            {
                                let range = game_data
                                    .lock()
                                    .get_action_info(action_id)
                                    .map_or(0, |info| info.range);
                                let player = crate::server::action::PLAYER_HITBOX_RADIUS;
                                if out_of_action_range(
                                    range,
                                    flat_distance(spawn.common.position.0, there),
                                    timeline.hitbox_radius.max(player),
                                    big_hitboxes.get(&on).copied().unwrap_or(player),
                                    in_sight(sight.as_deref(), spawn.common.position.0, there),
                                ) {
                                    continue;
                                }
                            }
                            // Out of its reach: it walks there first (`PendingAction`.)
                            if forced_on.is_none()
                                && timeline.fights_from.is_none()
                                && let Some(reach) = reach
                                && on != *id
                                && positions.get(&on).is_some_and(|at| {
                                    Vec3A::distance(spawn.common.position.0, *at) > reach
                                })
                            {
                                *pending_action = Some(PendingAction {
                                    data: original,
                                    on,
                                    reach,
                                    since: Instant::now(),
                                });
                                current_path.clear();
                                continue;
                            }
                            if let Some(lockon) = lockon {
                                new_lockons.push((on, lockon));
                            }
                            let cast_time_seconds = {
                                let mut game_data = game_data.lock();
                                game_data
                                    .get_casttime(action_id)
                                    .map(|(category, cast_time)| {
                                        parameters.get_adjusted_cast_time(category, cast_time)
                                    })
                                    .unwrap_or(0) as f32
                                    / 1000.0
                            };
                            // It faces whom it casts on as it begins (and keeps that facing, its area's, until it
                            // lands.)
                            let at = positions
                                .get(&on)
                                .copied()
                                .unwrap_or(spawn.common.position.0);
                            // An attack around or in front of itself goes the way it faces: its target's (retail's
                            // Kottos began each Colossal Slam, 28546, facing the tank, -1.94 with the tank at -1.94 and
                            // 1.04 at 0.97, Bob's capture of 2026-10-25. Kawari left it facing wherever its last leap
                            // had, so the cone always went the same way and caught nobody, Bob's bundle of 2026-10-26.)
                            let facing = match (target, faces) {
                                (TimepointTarget::Itself, TimepointFacing::Player) => {
                                    let here = spawn.common.position.0;
                                    player_positions
                                        .iter()
                                        .copied()
                                        .min_by(|a, b| {
                                            flat_distance(here, *a)
                                                .total_cmp(&flat_distance(here, *b))
                                        })
                                        .or_else(|| positions.get(&fighting).copied())
                                }
                                (TimepointTarget::Itself, TimepointFacing::AnyFoe) => {
                                    let foes: Vec<Vec3A> = enmity
                                        .keys()
                                        .filter_map(|foe| positions.get(foe).copied())
                                        .collect();
                                    fastrand::choice(&foes)
                                        .copied()
                                        .or_else(|| positions.get(&fighting).copied())
                                }
                                (TimepointTarget::Itself, TimepointFacing::AsItStands) => None,
                                (TimepointTarget::Itself, _) => positions.get(&fighting).copied(),
                                _ if on != *id => Some(at),
                                _ => None,
                            };
                            if let Some(facing) = facing {
                                let here = spawn.common.position.0;
                                if flat_distance(here, facing) >= MIN_STEP {
                                    spawn.common.rotation =
                                        f32::atan2(facing.x - here.x, facing.z - here.z);
                                }
                            }
                            let request = ActionRequest {
                                action_id,
                                action_type: ActionType::Action,
                                rotation1: spawn.common.rotation,
                                target: ObjectTypeId {
                                    object_id: on,
                                    object_type: ObjectTypeKind::None,
                                },
                                ..Default::default()
                            };
                            *cast = Some(NpcCast {
                                until: Instant::now() + Duration::from_secs_f32(cast_time_seconds),
                                length: Duration::from_secs_f32(cast_time_seconds),
                                target_position: at,
                                rotation: spawn.common.rotation,
                                action_id,
                                target: on,
                            });
                            new_action_requests.push((*id, request, cast_time_seconds));
                            used_timeline = true;
                        }
                        TimepointData::TimelineState { states } => {
                            new_timeline_states.push((spawn.gimmick_id, states));
                        }
                        TimepointData::Invulnerability { invulnerable } => {
                            *currently_invulnerable = invulnerable;
                        }
                        TimepointData::Pose { lines, holds } => {
                            // Once a fight, whichever of its poses came due first.
                            if !lines.is_empty() && strike_pose(timeline_hp_done) {
                                let line = lines[fastrand::usize(..lines.len())];
                                new_poses.push((*id, spawn.common.name_id, line, holds));
                            }
                        }
                    }
                }
            }

            if !timeline.from_pull
                && (can_take_action || timeline.timeline_always_plays)
                && (*timeline_position % 2) == 0
            {
                // TODO: something worth thinking about is whether to simplify timeline_always_play, and have it always play anyway but skip Action points?

                // NOTE: the "+ 0.5" is a hack to ensure the last timepoint is always counted
                let timeline_position_seconds = *timeline_position / 2;
                let real_timeline_position =
                    timeline_position_seconds as f32 % (timeline.duration() as f32 + 0.5);
                for timepoint in timeline.points_at(real_timeline_position as i32) {
                    match &timepoint.data {
                        TimepointData::Action {
                            action_id, lockon, ..
                        } => {
                            if spawn.common.target_id.object_id.is_valid() && can_take_action {
                                if let Some(lockon) = lockon {
                                    new_lockons.push((spawn.common.target_id.object_id, *lockon));
                                }
                                let (category, cast_time);
                                {
                                    let mut game_data = game_data.lock();
                                    (category, cast_time) =
                                        game_data.get_casttime(*action_id).unwrap();
                                }
                                let adjusted_cast_time =
                                    parameters.get_adjusted_cast_time(category, cast_time);
                                let cast_time_seconds = (adjusted_cast_time as f32) / 1000.0;
                                let request = ActionRequest {
                                    action_id: *action_id,
                                    action_type: ActionType::Action,
                                    rotation1: spawn.common.rotation,
                                    target: spawn.common.target_id,
                                    ..Default::default()
                                };
                                *cast = Some(NpcCast {
                                    until: Instant::now()
                                        + Duration::from_secs_f32(cast_time_seconds),
                                    length: Duration::from_secs_f32(cast_time_seconds),
                                    target_position: target_actor_pos
                                        .get(&spawn.common.target_id.object_id)
                                        .copied()
                                        .unwrap_or(spawn.common.position.0),
                                    rotation: spawn.common.rotation,
                                    action_id: *action_id,
                                    target: spawn.common.target_id.object_id,
                                });
                                new_action_requests.push((*id, request, cast_time_seconds));
                            }
                        }
                        TimepointData::TimelineState { states } => {
                            // Find the event object bound to our gimmick.
                            let gimmick_id = spawn.gimmick_id;
                            new_timeline_states.push((gimmick_id, states.clone()));
                        }
                        TimepointData::Invulnerability { invulnerable } => {
                            *currently_invulnerable = *invulnerable;
                        }
                        // (A pose is a fight's: timelines counted from the pull have them.)
                        TimepointData::Pose { .. } => {}
                    }
                }
            }

            // Its class rotation, checked every tick (it keeps its own pace.)
            let mut used_rotation = used_timeline;
            if rotation_can_act
                && !used_timeline
                && let Some(rotation) = from_afar.as_ref().or(timeline.rotation.as_ref())
                && spawn.common.target_id.object_id.is_valid()
            {
                let target = spawn.common.target_id.object_id;
                let hostile = players_enemies
                    .get(spawn.common.battalion as usize)
                    .copied()
                    .unwrap_or(false);
                let allies = if rotation.actions.iter().any(|entry| entry.on_ally.is_some()) {
                    allies_by_base
                        .iter()
                        .filter(|((side, _), (_, ally))| *side == hostile && ally != id)
                        .map(|((_, base), (_, ally))| (*base, *ally))
                        .collect()
                } else {
                    HashMap::new()
                };
                // The others of its side, for an entry with `ally_hp_below` (a heal).
                let side = if rotation
                    .actions
                    .iter()
                    .any(|entry| entry.ally_hp_below.is_some() || entry.heals_below.is_some())
                {
                    side_health
                        .iter()
                        .filter(|(side, _, ally, _)| *side == hostile && ally != id)
                        .map(|(_, _, ally, health)| (*ally, *health))
                        .collect()
                } else {
                    Vec::new()
                };
                let situation = Situation {
                    now: Instant::now(),
                    target,
                    target_hp: health_percent.get(&target).copied().unwrap_or(100.0),
                    self_hp: health_percent.get(id).copied().unwrap_or(100.0),
                    allies,
                    side,
                    // For an entry `at_random_foe`: one of those it's fighting, at random.
                    random_foe: {
                        let foes: Vec<ObjectId> = enmity.keys().copied().collect();
                        fastrand::choice(&foes).copied()
                    },
                    // (A heal for the players is only its side's when they are.)
                    players: if hostile {
                        Vec::new()
                    } else {
                        players_health.clone()
                    },
                    itself: *id,
                    statuses: status_effects.ids().collect(),
                };
                let mut game_data = game_data.lock();
                let ranges: HashMap<u32, i8> = rotation
                    .ring
                    .iter()
                    .map(|step| {
                        let range = game_data
                            .get_action_info(step.action)
                            .map_or(0, |info| info.range);
                        (step.action, range)
                    })
                    .collect();
                let range_of = |action: u32| ranges.get(&action).copied().unwrap_or(0);
                let target_distance = target_actor_pos
                    .get(&target)
                    .map_or(0.0, |there| flat_distance(spawn.common.position.0, *there));
                let mut mechanics = |action| game_data.get_action_mechanics(action);
                // A party bot whose job has a rotation script (`bot_rotation`) uses what that picks; anyone else
                // follows their timeline's rotation.
                let chosen = match bot_surroundings.get(id) {
                    Some(around) => bot_choice(
                        *id,
                        spawn,
                        status_effects,
                        rotation_state,
                        around,
                        &situation,
                        target,
                    ),
                    None => rotation_state
                        .choose(rotation, &situation, &mut mechanics)
                        .filter(|action_id| {
                            from_afar.is_none()
                                || rotation.ring.is_empty()
                                || ring_reaches(
                                    rotation,
                                    *action_id,
                                    range_of(*action_id),
                                    target_distance,
                                    timeline.hitbox_radius,
                                    big_hitboxes.get(&target).copied().unwrap_or_default(),
                                )
                        })
                        .map(|action_id| {
                            // Its target, or the ally an `on_ally` entry goes on.
                            let target = rotation
                                .actions
                                .iter()
                                .find(|entry| entry.action == action_id)
                                .and_then(|entry| situation.target_for(entry))
                                .unwrap_or(target);
                            (action_id, target)
                        }),
                };
                // A cast doesn't begin on the tick it took a step: the step's ActorMove goes out with it and the
                // client walks it half a second into the cast bar. Retail's casters had stopped: the last step before
                // a cast came at least 0.09 s before it and none with it (every cast of 29171, 29173, 29174, 29181 and
                // 29182 by Castrum Meridianum's 14569, 14570, 14573, 14578 and 14663 in Bob's captures 50e72631
                // and 9ba7d981; Bob's run of 2026-11-21: "the enemies aren't waiting to cast their area of effect
                // action before moving"). It begins the next tick, standing.
                if let Some((action_id, target)) = chosen
                    && let action_mechanics = mechanics(action_id)
                    // (Nor while it's to get out from in front of the boss: one cast after the other kept it there.)
                    && begins_now(
                        stepped
                            || crate::server::party_bot::leaves_the_front(
                                &instance.in_the_front,
                                *id,
                                situation.now,
                            ),
                        game_data
                            .get_casttime(action_id)
                            .map_or(0, |(_, cast_time)| cast_time),
                    )
                {
                    let target_id = ObjectTypeId {
                        object_id: target,
                        ..spawn.common.target_id
                    };
                    rotation_state.record(
                        rotation,
                        action_id,
                        target,
                        situation.now,
                        action_mechanics,
                    );
                    if let Some((category, cast_time)) = game_data.get_casttime(action_id) {
                        // (At once under Dualcast, as X'rhun's 7875, 7876 and every other 7882; The Crimson Duelist.)
                        let cast_time =
                            if crate::server::action::casts_at_once(status_effects, action_id) {
                                0
                            } else {
                                parameters.get_adjusted_cast_time(category, cast_time)
                            };
                        let cast_time_seconds = cast_time as f32 / 1000.0;
                        *cast = Some(NpcCast {
                            until: Instant::now() + Duration::from_secs_f32(cast_time_seconds),
                            length: Duration::from_secs_f32(cast_time_seconds),
                            target_position: target_actor_pos
                                .get(&target)
                                .or_else(|| positions.get(&target))
                                .copied()
                                .unwrap_or(spawn.common.position.0),
                            rotation: spawn.common.rotation,
                            action_id,
                            target,
                        });
                        let request = ActionRequest {
                            action_id,
                            action_type: ActionType::Action,
                            rotation1: spawn.common.rotation,
                            target: target_id,
                            ..Default::default()
                        };
                        new_action_requests.push((*id, request, cast_time_seconds));
                        used_rotation = true;
                    }
                }
            }

            // Auto-attack every few seconds, counting from when we picked up our target.
            if *state == NpcState::Hate {
                *autoattack_timing += 1;
            }
            // Not as it begins a cast: the auto-attack's own (instant) cast record took the cast's place, so the NPC
            // swung, walked and turned through its cast bar and its area went off facing wherever it turned (Kottos,
            // Bob's bundle of 2026-10-26.)
            // On retail's clock (`Timeline::auto_attack`) it swings when due, to the task tick: one due before the
            // next tick goes off then (`swing_in`), and the one after is counted from when it was due.
            let now = Instant::now();
            // Slow and the hastes, as a player's (`modifiers::haste`): a familiar's Hundred Fists, an enemy slowed by one.
            let haste = crate::server::modifiers::haste(status_effects);
            let clock_swing = timeline.auto_attack.as_ref().map(|clock| {
                swing_in(
                    instance.auto_attack_due.get(id).copied(),
                    now,
                    Duration::from_millis(crate::server::SERVER_TICK_MILLISECONDS as u64),
                )
                .map(|delay| (clock.every * haste as f32 / 100.0, delay))
            });
            let due = match clock_swing {
                Some(swing) => swing.is_some(),
                None => *autoattack_timing * 100 >= NPC_AUTO_ATTACK_TICKS * haste as i64,
            };
            if can_take_action
                && !used_rotation
                && cast.is_none_or(|cast| cast.until <= Instant::now())
                && spawn.common.target_id.object_id.is_valid()
                && timeline.autoattack_action_id != 0
                && due
                && auto_attacks(instance.attacks_held.contains(id))
            {
                *autoattack_timing = 0;
                let mut swing_delay = 0.0;
                if let Some(Some((every, delay))) = clock_swing {
                    swing_delay = delay.as_secs_f32();
                    let due = instance.auto_attack_due.get(id).copied().unwrap_or(now);
                    // Late (out of reach, or casting, when it was due): the next counts from now.
                    let from = if due + Duration::from_secs(1) < now {
                        now
                    } else {
                        due
                    };
                    let second = timeline
                        .auto_attack
                        .as_ref()
                        .and_then(|clock| clock.second)
                        .filter(|_| instance.first_swings.remove(id));
                    let next = second.map_or(every, |[soonest, latest]| {
                        soonest + fastrand::f32() * (latest - soonest)
                    });
                    instance
                        .auto_attack_due
                        .insert(*id, from + Duration::from_secs_f32(next));
                }
                let auto_attack = timeline.autoattack_with(status_effects.ids());
                // Casters' "auto-attacks" are spells with a cast bar.
                let cast_time;
                {
                    let mut game_data = game_data.lock();
                    cast_time = game_data
                        .get_casttime(auto_attack)
                        .map(|(category, cast_time)| {
                            parameters.get_adjusted_cast_time(category, cast_time)
                        })
                        .unwrap_or(0);
                }
                let request = ActionRequest {
                    action_id: auto_attack,
                    action_type: ActionType::Action,
                    rotation1: spawn.common.rotation,
                    target: spawn.common.target_id,
                    ..Default::default()
                };
                let cast_time_seconds = cast_time as f32 / 1000.0;
                *cast = Some(NpcCast {
                    until: Instant::now()
                        + Duration::from_secs_f32(swing_delay + cast_time_seconds),
                    length: Duration::from_secs_f32(cast_time_seconds),
                    target_position: target_actor_pos
                        .get(&spawn.common.target_id.object_id)
                        .copied()
                        .unwrap_or(spawn.common.position.0),
                    rotation: spawn.common.rotation,
                    action_id: auto_attack,
                    target: spawn.common.target_id.object_id,
                });
                if swing_delay > 0.0 {
                    swing_delays.insert(*id, swing_delay);
                }
                new_action_requests.push((*id, request, cast_time_seconds));
            }

            if reset_target {
                if *state == NpcState::Hate {
                    dropped_targets.push(*id);
                }
                instance.auto_attack_due.remove(id);
                *current_target = None;
                *state = NpcState::natural_state_of(spawn);
                spawn.common.target_id = ObjectTypeId::default();

                // Back to its post at a walk, still watching (retail's Horizon guard took on a second monster on the
                // way), rather than giving up like a leashed enemy.
                if stands_at_post
                    && was_after_someone
                    && !*returning_home
                    && !in_content
                    && flat_distance(spawn.common.position.0, *home) > ARRIVE_DISTANCE
                {
                    *current_target = Some(NpcTarget::Position(*home));
                    current_path.clear();
                    *current_path_lerp = 0.0;
                }
            }

            if reset_target_for_path {
                // Home at its post: it turns to face the way it did (retail's guard turned back to its spawn
                // rotation on the spot.)
                if stands_at_post
                    && matches!(current_target, Some(NpcTarget::Position(goal)) if flat_distance(*goal, *home) < MIN_STEP)
                    && (spawn.common.rotation - *home_rotation).abs() > 0.01
                {
                    spawn.common.rotation = *home_rotation;
                    actor_moves.push((
                        *id,
                        FromServer::ActorMove(
                            *id,
                            spawn.common.position,
                            *home_rotation,
                            MoveAnimationType::WALKING_OR_LANDING,
                            MoveAnimationState::None,
                            JumpState::NoneOrFalling,
                            Some((NPC_WALK_SPEED * 10.0) as u8),
                        ),
                    ));
                }
                *current_target = None;
            }

            // update common spawn
            for msg in &actor_moves {
                if let (_, FromServer::ActorMove(msg_id, pos, rotation, ..)) = msg
                    && *id == *msg_id
                {
                    spawn.common.position = *pos;
                    spawn.common.rotation = *rotation;
                }
            }
        }
    }

    // Party bots keep to the ground: walking straight where there's no navmesh path, a line between two points went
    // through a slope's rise, 2 yalms under the floor (Bob's Sastasha bundle of 2026-10-23); each step is set on the
    // navmesh's floor under it, where there is one.
    // (With the zone's collision they're on its floor already.)
    for (id, msg) in &mut actor_moves {
        if let FromServer::ActorMove(_, position, ..) = msg
            && instance.collision.is_none()
            && instance.party_bots.contains_key(id)
            && let Some(ground) = instance.navmesh.ground_under(position.0)
        {
            position.0.y = ground.y;
            if let Some(actor) = instance.find_actor_mut(*id) {
                actor.get_common_spawn_mut().position.0.y = ground.y;
            }
        }
    }

    // inform clients of the NPCs new positions
    for (id, msg) in actor_moves {
        let mut network = network.lock();
        network.send_in_range_instance(id, instance, msg, DestinationNetwork::ZoneClients);
    }

    instance.npc_arrivals.extend(arrivals);

    // The lock-on markers, from their targets to everyone around (retail: ActorControl 34 from the tank, the moment the
    // boss's cast began.)
    for (target, lockon) in new_lockons {
        network.lock().send_ac_in_range_inclusive_instance(
            instance,
            target,
            ActorControlCategory::ShowLockonVfx { id: lockon, target },
        );
    }

    // A director that answers what a boss does hears of each action as it begins (`onActorCast`.)
    let begun: Vec<(u32, u32, ObjectId, Option<(Position, ObjectId)>)> = new_action_requests
        .iter()
        .filter_map(|(id, request, _)| {
            let layout_id = instance.find_actor(*id)?.get_common_spawn().layout_id;
            // Where its target stands as it begins (the Thousand Maws of Toto-Rak's last boss's eggs land there), and
            // who it is (the Navel's gaols hold them.)
            let target = instance
                .find_actor(request.target.object_id)
                .map(|target| (target.position(), request.target.object_id));
            Some((layout_id, request.action_id, *id, target))
        })
        .collect();
    if let Some(director) = instance.directors.first_mut() {
        for (layout_id, action_id, id, target) in begun {
            director.on_actor_cast(layout_id, action_id, id, target);
        }
    }

    for (id, request, cast_time) in new_action_requests {
        // Once it's where its step takes it, and its last action is over (`own_action_over`.)
        if cast_time > 0.0 {
            let wait = own_action_over(instance, id, Instant::now());
            if !wait.is_zero() {
                if let Some(NetworkedActor::Npc {
                    cast: Some(cast), ..
                }) = instance.find_actor_mut(id)
                {
                    cast.until += wait;
                }
                instance.insert_task(
                    ClientId::default(),
                    id,
                    wait,
                    QueuedTaskData::NpcBegins { request, cast_time },
                );
                continue;
            }
        }
        let swing_delay = swing_delays.get(&id).copied().unwrap_or(0.0);
        begin_action(
            &network,
            &game_data,
            instance,
            id,
            request,
            cast_time,
            swing_delay,
        );
    }

    // Poses: the line and its action timeline to everyone in range, and the NPC does nothing else meanwhile.
    instance.struck_since = struck_since;
    instance.bots_going_to = bots_going_to;
    for (actor_id, own_name, line, holds) in new_poses {
        let name_id = match game_data.lock().get_npc_yell_name_id(line.yell) {
            Some(name_id) if name_id != 0 => name_id,
            _ => own_name,
        };
        let mut network = network.lock();
        for message in pose_messages(actor_id, name_id, line, fastrand::u32(..POSE_ROLLS)) {
            network.send_in_range_instance(
                actor_id,
                instance,
                message,
                DestinationNetwork::ZoneClients,
            );
        }
        instance
            .busy_npcs
            .insert(actor_id, Instant::now() + Duration::from_secs_f32(holds));
    }

    for (gimmick_id, states) in new_timeline_states {
        let actor_id;
        {
            actor_id = instance.find_object_by_bind_layout_id(gimmick_id);
        }
        if let Some(actor_id) = actor_id {
            let mut network = network.lock();
            set_shared_group_timeline_state(instance, &mut network, actor_id, &states);
        }
    }

    // Say which NPCs stand still because the navmesh doesn't let them wander, once each, and only the first few.
    for (id, layout_id, position) in cant_wander {
        if instance.stuck_wanderers.insert(id) {
            let count = instance.stuck_wanderers.len();
            if count <= STUCK_WANDERERS_LOGGED {
                tracing::warn!(
                    "NPC {layout_id} can't wander from {position:?} in zone {}: no navmesh path there",
                    instance.zone.id
                );
            } else if count == STUCK_WANDERERS_LOGGED + 1 {
                tracing::warn!(
                    "More NPCs can't wander in zone {} (not logging the rest)",
                    instance.zone.id
                );
            }
        }
    }

    // Nobody claims those that gave up a chase any more.
    for id in gave_up {
        first_attack::clear(&mut network.lock(), instance, id);
    }

    for pair in unreachable {
        let hp = instance
            .actors
            .get(&pair.0)
            .map_or(0, |npc| npc.get_common_spawn().health_points);
        instance
            .unreachable
            .insert(pair, (now + UNREACHABLE_FOR, hp));
    }

    // Those that lost their target sheathe their weapon, unless they find another one in the meantime.
    for id in dropped_targets {
        instance.insert_task(
            ClientId::default(),
            id,
            NPC_SHEATHE_DELAY,
            QueuedTaskData::SheatheWeapon,
        );
    }

    // Who has just taken someone on shows it, and its director hears.
    for (id, engaging) in &newly_acquired_targets {
        let Some(NetworkedActor::Npc {
            state,
            navmesh_target: Some(NpcTarget::Actor(target)),
            spawn,
            ..
        }) = instance.actors.get(id)
        else {
            continue;
        };
        if out_of_the_fight(instance, *id, state) {
            continue;
        }
        let (layout_id, target) = (spawn.common.layout_id, *target);
        show_target_taken(&mut network.lock(), instance, *id, target, *engaging);
        if let Some(director) = &mut instance.directors.first_mut() {
            director.on_actor_aggro(layout_id, target);
        }
    }

    add_haters(instance, haters);
}

/// The hate list: for everyone in a fight, the NPCs that hate them (whom the HaterList shows, and what keeps a player in
/// combat.)
pub(crate) fn add_haters(instance: &Instance, haters: &mut HashMap<ObjectId, Vec<ObjectId>>) {
    for (id, actor) in &instance.actors {
        let NetworkedActor::Npc {
            state,
            navmesh_target,
            enmity,
            ..
        } = actor
        else {
            continue;
        };
        if out_of_the_fight(instance, *id, state) {
            continue;
        }
        // Everyone on its enmity list has it as a hater, whoever it's going for: retail's HaterList kept each
        // enemy that had the player on its list, at 0-1 % while the tank held it (Bob's Copperbell Mines capture
        // with Duty Support, 2026-10-25). Counted from its target only, an enemy left the player's list the
        // moment the tank took it, and was always at 100 % while it was there.
        // And whom it's after, only in a fight: whoever walks with someone has them as its target too, and a party's
        // bots came up on the player's enemy list for two seconds as they fell in behind him between two fights (Bob's
        // mark of 2026-12-23, Snowcloak: "my party members was on my enmity list".)
        let after = match navmesh_target {
            Some(NpcTarget::Actor(target)) if *state == NpcState::Hate => Some(target),
            _ => None,
        };
        for hated in enmity.keys().chain(after) {
            let list = haters.entry(*hated).or_default();
            if !list.contains(id) {
                list.push(*id);
            }
        }
    }
}

/// An enemy's new target, as the clients see it. Taking the fight up (`engaging`) it draws its weapon, goes into battle
/// and then shows its target, in that order and in the one tick (ActorControl 0 `[1, 1]`, 4 `[1]`, then SetTarget: all
/// 34 in Bob's Recorder exports of the Praetorium, the Porta Decumana and The Ultimate Weapon's last battle); going after
/// someone else in the fight it only shows the new target (15 of 15, none with 0 or 4: the Porta Decumana's second boss
/// turning to the Duty Support tank 1.03 s after the player pulled him.) Kawari sent SetTarget first, and all three
/// again at every change of target.
pub(crate) fn show_target_taken(
    network: &mut NetworkState,
    instance: &Instance,
    id: ObjectId,
    target: ObjectId,
    engaging: bool,
) {
    if engaging {
        // Draw their weapon, so they stay in their battle stance between attacks.
        network.send_ac_in_range_instance(
            instance,
            id,
            ActorControlCategory::ToggleWeapon {
                shown: true,
                unk_flag: 1,
                unk2: 0,
            },
        );
        network.send_ac_in_range_instance(
            instance,
            id,
            ActorControlCategory::SetBattle { battle: true },
        );
    }
    network.send_in_range_instance(
        id,
        instance,
        FromServer::ActorControlTarget(
            id,
            ObjectTypeId {
                object_id: target,
                object_type: ObjectTypeKind::None,
            },
            ActorControlCategory::SetTarget,
        ),
        DestinationNetwork::ZoneClients,
    );
}

/// Whether an NPC shows no fight yet: neither its target nor its battle stance, nor a place on anyone's hater list (so no
/// one is put in combat by it). The dead, a director's helpers (`hold_bnpc`) and quest escorts; and everyone before the duty begins
/// (`Instance::awaiting_commence`): retail's player was out of combat through Notorious Biggs' opening (Bob's
/// Chronofoil capture 689b15da), Kawari's in combat before it started (Bob's bundle 20261111-194208.)
pub(crate) fn out_of_the_fight(instance: &Instance, id: ObjectId, state: &NpcState) -> bool {
    *state == NpcState::Dead
        || *state == NpcState::AoeTest
        || instance.held_npcs.contains(&id)
        || instance.awaiting_commence
        // A quest's escort hates no one, and the owner it walks after least of all: following them made them its
        // target, which put it on their enemy list (Bob, 2026-12-03: "kuplo kopp was showing up on my enimity list".)
        || instance.escorts.contains_key(&id)
}

/// A party wipe in a duty (`server/wipe.rs`): every enemy that was fighting, or hurt, goes back to where it began, whole,
/// forgetting whom it hated, out of battle, its cast and its director's hold on it (`busy_bnpc`, `root_bnpc`) gone, as
/// everyone is sent back to the start. Retail (the Stone Vigil, Bob's Chronofoil capture 1cefedf4 of 2026-11-07, three
/// wipes): the bosses were back where they began at full health when the party returned, and fought anew when pulled;
/// Kawari's first boss stayed in battle with them and chased the party to the entrance (Bob's bundle 20261107-212704).
/// Returns the NPCs reset.
/// Who an NPC never notices: whoever can't be targeted (DisplayFlag 0x8 in their spawn, as retail sends it, or made so
/// by a director's `set_targetable`). The Howling Eye's monoliths (237, display flags 0x40208) are only in the way of
/// Garuda's attacks, and Kawari's Garuda went after one as soon as she was out (Bob's bundle 20261111-125206); retail's
/// chose a player or a Duty Support member every time (Bob's Chronofoil captures 6a5244ec, 09ecf8e7, 6c495fc4). A
/// director's `set_hate` still sets one on them (the razor plumes go for the monoliths, as retail's did.)
pub(crate) fn unnoticed(instance: &Instance) -> HashSet<ObjectId> {
    instance
        .actors
        .iter()
        .filter(|(id, actor)| {
            cannot_be_targeted(instance, **id)
                || matches!(actor, NetworkedActor::Npc { spawn, .. }
                    if spawn.common.display_flags.contains(kawari::ipc::zone::DisplayFlag::UNK2))
        })
        .map(|(id, _)| *id)
        .collect()
}

/// Whether an NPC stands off the navmesh about where it was put down (`home`), in an arena's edge: it comes onto the
/// navmesh from there whatever's between (`navmesh::way_from_the_edge`.) One that ran or was knocked there doesn't: the
/// navmesh keeps a walker's width from walls, and what's within reach of there can be the next room.
fn put_in_the_edge(navmesh: &crate::navmesh::Navmesh, home: Vec3A, here: Vec3A) -> bool {
    flat_distance(home, here) <= EDGE_FROM_HOME
        && navmesh.is_available()
        && navmesh.ground_under(here).is_none()
}

/// How far from where it was put down (yalms) an NPC is still coming out of the edge (`put_in_the_edge`): as far as the
/// navmesh is looked for from there, and a step.
const EDGE_FROM_HOME: f32 = 3.0;

/// Whom an enemy goes after: the one its director fixed it on (`Instance::fixed_targets`) while that one's still about (on
/// its enmity list, which those gone leave), or whoever it hates the most (`most_hated`.)
pub(crate) fn whom_it_goes_for(
    fixed: Option<ObjectId>,
    enmity: &HashMap<ObjectId, u32>,
    gaoled: &HashSet<ObjectId>,
    current_actor: Option<ObjectId>,
) -> Option<ObjectId> {
    fixed
        .filter(|target| enmity.contains_key(target))
        .or_else(|| most_hated(enmity, gaoled, current_actor))
}

/// Lets go those that stood till they were hurt (`Instance::standing_till_hit`) and are, or have stood their time.
pub(crate) fn stand_no_longer(instance: &mut Instance, now: Instant) {
    let mut standing = std::mem::take(&mut instance.standing_till_hit);
    standing.retain(|id, until| {
        *until > now
            && instance.find_actor(*id).is_some_and(|actor| {
                let common = actor.get_common_spawn();
                common.health_points >= common.max_health_points
            })
    });
    instance.standing_till_hit = standing;
}

/// Whom an enemy goes after: whoever it hates the most, the one it's on already on a tie, and no one in a granite gaol
/// (`gaoled`) while there's anyone else.
pub(crate) fn most_hated(
    enmity: &HashMap<ObjectId, u32>,
    gaoled: &HashSet<ObjectId>,
    current: Option<ObjectId>,
) -> Option<ObjectId> {
    let everyone_gaoled = enmity.keys().all(|actor| gaoled.contains(actor));
    enmity
        .iter()
        .filter(|(actor, _)| everyone_gaoled || !gaoled.contains(actor))
        .max_by_key(|(actor, amount)| (**amount, Some(**actor) == current))
        .map(|(actor, _)| *actor)
}

/// Whether an NPC can't be targeted now: made so by a director (`set_targetable`, or `set_targetable(who, false,
/// true)` with no packet, for one the client already shows so from its spawn), or one of the party's held by a gaol
/// (`Instance::incapacitated_party`). The party's bots leave it be and no area action lands on it
/// (`action::beyond_area_actions`); enemies don't notice it either (`unnoticed`, which adds DisplayFlag 0x8 for them).
pub(crate) fn cannot_be_targeted(instance: &Instance, id: ObjectId) -> bool {
    instance.untargetable_npcs.contains(&id) || instance.incapacitated_party.contains(&id)
}

/// `players_enemies`: the battalions at war with the players' (`GameData::get_battalion_enemies`).
pub fn reset_after_wipe(
    network: &mut NetworkState,
    players_enemies: &[bool],
    instance: &mut Instance,
) -> Vec<ObjectId> {
    let ids: Vec<ObjectId> = instance
        .actors
        .iter()
        // NPCs only, before anything asks for their spawn: an event object's or a coffer's has none (asking brought the
        // world server down at a wipe in the Stone Vigil, Bob's bundle 20261107-215105.)
        .filter(|(id, actor)| {
            matches!(actor, NetworkedActor::Npc { state, enmity, spawn, .. }
                if *state != NpcState::Dead
                    && spawn.common.health_points > 0
                    && (*state == NpcState::Hate
                        || !enmity.is_empty()
                        || spawn.common.health_points < spawn.common.max_health_points))
                && !instance.party_bots.contains_key(id)
                && crate::server::action::at_war(players_enemies, actor)
        })
        .map(|(id, _)| *id)
        .collect();
    for id in &ids {
        instance.busy_npcs.remove(id);
        instance.struck_since.remove(id);
        instance.rooted_npcs.remove(id);
        instance.standing_till_hit.remove(id);
        instance.auto_attack_due.remove(id);
        let Some(NetworkedActor::Npc {
            spawn,
            state,
            enmity,
            navmesh_target,
            navmesh_path,
            navmesh_path_lerp,
            last_position,
            cast,
            home,
            home_rotation,
            returning_home,
            autoattack_timing,
            ..
        }) = instance.actors.get_mut(id)
        else {
            continue;
        };
        enmity.clear();
        *state = NpcState::natural_state_of(spawn);
        *navmesh_target = None;
        navmesh_path.clear();
        *navmesh_path_lerp = 0.0;
        *last_position = Some(*home);
        *cast = None;
        *returning_home = false;
        *autoattack_timing = 0;
        spawn.common.target_id = ObjectTypeId::default();
        spawn.common.position = Position(*home);
        spawn.common.rotation = *home_rotation;
        spawn.common.health_points = spawn.common.max_health_points;
        let (position, rotation) = (spawn.common.position, spawn.common.rotation);
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorSetPos(ActorSetPos {
            position,
            rotation,
            ..Default::default()
        }));
        network.send_to_instance(
            ObjectId::default(),
            instance,
            FromServer::PacketSegment(ipc, *id),
            DestinationNetwork::ZoneClients,
        );
        network.send_ac_in_range_instance(
            instance,
            *id,
            ActorControlCategory::SetBattle { battle: false },
        );
        network.send_in_range_instance(
            *id,
            instance,
            FromServer::ActorControlTarget(
                *id,
                ObjectTypeId::default(),
                ActorControlCategory::SetTarget,
            ),
            DestinationNetwork::ZoneClients,
        );
    }
    ids
}

/// The fight is over (a quest battle won): every NPC stops fighting and stays out of it. Retail, the moment
/// Victory in Peril's boss fell: the allies sheathed and left battle (ActorControl ToggleWeapon 0, SetBattle 0) and
/// dropped their targets half a second later (ActorControlTarget SetTarget 0), and the player left battle (Bob's
/// Chronofoil capture of 2026-10-21, the won run). Enemies still standing (none were in that run) stop the same way;
/// left to it, the last two archers killed the allied conjurer and shot the player through the closing scene (Bob's
/// bundle of 2026-10-22.)
pub fn end_fight(instance: &mut Instance, network: &mut NetworkState) {
    let mut npcs = Vec::new();
    let mut players = Vec::new();
    for (id, actor) in &mut instance.actors {
        match actor {
            NetworkedActor::Npc {
                spawn,
                state,
                enmity,
                navmesh_target,
                navmesh_path,
                cast,
                ..
            } => {
                if *state == NpcState::Dead {
                    continue;
                }
                enmity.clear();
                *state = NpcState::natural_state_of(spawn);
                *navmesh_target = None;
                navmesh_path.clear();
                *cast = None;
                spawn.common.target_id = ObjectTypeId::default();
                npcs.push(*id);
            }
            NetworkedActor::Player { .. } => players.push(*id),
            _ => {}
        }
    }
    instance.fight_over = true;
    for id in npcs {
        network.send_ac_in_range_instance(
            instance,
            id,
            ActorControlCategory::ToggleWeapon {
                shown: false,
                unk_flag: 1,
                unk2: 1,
            },
        );
        network.send_ac_in_range_instance(
            instance,
            id,
            ActorControlCategory::SetBattle { battle: false },
        );
        network.send_in_range_instance(
            id,
            instance,
            FromServer::ActorControlTarget(
                id,
                ObjectTypeId::default(),
                ActorControlCategory::SetTarget,
            ),
            DestinationNetwork::ZoneClients,
        );
    }
    // Retail sent the player's as an ActorControl about themselves, to them too.
    for id in players {
        network.send_in_range_inclusive_instance(
            id,
            instance,
            FromServer::ActorControl(id, ActorControlCategory::SetBattle { battle: false }),
            DestinationNetwork::ZoneClients,
        );
    }
}

/// How fast an NPC runs (yalms a second): its timeline's, or an ordinary enemy's.
fn run_speed(timeline: &kawari::common::Timeline) -> f32 {
    timeline.run_speed.unwrap_or(NPC_RUN_SPEED)
}

/// How much of a tick's `step` towards someone `away` yalms off an NPC takes: no further than just inside its `reach`.
fn step_to_reach(step: f32, away: f32, reach: f32) -> f32 {
    step.min((away - reach + REACH_INSIDE).max(REACH_INSIDE))
}

/// How far inside its reach `step_to_reach` stops.
const REACH_INSIDE: f32 = 0.1;

/// Whether an NPC stands where it is while nobody's near: a guard (character data flag 0x4), whatever its drop-in says, and
/// the spots of retail's that were never seen to move (`stationary`.) Of 871 sightings of guards in Bob's and Connor's
/// Chronofoil captures (all of them, 2026-12-29), with one of the Central Shroud's for 942 s, none set off from its post but
/// to fight: the two that were ever walking were on their way back to it as they came into view.
pub(super) fn stands_at_post(
    zone: &crate::server::zone::Zone,
    spawn: &kawari::ipc::zone::SpawnNpc,
) -> bool {
    spawn
        .character_data_flags
        .contains(CharacterDataFlag::GUARD)
        || zone.stationary_npcs.contains(&spawn.common.layout_id)
}

/// How fast an NPC goes along its way in a FATE (`fate_cast::Walk`), while it is on it and at nobody.
fn way_speed(instance: &Instance, id: &ObjectId, state: &NpcState) -> Option<f32> {
    if *state != NpcState::Wander {
        return None;
    }
    let member = instance.fate_cast.get(id)?;
    member.walk.as_ref().map(|walk| walk.speed)
}

/// Where an NPC on a patrol (`Zone::patrols`) goes next: the next point of its path, and from the last to the first
/// again. None for one that isn't on one.
pub fn next_on_patrol(
    zone: &crate::server::zone::Zone,
    patrol_points: &mut HashMap<ObjectId, usize>,
    id: ObjectId,
    layout_id: u32,
) -> Option<Vec3A> {
    let path = zone.cached_paths.get(zone.patrols.get(&layout_id)?)?;
    let points = &path.parent_data.control_points;
    let next = patrol_points.entry(id).or_insert(0);
    let point = points.get(*next)?;
    *next = (*next + 1) % points.len();
    Some(Vec3A::from_array(point.position))
}

/// Whether an NPC is walking rather than running: idle enemies wandering to a spot near home, and patrols.
fn is_walking(state: &NpcState, returning_home: bool, target: &NpcTarget) -> bool {
    match state {
        // Patrols walk their route.
        NpcState::OnPath { .. } => true,
        NpcState::Wander => !returning_home && matches!(target, NpcTarget::Position(_)),
        _ => false,
    }
}

/// Whether an aggressive enemy at `from`, facing `rotation`, notices someone at `to`: within `AGGRO_PROXIMITY` all
/// round, or within `AGGRO_RANGE` in its sight cone.
fn can_notice(from: Vec3A, rotation: f32, to: Vec3A) -> bool {
    let distance = Vec3A::distance(from, to);
    if distance < AGGRO_PROXIMITY {
        return true;
    }
    if distance >= AGGRO_RANGE {
        return false;
    }
    let towards = f32::atan2(to.x - from.x, to.z - from.z);
    let mut difference = (towards - rotation).abs() % (2.0 * PI);
    if difference > PI {
        difference = 2.0 * PI - difference;
    }
    difference <= AGGRO_SIGHT_HALF_ANGLE
}

#[cfg(test)]
mod notice_tests {
    use super::*;

    /// Master Musosai's Beroald (quest battle 157, BNpcBase 7852) as four pulls of retail's had him (Bob's Chronofoil
    /// captures 5f05f877, df31880a and 60bb0f75 of 2026-12-27): 9502 9.3 or 11.3 s after his 9501, the next 9501 10.0 or
    /// 12.05 s after that, and all of it 4.6 s later when his director puts a 9507 in (`director:delay_timeline`.)
    #[test]
    fn a_timelines_clock_stands_still() {
        let path = format!(
            "{}/../../resources/timelines/QB157Beroald_7852.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let timeline: kawari::common::Timeline =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let fight = |rolls: &[f32], delays: &[(i64, f32)]| -> Vec<(f32, u32)> {
            let mut used = Vec::new();
            let (mut position, mut checked, mut stopped) = (0i64, 0i64, 0i64);
            for tick in 1..=in_ticks(75.0) {
                for (_, seconds) in delays.iter().filter(|(at, _)| *at == tick) {
                    stopped += in_ticks(*seconds);
                }
                advance_clock(&mut position, Some(&mut stopped));
                let seconds = |ticks: i64| ticks as f32 * BEHAVIOR_TICK_SECONDS;
                let due = timeline.points_between(seconds(checked), seconds(position));
                checked = position;
                for point in due {
                    if let TimepointData::Action { action_id, .. } = &point.data {
                        used.push((seconds(tick), *action_id));
                        stopped += in_ticks(timeline.linger(rolls[used.len() % rolls.len()]));
                    }
                }
            }
            used
        };
        let waits = |used: &[(f32, u32)]| -> Vec<f32> {
            used.windows(2).map(|pair| pair[1].0 - pair[0].0).collect()
        };
        // Never standing still, always, and the 9507 at 20 s.
        let short = fight(&[0.0], &[]);
        assert_eq!(short[0], (6.5, 9501));
        assert!(short.iter().step_by(2).all(|(_, action)| *action == 9501));
        for (wait, retail) in waits(&short).iter().zip([9.3, 10.0].iter().cycle()) {
            assert!((wait - retail).abs() <= 0.5, "{wait} for {retail}");
        }
        let long = fight(&[0.9], &[]);
        for (wait, retail) in waits(&long).iter().zip([11.3, 12.05].iter().cycle()) {
            assert!((wait - retail).abs() <= 0.5, "{wait} for {retail}");
        }
        let delayed = fight(&[0.0], &[(in_ticks(20.0), 4.6)]);
        assert_eq!(delayed[..2], short[..2]);
        for (late, usual) in delayed[2..].iter().zip(&short[2..]) {
            assert_eq!((late.0 - usual.0, late.1), (4.5, usual.1));
        }
        // Both lengths come, two of three the longer.
        let longer = (0..300)
            .filter(|roll| timeline.linger(*roll as f32 / 300.0) == 2.0)
            .count();
        assert_eq!(longer, 200);
    }

    /// Bob's marks of 2026-12-25 (The Akh Afah Amphitheatre (Hard): "strange behaviors relating to the position, and
    /// timings of shiva"): she ran at 6 yalms a second; retail's at 12, stopping 4.4 to 4.6 yalms from her tank. Half
    /// a second of that is 6 yalms, so a whole step would put her on top of them.
    #[test]
    fn a_fast_runner_stops_at_its_reach() {
        let read = |name: &str| -> kawari::common::Timeline {
            let path = format!(
                "{}/../../resources/timelines/{name}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
        };
        let shiva = read("AkhAfahHardShiva_3100");
        assert_eq!(run_speed(&shiva), 12.0);
        assert_eq!(run_speed(&read("AkhAfahHardSoldier_3104")), NPC_RUN_SPEED);
        for from in [4.6_f32, 7.0, 10.4, 10.6, 22.9] {
            let (mut away, mut ticks) = (from, 0);
            while away > shiva.attack_range {
                let step = run_speed(&shiva) * BEHAVIOR_TICK_SECONDS;
                away -= step_to_reach(step, away, shiva.attack_range);
                ticks += 1;
            }
            assert!(
                (4.3..=4.5).contains(&away),
                "from {from}: stopped {away} off"
            );
            assert!(ticks as f32 <= ((from - 4.5) / 6.0).ceil() + 1.0);
        }
    }

    /// Bob's mark of 2026-11-23: "the machinist doesn't seem to be using any moves". Hot Shot (a GCD weaponskill with
    /// 40 s of its own) held the bot's GCD 40 s; it starts the 2.5 s one, as Heat Blast its 1.5 s.
    #[test]
    fn a_gcd_action_with_a_cooldown_of_its_own_starts_the_gcd() {
        assert_eq!(gcd_started_by(40.0), 2.5);
        assert_eq!(gcd_started_by(2.5), 2.5);
        assert_eq!(gcd_started_by(1.5), 1.5);
        assert_eq!(gcd_started_by(0.0), 2.5);
    }

    #[test]
    fn sight_and_proximity() {
        let enemy = Vec3A::ZERO;
        // Facing +z (rotation 0.)
        assert!(can_notice(enemy, 0.0, Vec3A::new(0.0, 0.0, 14.0)));
        assert!(!can_notice(enemy, 0.0, Vec3A::new(0.0, 0.0, -14.0)));
        assert!(can_notice(enemy, 0.0, Vec3A::new(0.0, 0.0, -10.0)));
        assert!(!can_notice(enemy, 0.0, Vec3A::new(14.0, 0.0, 0.0)));
        assert!(can_notice(enemy, PI / 2.0, Vec3A::new(14.0, 0.0, 0.0)));
        assert!(!can_notice(enemy, 0.0, Vec3A::new(0.0, 0.0, 16.0)));
        // Across the ±π seam.
        assert!(can_notice(enemy, PI - 0.1, Vec3A::new(-1.0, 0.0, -13.0)));
    }
}

#[cfg(test)]
mod wall_tests {
    use super::*;
    use crate::collision::Collision;

    /// Bob's marks of 2026-12-10 in Western La Noscea (1359): an open-world enemy that couldn't get to him ignored him
    /// for its minute even as he hit it. Hurt since, it fights back; left alone otherwise until its time is up.
    #[test]
    fn an_enemy_hurt_by_whom_it_left_alone_fights_back() {
        let now = Instant::now();
        let until = now + UNREACHABLE_FOR;
        // 3957875862's Aero (2180 to 1478 HP) 30 s into its minute.
        assert!(still_left_alone(now, until, 2180, Some(2180)));
        assert!(!still_left_alone(now, until, 2180, Some(1478)));
        // Its time up, or it gone.
        assert!(!still_left_alone(until, until, 2180, Some(2180)));
        assert!(!still_left_alone(now, until, 2180, None));
    }

    /// Bob's marks of 2026-11-14 (Every Little Thing She Does Is Magitek): the lancer used range-3 weaponskills on
    /// the reaper from 33 yalms, through a wall. Retail's stood 4.5 from it.
    #[test]
    fn a_timeline_action_needs_whom_it_s_for_in_its_range_and_sight() {
        let player = crate::server::action::PLAYER_HITBOX_RADIUS;
        // The lancer's weaponskills (Action.Range -1: its weapon's) at 33 yalms, and at retail's 4.5.
        assert!(out_of_action_range(-1, 33.0, player, 1.5, true));
        assert!(!out_of_action_range(-1, 4.5, player, 1.5, true));
        // In range but through a wall.
        assert!(out_of_action_range(-1, 4.5, player, 1.5, false));
        // A spell of 25 yalms on someone 20 off still comes; beyond its range it doesn't.
        assert!(!out_of_action_range(25, 20.0, player, player, true));
        assert!(out_of_action_range(25, 40.0, player, player, true));
        // One centred on its user has no range to be out of.
        assert!(!out_of_action_range(0, 33.0, player, player, false));
    }

    /// Bob's marks of 2026-11-14: the lancer stood at the foot of the bank the reaper is on, at (-80.7, 1.7, -638.1),
    /// "no floor it would step onto"; the navmesh has ground up it (its path went that way, and retail's ran up it.)
    #[test]
    fn a_walker_goes_up_a_bank_only_the_navmesh_has_ground_on() {
        let here = Vec3A::new(-80.7, 1.7, -638.1);
        let up_the_bank = Vec3A::new(-78.0, 2.9, -637.9);
        assert_eq!(
            up_the_navmesh(Some(up_the_bank), false, here, PATH_DROP_MARGIN),
            Some(up_the_bank)
        );
        // No navmesh where its path leads (the straight stretch past the mesh's end): it stays.
        assert_eq!(up_the_navmesh(None, false, here, PATH_DROP_MARGIN), None);
        // A gimmick the director put up between.
        assert_eq!(
            up_the_navmesh(Some(up_the_bank), true, here, PATH_DROP_MARGIN),
            None
        );
        // Ground a storey up or down isn't the next step.
        let above = Vec3A::new(-78.0, 8.0, -637.9);
        assert_eq!(
            up_the_navmesh(Some(above), false, here, PATH_DROP_MARGIN),
            None
        );
        let below = Vec3A::new(-78.0, -6.0, -637.9);
        assert_eq!(
            up_the_navmesh(Some(below), false, here, PATH_DROP_MARGIN),
            None
        );
    }

    #[test]
    fn going_on_past_a_wall_keeps_off_a_drop_and_a_shut_door() {
        // A floor at 0 for x < 6, the sunken one at -3.2 beyond, a wall at x = 2 (z -10..10) and a door the director
        // shows shut (gimmick 9) at x = -2.
        let mut v: Vec<[f32; 3]> = Vec::new();
        let mut t: Vec<[u32; 3]> = Vec::new();
        fn quad(v: &mut Vec<[f32; 3]>, t: &mut Vec<[u32; 3]>, corners: [[f32; 3]; 4]) {
            let i = v.len() as u32;
            v.extend(corners);
            t.extend([[i, i + 1, i + 2], [i, i + 2, i + 3]]);
        }
        quad(
            &mut v,
            &mut t,
            [
                [-10.0, 0.0, -10.0],
                [6.0, 0.0, -10.0],
                [6.0, 0.0, 10.0],
                [-10.0, 0.0, 10.0],
            ],
        );
        quad(
            &mut v,
            &mut t,
            [
                [6.0, -3.2, -10.0],
                [20.0, -3.2, -10.0],
                [20.0, -3.2, 10.0],
                [6.0, -3.2, 10.0],
            ],
        );
        quad(
            &mut v,
            &mut t,
            [
                [2.0, 0.0, -10.0],
                [2.0, 0.0, 10.0],
                [2.0, 4.0, 10.0],
                [2.0, 4.0, -10.0],
            ],
        );
        let plain = t.len();
        quad(
            &mut v,
            &mut t,
            [
                [-2.0, 0.0, -10.0],
                [-2.0, 0.0, 10.0],
                [-2.0, 4.0, 10.0],
                [-2.0, 4.0, -10.0],
            ],
        );
        let mut owners = vec![0; plain];
        owners.resize(t.len(), 9);
        let mut collision = Collision::build(v, t, owners, Vec::new(), 0.75, 0.4, 55.0);
        let here = Vec3A::new(0.0, 0.0, 0.0);
        // On past the wall to the same floor: yes.
        assert_eq!(
            past_a_wall(
                &collision,
                here,
                Vec3A::new(4.0, 0.0, 0.0),
                PATH_DROP_MARGIN
            ),
            Some(Vec3A::new(4.0, 0.0, 0.0))
        );
        // Over the sunken floor, deeper than it would step down: no.
        assert_eq!(
            past_a_wall(
                &collision,
                here,
                Vec3A::new(8.0, 0.0, 0.0),
                PATH_DROP_MARGIN
            ),
            None
        );
        // Through the door: until the director shuts it.
        let beyond = Vec3A::new(-4.0, 0.0, 0.0);
        assert!(past_a_wall(&collision, here, beyond, PATH_DROP_MARGIN).is_some());
        collision.set_gimmick_sealed(9, true);
        assert_eq!(
            past_a_wall(&collision, here, beyond, PATH_DROP_MARGIN),
            None
        );
        // And it sees no one through the wall.
        assert!(!in_sight(Some(&collision), here, Vec3A::new(4.0, 0.0, 0.0)));
        assert!(in_sight(None, here, Vec3A::new(4.0, 0.0, 0.0)));
    }

    /// Bob's mark of 2026-11-25 (Prototype Laser Beta): a circle round one of the party follows them till it goes off;
    /// placed on the ground, round the caster, or another shape, it stays where it was aimed.
    #[test]
    fn a_circle_round_someone_follows_them() {
        use crate::gamedata::AreaShape;
        let helper = ObjectId(1);
        let player = ObjectId(2);
        let cast = NpcCast {
            until: Instant::now(),
            length: Duration::from_secs_f32(4.7),
            target_position: Vec3A::new(190.0, 76.0, -3.0),
            rotation: 0.0,
            action_id: 28472,
            target: player,
        };
        let circle = AreaShape::Circle {
            radius: 5.0,
            on_target: true,
        };
        let now = Vec3A::new(198.0, 76.0, -12.0);
        let position_of = |id: ObjectId| (id == player).then_some(now);
        assert_eq!(cast_follows(&cast, helper, circle, Some(2)), Some(player));
        assert_eq!(
            area_centre(&cast, helper, circle, Some(2), position_of),
            now
        );
        // Placed on the ground (CastType 7): where it was aimed.
        assert_eq!(cast_follows(&cast, helper, circle, Some(7)), None);
        assert_eq!(
            area_centre(&cast, helper, circle, Some(7), position_of),
            cast.target_position
        );
        // Round the caster itself, or a cone: where it was aimed.
        let on_itself = NpcCast {
            target: helper,
            ..cast
        };
        assert_eq!(cast_follows(&on_itself, helper, circle, Some(2)), None);
        let cone = AreaShape::Cone {
            radius: 25.0,
            angle: 90.0,
        };
        assert_eq!(cast_follows(&cast, helper, cone, Some(2)), None);
        // Gone (no position): where it was aimed.
        assert_eq!(
            area_centre(&cast, helper, circle, Some(2), |_| None),
            cast.target_position
        );
    }

    /// Bob's mark of 2026-11-24 in the Praetorium, "Orra Fenra never cleared the exit of the walkway and is now
    /// broken": the tank bot outside the walkway and an enemy inside went at each other through the wall between
    /// them for two minutes, the navmesh having no way between and their paths going straight on from where it
    /// stopped. Nobody goes straight through a wall now, and a bot goes round the way its player walked.
    #[test]
    fn a_bot_cut_off_from_its_foe_goes_round_the_way_its_player_walked() {
        fn quad(v: &mut Vec<[f32; 3]>, t: &mut Vec<[u32; 3]>, corners: [[f32; 3]; 4]) {
            let i = v.len() as u32;
            v.extend(corners);
            t.extend([[i, i + 1, i + 2], [i, i + 2, i + 3]]);
        }
        let (mut v, mut t) = (Vec::new(), Vec::new());
        quad(
            &mut v,
            &mut t,
            [
                [-20.0, 0.0, -20.0],
                [20.0, 0.0, -20.0],
                [20.0, 0.0, 20.0],
                [-20.0, 0.0, 20.0],
            ],
        );
        // A wall along x = 0 from z -20 to 10: the way between its sides is north of it.
        quad(
            &mut v,
            &mut t,
            [
                [0.0, 0.0, -20.0],
                [0.0, 0.0, 10.0],
                [0.0, 4.0, 10.0],
                [0.0, 4.0, -20.0],
            ],
        );
        let collision = Collision::build(v, t, Vec::new(), Vec::new(), 0.75, 0.4, 55.0);
        let here = Vec3A::new(-5.0, 0.0, 0.0);
        let foe = Vec3A::new(5.0, 0.0, 0.0);
        assert!(!straight_on(Some(&collision), here, foe, PATH_DROP_MARGIN));
        assert!(straight_on(
            Some(&collision),
            here,
            Vec3A::new(-5.0, 0.0, 15.0),
            PATH_DROP_MARGIN
        ));
        assert!(straight_on(None, here, foe, PATH_DROP_MARGIN));

        // The player walked from the foe's side north round the wall's end and down to the bot's.
        let mut trail = Vec::new();
        let mut walk_to = |from: Vec3A, to: Vec3A| {
            let steps = (Vec3A::distance(from, to) / 0.7).ceil() as usize;
            for step in 0..steps {
                trail.push(from.lerp(to, step as f32 / steps as f32));
            }
        };
        walk_to(Vec3A::new(5.0, 0.0, -5.0), Vec3A::new(5.0, 0.0, 15.0));
        walk_to(Vec3A::new(5.0, 0.0, 15.0), Vec3A::new(-5.0, 0.0, 15.0));
        walk_to(Vec3A::new(-5.0, 0.0, 15.0), Vec3A::new(-5.0, 0.0, 2.0));
        let way = |a: Vec3A, b: Vec3A| {
            straight_on(Some(&collision), a, b, PATH_DROP_MARGIN).then(|| vec![b])
        };
        let path = by_the_footsteps(&trail, here, foe, way).expect("a way round");
        // Walked as a walker walks, over the collision: it gets to the foe, round the wall's end.
        let mut at = here;
        for point in &path {
            let walk = collision.walk(at, *point, PATH_DROP_MARGIN);
            assert!(
                !walk.blocked,
                "held up at {:?} on the way to {point}",
                walk.at
            );
            at = walk.at;
        }
        assert!(flat_distance(at, foe) < 0.1, "{at}");
        assert!(path.iter().any(|point| point.z > 10.0));

        // A wall with no way round, and footsteps only on the bot's side: no way.
        let only_here: Vec<Vec3A> = (0..10).map(|z| Vec3A::new(-5.0, 0.0, z as f32)).collect();
        let none = |_: Vec3A, b: Vec3A| (b.x < 0.0).then(|| vec![b]);
        assert!(by_the_footsteps(&only_here, here, foe, none).is_none());
        assert!(by_the_footsteps(&[], here, foe, none).is_none());
    }
}

/// What the NPC uses right before `action_id` (`RotationAction::lead_in`), nothing for most.
pub(crate) fn lead_in_of(instance: &Instance, actor_id: ObjectId, action_id: u32) -> Vec<u32> {
    let Some(NetworkedActor::Npc { timeline, .. }) = instance.find_actor(actor_id) else {
        return Vec::new();
    };
    timeline
        .rotation
        .iter()
        .flat_map(|rotation| &rotation.actions)
        .find(|entry| entry.action == action_id)
        .map(|entry| entry.lead_in.clone())
        .unwrap_or_default()
}

/// If `action_id` is a leap (`NPC_LEAPS`), lands `actor_id` beside `target_id` when retail's would.
pub fn queue_leap(
    instance: &mut Instance,
    actor_id: ObjectId,
    action_id: u32,
    target_id: ObjectId,
    cast_time: f32,
) {
    if let Some((_, after, short_of)) = NPC_LEAPS.iter().find(|(leap, ..)| *leap == action_id)
        && target_id != actor_id
        && target_id.is_valid()
    {
        instance.insert_task(
            ClientId::default(),
            actor_id,
            Duration::from_secs_f32(cast_time + after),
            QueuedTaskData::LeapTo {
                target: target_id,
                short_of: *short_of,
            },
        );
    }
}

/// An NPC's leap lands: `SnapNextMove`, then an ActorMove to `short_of` yalms short of `target_id` (on the floor
/// there), facing it, as retail's Duty Support Marauder's 29291 (see `NPC_LEAPS`.) Its path starts again from there.
pub fn leap_to(
    network: &mut NetworkState,
    instance: &mut Instance,
    actor_id: ObjectId,
    target_id: ObjectId,
    short_of: f32,
) {
    let Some(target) = instance
        .find_actor(target_id)
        .map(|actor| actor.position().0)
    else {
        return;
    };
    let collision = instance.collision.clone();
    let landing;
    let rotation;
    {
        let Some(NetworkedActor::Npc {
            spawn,
            navmesh_path,
            navmesh_path_lerp,
            last_position,
            ..
        }) = instance.find_actor_mut(actor_id)
        else {
            return;
        };
        if spawn.common.health_points == 0 {
            return;
        }
        let here = spawn.common.position.0;
        let way = Vec3A::new(target.x - here.x, 0.0, target.z - here.z);
        let distance = way.length();
        if distance <= short_of {
            return;
        }
        rotation = f32::atan2(way.x, way.z);
        let mut spot = here + way * ((distance - short_of) / distance);
        spot.y = target.y;
        landing = match &collision {
            Some(collision) => collision.settle(spot),
            None => spot,
        };
        spawn.common.position = Position(landing);
        spawn.common.rotation = rotation;
        navmesh_path.clear();
        *navmesh_path_lerp = 0.0;
        *last_position = Some(landing);
    }
    if let Some(bot) = instance.party_bots.get_mut(&actor_id) {
        bot.path.clear();
    }
    network.send_ac_in_range_instance(instance, actor_id, ActorControlCategory::SnapNextMove);
    network.send_in_range_instance(
        actor_id,
        instance,
        FromServer::ActorMove(
            actor_id,
            Position(landing),
            rotation,
            MoveAnimationType::empty(),
            MoveAnimationState::None,
            JumpState::NoneOrFalling,
            Some(LEAP_MOVE_SPEED),
        ),
        DestinationNetwork::ZoneClients,
    );
}

/// Has the NPC `actor_id` use `action_id` on `target_id` now, as a director's `use_action` does (and party bots'
/// heals): it stands still while it casts (its area lands where it was aimed now), shows its cast bar, and the action
/// lands when the cast ends.
/// The Action sheet's CastType of an area placed on the ground where it was aimed (`ActionInfo::area_shape`.)
const CAST_TYPE_PLACED: u8 = 7;

/// What an NPC's ActorCast says of its aim, as retail's did (1,362 casts in Bob's two Stone Vigil captures, 1cefedf4
/// and 341808b0): its position is where the cast is aimed, never the caster's own unless it's cast on itself (the
/// target's spot in 1,164 of 1,169 casts on someone, the caster's in all 127 on itself), and an area placed on the
/// ground names no target (0xE0000000, all 66: Isgebind's Sheet of Ice 1023 and its helpers' 1024, 738, 29053) with
/// the spot as its position, which is where the client draws its marker. Kawari sent the caster's position and the
/// target's ID, so the Stone Vigil's helpers' markers were all drawn where the helpers stood, in the middle of the
/// room, while they hit where the party had stood (Bob's bundle 20261110-182408.)
pub fn cast_aim(aim: CastAim, target: ObjectId, aimed_at: Vec3A) -> (ObjectId, Position) {
    (
        if aim == CastAim::Ground {
            ObjectId::default()
        } else {
            target
        },
        Position(aimed_at),
    )
}

/// Where an NPC's area attack is centred: a circle (or ring) round whom its cast names follows them, wherever they go
/// until it goes off, as the client draws it (its ActorCast names them); anything else is where it was aimed as the
/// cast began (`NpcCast::target_position`). Retail's Praetorium first boss's helpers' 28472 (Prototype Laser Beta,
/// "Circle AoEs will be placed on every player, requiring them to spread out") named each of the party (captures
/// 9ba7d981, 50e72631, 6320ae56), and Bob saw retail's follow the players (his mark of 2026-11-25: "aoe markers on
/// every player that follows the players making it unavoidable ... players who intersect with another players position
/// with the marker both get stacked damage"). Kawari's stayed where each player stood as it began.
pub fn area_centre(
    cast: &NpcCast,
    caster: ObjectId,
    shape: crate::gamedata::AreaShape,
    cast_type: Option<u8>,
    position_of: impl Fn(ObjectId) -> Option<Vec3A>,
) -> Vec3A {
    cast_follows(cast, caster, shape, cast_type)
        .and_then(position_of)
        .unwrap_or(cast.target_position)
}

/// Whom `cast`'s area follows (`area_centre`): the one it names, for a circle or ring round them that isn't placed on
/// the ground or round the caster.
pub fn cast_follows(
    cast: &NpcCast,
    caster: ObjectId,
    shape: crate::gamedata::AreaShape,
    cast_type: Option<u8>,
) -> Option<ObjectId> {
    use crate::gamedata::AreaShape;
    let round_someone = matches!(
        shape,
        AreaShape::Circle {
            on_target: true,
            ..
        } | AreaShape::Donut {
            on_target: true,
            ..
        }
    );
    (round_someone
        && cast.target != caster
        && cast.target != ObjectId::default()
        && cast.target.is_valid()
        && retail_cast_aim(cast.action_id, cast_type) == CastAim::Target
        && !retail_ground_at_caster(cast.action_id))
    .then_some(cast.target)
}

/// What an NPC's cast names (`cast_aim`): its target, itself, or no one (an area placed on the ground.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastAim {
    Target,
    Caster,
    Ground,
}

/// How retail's NPCs aimed `action`'s cast (`resources/data/cast_aims.json`: every NPC cast in Bob's 124 Chronofoil
/// captures, 805 actions, all but three always the same way: 609 on the caster itself, 97 on no one, 99 at someone),
/// or else by its CastType: placed on the ground (7) names no one, anything else its target. Before 2026-11-11 only the
/// CastType decided, so an area round the caster named its target and the client drew its marker there: History
/// Repeating's lancers' 866, retail's on themselves 437 times of 437 (Bob's bundle 20261111-072219: "some of the enemies
/// didn't have their AOEs correctly set".)
pub fn retail_cast_aim(action: u32, cast_type: Option<u8>) -> CastAim {
    static AIMS: std::sync::OnceLock<HashMap<u32, CastAim>> = std::sync::OnceLock::new();
    let aims = AIMS.get_or_init(|| {
        let value: serde_json::Value =
            serde_json::from_str(include_str!("../../../../resources/data/cast_aims.json"))
                .unwrap_or_default();
        let mut aims = HashMap::new();
        for (key, aim) in [("self", CastAim::Caster), ("none", CastAim::Ground)] {
            for id in value
                .get(key)
                .and_then(|ids| ids.as_array())
                .into_iter()
                .flatten()
                .filter_map(|id| id.as_u64())
            {
                aims.insert(id as u32, aim);
            }
        }
        aims
    });
    aims.get(&action).copied().unwrap_or(match cast_type {
        Some(CAST_TYPE_PLACED) => CastAim::Ground,
        _ => CastAim::Target,
    })
}

/// Whether retail placed `action`, an area on the ground (`CastAim::Ground`), on its caster's own spot every time
/// rather than where its target stood (`resources/data/cast_aims.json`, `ground_at_caster`: 35 actions, every cast of
/// them in Bob's 71 Chronofoil captures within 0.5 yalms of the caster). Castrum Meridianum's 29174 (BNpcBase 14573, a
/// 2.7 s cast) was aimed at the caster's target, its circle drawn 3 to 4 yalms off the caster (Bob's run of
/// 2026-11-21: "not even attached to the enemy").
pub fn retail_ground_at_caster(action: u32) -> bool {
    static AT_CASTER: std::sync::OnceLock<std::collections::HashSet<u32>> =
        std::sync::OnceLock::new();
    AT_CASTER
        .get_or_init(|| {
            let value: serde_json::Value =
                serde_json::from_str(include_str!("../../../../resources/data/cast_aims.json"))
                    .unwrap_or_default();
            value
                .get("ground_at_caster")
                .and_then(|ids| ids.as_array())
                .into_iter()
                .flatten()
                .filter_map(|id| Some(id.as_u64()? as u32))
                .collect()
        })
        .contains(&action)
}

/// Where an NPC's cast of `action` is aimed as it begins: its target's spot, or, for an area retail placed on the
/// caster's own spot (`retail_ground_at_caster`), where the caster stands.
pub fn cast_spot(action: u32, caster: Vec3A, target: Vec3A) -> Vec3A {
    if retail_ground_at_caster(action) {
        caster
    } else {
        target
    }
}

/// ActorCast's omen delay for `action` (`resources/data/cast_aims.json`, `omen_delay`): how many tenths of a second
/// into the cast the client draws its marker. Retail's was the same every time for an action and 0 for nearly all;
/// Cape Westwind's helpers' 28869 has 55 with its 7.7 s cast, so its circles show for the last 2.2 s only, where
/// Kawari's (always 0) showed them all 7.7 (Bob's mark of 2026-11-18: "the timing of the AOE damage isn't exactly
/// right".)
pub fn retail_omen_delay(action: u32) -> u8 {
    static DELAYS: std::sync::OnceLock<HashMap<u32, u8>> = std::sync::OnceLock::new();
    let delays = DELAYS.get_or_init(|| {
        let value: serde_json::Value =
            serde_json::from_str(include_str!("../../../../resources/data/cast_aims.json"))
                .unwrap_or_default();
        value
            .get("omen_delay")
            .and_then(|delays| delays.as_object())
            .into_iter()
            .flatten()
            .filter_map(|(id, delay)| Some((id.parse().ok()?, delay.as_u64()? as u8)))
            .collect()
    });
    delays.get(&action).copied().unwrap_or(0)
}

/// An NPC's action begins: its cast bar and area to those around, or, an instant one, its effect on its way
/// (`swing_delay` seconds from now.)
pub fn begin_action(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    id: ObjectId,
    request: ActionRequest,
    cast_time: f32,
    swing_delay: f32,
) {
    // An area retail placed on the caster's own spot is aimed there, wherever its target stands (`cast_spot`.)
    if let Some(NetworkedActor::Npc {
        cast: Some(cast),
        spawn,
        ..
    }) = instance.find_actor_mut(id)
    {
        cast.target_position = cast_spot(
            request.action_id,
            spawn.common.position.0,
            cast.target_position,
        );
    }
    queue_leap(
        instance,
        id,
        request.action_id,
        request.target.object_id,
        cast_time,
    );
    // No ToggleWeapon after each action: retail draws an NPC's weapon once as it takes someone on (94 ToggleWeapon
    // in the Copperbell Mines' first stretch against Kawari's 523, Bob's captures of 2026-10-25). Kawari drew it
    // again 0.5 s after every action, as NPCs had dropped out of their stance after acting (2026-10-13), probably from
    // the lock (0.6) and swing (0) its NPC ActionEffects carried then, now retail's (`action.rs`.)
    if cast_time == 0.0 {
        // (An auto-attack on retail's clock swings when it's due: `swing_in`.)
        // Nor before the step it took is over: with the step's ActorMove and the swing in one instant, as every one
        // that came into reach had them, the client had it swinging a step away from where it stood.
        let mut delay = swing_delay.max(instance.npc_arrivals.get(&id).map_or(0.0, |until| {
            until
                .saturating_duration_since(Instant::now())
                .as_secs_f32()
        }));
        // What it does right before it (`RotationAction::lead_in`: a ninja's mudras.)
        for lead in lead_in_of(instance, id, request.action_id) {
            let on_itself = ObjectTypeId {
                object_id: id,
                object_type: ObjectTypeKind::None,
            };
            instance.insert_task(
                ClientId::default(),
                id,
                Duration::from_secs_f32(delay),
                QueuedTaskData::CastAction {
                    request: ActionRequest {
                        action_id: lead,
                        target: on_itself,
                        ..request.clone()
                    },
                    interruptible: false,
                },
            );
            delay += kawari::common::LEAD_IN_EVERY;
        }
        instance.insert_task(
            ClientId::default(),
            id,
            Duration::from_secs_f32(delay),
            QueuedTaskData::CastAction {
                request: request.clone(),
                interruptible: false,
            },
        );
    } else {
        // The cast's position is where it's aimed, and one placed on the ground names no target (`cast_aim`.)
        let aim = retail_cast_aim(
            request.action_id,
            game_data
                .lock()
                .get_action_info(request.action_id)
                .map(|info| info.cast_type),
        );
        let (cast_target, position) = {
            let actor = instance.find_actor(id).unwrap();
            let aimed_at = match actor {
                NetworkedActor::Npc {
                    cast: Some(cast), ..
                } => cast.target_position,
                _ => actor.position().0,
            };
            if aim == CastAim::Caster {
                (id, actor.position())
            } else {
                cast_aim(aim, request.target.object_id, aimed_at)
            }
        };

        // inform players that this enemy is casting
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorCast {
            spell_id: request.action_id as u16,
            action_type: request.action_type,
            omen_delay: retail_omen_delay(request.action_id),
            action_id: request.action_id,
            cast_time: npc_cast_bar_time(cast_time),
            target: cast_target,
            rotation: request.rotation1,
            interruptible: false,
            ballista_entity_id: ObjectId::default(),
            position,
        });

        let mut network = network.lock();
        network.send_in_range_instance(
            id,
            instance,
            FromServer::PacketSegment(ipc, id),
            DestinationNetwork::ZoneClients,
        );
        face_for_cast(&mut network, instance, id, request.rotation1);

        instance.insert_task(
            ClientId::default(),
            id,
            Duration::from_secs_f32(cast_time),
            QueuedTaskData::CastAction {
                request: request.clone(),
                interruptible: false, // TODO
            },
        );
    }
}

/// How long the clients walk an NPC's step (`speed` its ActorMove's, tenths of a yalm a second): no longer than till its
/// next one could come.
fn step_takes(step: f32, speed: Option<u8>) -> Duration {
    let speed = speed.map_or(NPC_RUN_SPEED, |speed| speed as f32 / 10.0);
    Duration::from_secs_f32((step / speed.max(1.0)).min(LONGEST_STEP))
}

/// (A tick's.)
const LONGEST_STEP: f32 = 0.5;

/// How long until an NPC's last action is over: its effect out, where that's still to come, and the action's animation
/// lock after it. Retail's NPCs begin no cast before: none of some 53,000 in Bob's and Connor's Chronofoil captures
/// that came within 6 s of the caster's action before it (locks of 0.1 to 5.6 s), nor does another action of the caster's go off in a cast.
///
/// Nor before the step it has just taken is over: of 2,612 casts of theirs within 3 s of a step, 3 came in the same
/// instant (all of one action's, 34717.) The step's ActorMove and the cast together had the client draw the area where the
/// NPC was going and the NPC walking there. (Until 2026-12-29 only a rotation's casts waited: `begins_now`.)
///
/// To the client an action's effect ends whatever its user is casting, the cast bar and the area on the ground with it.
/// Master Musosai's Beroald began his 9503 and 9507 in the half second his 9502 was on its way, and Bob saw neither
/// (2026-12-29: "I got KO'd by the main man without any visual reason instantly".)
pub(crate) fn own_action_over(instance: &Instance, id: ObjectId, now: Instant) -> Duration {
    let lock_of = |action: u32| match instance.find_actor(id) {
        Some(NetworkedActor::Npc { timeline, .. }) => {
            timeline.animation_locks.get(&action).copied()
        }
        _ => None,
    };
    let on_its_way = instance
        .queued_tasks
        .iter()
        .filter(|task| task.from_actor_id == id)
        .filter_map(|task| match &task.data {
            QueuedTaskData::CastAction {
                request,
                interruptible: false,
            } => Some(
                task.point.max(now)
                    + Duration::from_secs_f32(
                        lock_of(request.action_id)
                            .unwrap_or(LEAST_LOCK)
                            .max(LEAST_LOCK),
                    ),
            ),
            _ => None,
        })
        .max();
    let locked = instance.npc_locks.get(&id).copied();
    let arrives = instance.npc_arrivals.get(&id).copied();
    on_its_way
        .max(locked)
        .max(arrives)
        .map_or(Duration::ZERO, |until| until.saturating_duration_since(now))
}

/// An auto-attack's animation lock, the least there is: that of an NPC's action whose own isn't known.
pub(crate) const LEAST_LOCK: f32 = 0.1;

/// How long a battle NPC its director turned keeps to that way (`faces_whom_it_fights`.)
const TURNED_FOR: Duration = Duration::from_millis(1500);

/// The way an enemy's instant cone or line, used on itself, goes: to whom it fights where they stand as it's used, as all
/// but the three of retail's fifteen Rock and Mountain Busters whose tank was on the move (Titan, Bob's captures 4e6e5a6c and
/// c7913fc7: to within a hundredth of a radian.) Turned only with its own steps, twice a second, Titan's went 205 degrees
/// wide of a tank that ran through him and took four of the rest (Bob's run of 2027-01-01.) None where its director turned it
/// just now, or holds it.
fn faces_whom_it_fights(
    instance: &Instance,
    game_data: &Arc<Mutex<GameData>>,
    actor_id: ObjectId,
    action_id: u32,
) -> Option<f32> {
    if instance.party_bots.contains_key(&actor_id)
        || instance.held_npcs.contains(&actor_id)
        || instance
            .turned_by_director
            .get(&actor_id)
            .is_some_and(|at| at.elapsed() < TURNED_FOR)
    {
        return None;
    }
    let NetworkedActor::Npc {
        navmesh_target: Some(NpcTarget::Actor(fought)),
        state: NpcState::Hate,
        spawn,
        ..
    } = instance.find_actor(actor_id)?
    else {
        return None;
    };
    let shape = game_data
        .lock()
        .get_action_info(action_id)
        .and_then(|info| info.area_shape())?;
    if !matches!(
        shape,
        crate::gamedata::AreaShape::Cone { .. } | crate::gamedata::AreaShape::Line { .. }
    ) {
        return None;
    }
    way_to(
        spawn.common.position.0,
        instance.find_actor(*fought)?.position().0,
    )
}

/// The rotation from `from` to `to`; none for someone on the same spot.
fn way_to(from: Vec3A, to: Vec3A) -> Option<f32> {
    (flat_distance(from, to) >= MIN_STEP).then(|| f32::atan2(to.x - from.x, to.z - from.z))
}

pub fn npc_use_action(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    action_id: u32,
    target_id: ObjectId,
) {
    let Some(actor) = instance.find_actor(actor_id) else {
        return;
    };
    // Just raised: no action until its protection ends (`modifiers::holds_actions`: a party bot's heals, raises and
    // rotation all come here.)
    if actor.status_effects().is_some_and(modifiers::holds_actions) {
        return;
    }
    let position = actor.position();
    let mut rotation = actor.rotation();
    let cast_time = {
        let mut game_data = game_data.lock();
        game_data
            .get_casttime(action_id)
            .map(|(_, cast_time)| cast_time)
            .unwrap_or(0) as f32
            / 1000.0
    };
    {
        // Nothing of its own goes off in the middle of its cast either: 16 of 9,888 casts on retail had anything else of the
        // caster's in them. (Beroald swung at Musosai under his own 9507: Bob's run of 2026-12-29.)
        let now = Instant::now();
        let casting = match instance.find_actor(actor_id) {
            Some(NetworkedActor::Npc {
                cast: Some(cast), ..
            }) => cast.bar_left(now),
            _ => Duration::ZERO,
        };
        let wait = if cast_time > 0.0 {
            own_action_over(instance, actor_id, now).max(casting)
        } else {
            casting
        };
        if !wait.is_zero() {
            instance.insert_task(
                ClientId::default(),
                actor_id,
                wait,
                QueuedTaskData::NpcActs {
                    action: action_id,
                    target: target_id,
                },
            );
            return;
        }
    }
    if cast_time == 0.0
        && target_id == actor_id
        && let Some(towards) = faces_whom_it_fights(instance, game_data, actor_id, action_id)
    {
        rotation = towards;
        if let Some(actor) = instance.find_actor_mut(actor_id) {
            actor.get_common_spawn_mut().rotation = towards;
        }
    }
    let request = ActionRequest {
        action_id,
        action_type: ActionType::Action,
        rotation1: rotation,
        target: ObjectTypeId {
            object_id: target_id,
            object_type: ObjectTypeKind::None,
        },
        ..Default::default()
    };

    let target_position = cast_spot(
        action_id,
        position.0,
        instance
            .find_actor(target_id)
            .map(|actor| actor.position().0)
            .unwrap_or(position.0),
    );
    // Where its director aimed it (`director:aim_action`), if it did: a charge's far end, a leap's landing (the Path
    // Infernal's duty's 35037 and 35053 and their helpers', whose ActorCasts retail placed there.)
    let target_position = instance
        .action_aims
        .get(&(actor_id, action_id))
        .copied()
        .unwrap_or(target_position);
    if let Some(NetworkedActor::Npc { cast, .. }) = instance.find_actor_mut(actor_id) {
        *cast = Some(NpcCast {
            until: Instant::now() + Duration::from_secs_f32(cast_time),
            length: Duration::from_secs_f32(cast_time),
            target_position,
            rotation,
            action_id,
            target: target_id,
        });
    }

    // Show the cast bar, the same way NPCs cast their own actions: aimed where its target stands (`cast_aim`.)
    if cast_time > 0.0 {
        let aim = retail_cast_aim(
            action_id,
            game_data
                .lock()
                .get_action_info(action_id)
                .map(|info| info.cast_type),
        );
        let (cast_target, position) = if aim == CastAim::Caster {
            (actor_id, Position(position.0))
        } else {
            cast_aim(aim, target_id, target_position)
        };
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorCast {
            spell_id: request.action_id as u16,
            action_type: request.action_type,
            omen_delay: retail_omen_delay(request.action_id),
            action_id: request.action_id,
            cast_time: npc_cast_bar_time(cast_time),
            target: cast_target,
            rotation,
            interruptible: false,
            ballista_entity_id: ObjectId::default(),
            position,
        });
        let mut network = network.lock();
        network.send_in_range_instance(
            actor_id,
            instance,
            FromServer::PacketSegment(ipc, actor_id),
            DestinationNetwork::ZoneClients,
        );
    }

    queue_leap(instance, actor_id, action_id, target_id, cast_time);
    instance.insert_task(
        ClientId::default(),
        actor_id,
        Duration::from_secs_f32(cast_time),
        QueuedTaskData::CastAction {
            request,
            interruptible: cast_time > 0.0,
        },
    );
}

//! A FATE's NPCs that do more than stand and fight: enemies who come from afar, the FATE's own side that fights them,
//! what it is to keep whole, and those who only have their part to play (`fate:own_side`, `fate:defeat_enemies`' options.)
//!
//! Retail's, from FATEs 227, 466 and 487 in Bob's Chronofoil captures (e0ec7ded of 2026-12-27 and d38c4cc8 of
//! 2026-12-30, with what eleven others show of the same three):
//!
//! * **They come and stand** 5.0 to 5.6 s, every one of them on either side, before they set off (88 of 91; the others
//!   were already at someone), then run (6 yalms a second; 227's enemies walk at 3) along a way of their own.
//! * **Enemies on their way** may be out of everyone's reach (DisplayFlag 0x8): at its end they can be targeted
//!   (`SetTargetable`) and take on one of the FATE's own side the same moment, 12 to 48 yalms off, whoever that is.
//!   466's take on one of what they are to destroy 4.6 to 5.0 s after they came, from 42 to 69 yalms.
//! * **The own side** (battalion 0) goes to its posts, takes on what comes within its range (`Timeline::notices_at`) and
//!   runs back when nothing is left. 487's four turn on whoever one of them is at, all in the same instant.
//! * **It ends**: those with somewhere to go say their line and run there, and are gone as they get there; the rest are
//!   gone 1.1 to 1.2 s after the FATE's state 10. The FATE's state 0 comes with the last of its NPCs gone, the fallen
//!   ones' bodies too: 8.7 s after 466's 10, 19.1 after 487's, and the 6.5 of a FATE with none but its last enemy's body.
//! * **What is to be kept whole** is counted in FateStatus (byte 4). 466 failed 284, 299 and 305 s into it the three
//!   times it was seen to with nobody defeated: taken for the last of the four destroyed.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use glam::Vec3A;
use kawari::{
    common::{FateState, ObjectId, ObjectTypeId, ObjectTypeKind},
    config::get_config,
    ipc::zone::{
        ActorControlCategory, DisplayFlag, ServerZoneIpcData, ServerZoneIpcSegment, SpawnNpc,
    },
};
use parking_lot::Mutex;
use serde::Deserialize;

use crate::{
    ClientId, FromServer, GameData,
    server::{
        actor::{NetworkedActor, NpcState, NpcTarget},
        fate,
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
        task::QueuedTaskData,
    },
};

/// One that came stands this long before it sets off, and before it takes on what it came for.
pub const SETS_OFF_AFTER: f32 = 5.2;
const TAKES_ON_AFTER: f32 = 4.8;
/// How near the end of its way it is there.
const THERE_WITHIN: f32 = 1.5;
/// Further than this from its post with nothing to fight, one of the own side goes back.
const POST_WITHIN: f32 = 6.0;

/// When a step of a part is counted from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Since {
    /// The NPC coming.
    #[default]
    Comes,
    /// The FATE running (its state 4.)
    Begins,
    /// The FATE's end, completed or not.
    Ends,
}

/// One thing an NPC of the FATE does.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Step {
    pub since: Since,
    /// Seconds after that.
    pub at: f32,
    /// Go along these.
    pub walk: Vec<[f32; 3]>,
    /// Yalms a second (6 when not given.)
    pub speed: Option<f32>,
    /// It is gone at the end of that walk (or at once without one.)
    pub leaves: bool,
    /// A line (NpcYell row.)
    pub say: Option<u32>,
    /// An action timeline.
    pub pose: Option<u32>,
}

/// NPCs of a FATE's own side (`fate:own_side`.)
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OwnSide {
    /// Their layout IDs, one for each.
    #[serde(skip)]
    pub layouts: Vec<u32>,
    /// When they come: seconds after the FATE appears, or with `since = "begins"` after it runs.
    pub comes: f32,
    pub since: Since,
    pub steps: Vec<Step>,
    /// Each one's post, in the order of `layouts`: it runs there after its walks, and back there after a fight.
    pub posts: Vec<[f32; 3]>,
    /// Each comes somewhere within this many yalms of its layout's spot.
    pub scatter: f32,
    /// It takes no part in the fight, and nobody goes for it.
    pub stands_by: bool,
    /// What the FATE is to keep whole: the enemies' aim, and the FATE fails with the last of them.
    pub kept_whole: bool,
    /// One of them in a fight brings the others into it.
    pub together: bool,
    /// What they shout in a fight (NpcYell rows), one of these at random as it takes someone on and every 12 to 15 s while
    /// it fights: retail's guards had 26 to 33, 48 of 50 shouts 12.0, 13.0, 14.0 or 15.0 s after the one before.
    pub cries: Vec<u32>,
    /// One that falls is followed by another so many seconds after its Defeated.
    pub replaced: Option<f32>,
}

/// Whom a FATE's enemies go for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoesFor {
    /// Whoever they notice, as any enemy.
    #[default]
    Anyone,
    /// One of the own side who fights, once they are at the end of their way.
    OwnSide,
    /// One of what is to be kept whole, from where they come.
    KeptWhole,
}

/// How a FATE's enemies come (`fate:defeat_enemies`' fourth argument.)
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Comes {
    /// The first ones, seconds after the FATE runs.
    pub first: f32,
    /// The next ones after the Defeated that brings them: anywhere between these.
    pub after: [f32; 2],
    /// How many come with each one defeated, over and over: `{1}` one for each; `{0, 0, 3, 1}` none with the first and
    /// second, three with the third, one with the fourth, and so again. (More than one: of any layout of the FATE's.)
    pub with_each: Vec<u32>,
    /// Where they come, each at one of these at random that nobody stands on (instead of about their layout's spot):
    /// FATE 227's came at twelve spots again and again, to a tenth of a yalm, in five captures.
    pub spots: Vec<[f32; 3]>,
    pub way: Vec<[f32; 3]>,
    pub speed: Option<f32>,
    /// Nobody can reach them on their way.
    pub out_of_reach: bool,
    pub goes_for: GoesFor,
}

impl Default for Comes {
    fn default() -> Self {
        Self {
            first: fate::HORDE_COMES_AFTER.as_secs_f32(),
            after: [fate::HORDE_REPLACED_AFTER.as_secs_f32(); 2],
            with_each: vec![1],
            spots: Vec::new(),
            way: Vec::new(),
            speed: None,
            out_of_reach: false,
            goes_for: GoesFor::Anyone,
        }
    }
}

impl Comes {
    /// How many come with the `nth` defeated (1 for the first), whatever is left to come.
    pub fn with(&self, nth: u32) -> u32 {
        match (nth.checked_sub(1), self.with_each.len()) {
            (Some(index), length) if length > 0 => self.with_each[index as usize % length],
            _ => 0,
        }
    }

    /// One of `spots` that nobody of those at `taken` stands on (any of them if all are), if they come at spots.
    pub fn spot(&self, taken: &[Vec3A], roll: impl Fn(usize) -> usize) -> Option<Vec3A> {
        let spots: Vec<Vec3A> = self.spots.iter().copied().map(Vec3A::from_array).collect();
        let free: Vec<Vec3A> = spots
            .iter()
            .copied()
            .filter(|spot| !taken.iter().any(|at| flat(*spot, *at) < 1.0))
            .collect();
        let from = if free.is_empty() { spots } else { free };
        (!from.is_empty()).then(|| from[roll(from.len()).min(from.len() - 1)])
    }

    /// How long after that Defeated, from a roll of 0 to 1.
    pub fn delay(&self, roll: f32) -> Duration {
        let [least, most] = self.after;
        Duration::from_secs_f32((least + (most - least) * roll).max(0.0))
    }
}

/// A walk under way.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    pub way: VecDeque<Vec3A>,
    pub speed: f32,
    leaves: bool,
    /// Where it stood when it was last sent on: still there and going nowhere, the navmesh has no way for it, and it goes
    /// straight.
    sent_from: Option<Vec3A>,
}

/// An NPC with a part in a FATE (`Instance::fate_cast`.)
#[derive(Debug, Clone)]
pub struct Member {
    pub fate_id: u32,
    /// Its place in `FateInstance::own_side`; none for an enemy.
    group: Option<usize>,
    pub stands_by: bool,
    pub kept_whole: bool,
    together: bool,
    goes_for: GoesFor,
    /// When it takes on whom it goes for, once its way is behind it.
    takes_on: Instant,
    /// Nobody can reach it, and it takes on nobody: an enemy on its way, what is to be kept whole before its FATE runs.
    pub out_of_reach: bool,
    /// What it has still to do: when, if that is known yet.
    steps: Vec<(Option<Instant>, Step)>,
    pub walk: Option<Walk>,
    post: Option<Vec3A>,
    cries: Vec<u32>,
    /// Not before this does it shout again.
    cries_from: Instant,
}

impl Member {
    /// Whether it leaves by itself now that its FATE is over.
    fn leaves_itself(&self) -> bool {
        self.walk.as_ref().is_some_and(|walk| walk.leaves)
            || self.steps.iter().any(|(_, step)| step.leaves)
    }

    /// One of the own side who fights.
    fn fights(&self) -> bool {
        self.group.is_some() && !self.stands_by && !self.kept_whole
    }
}

fn seconds(at: f32) -> Duration {
    Duration::from_secs_f32(at.max(0.0))
}

fn flat(a: Vec3A, b: Vec3A) -> f32 {
    Vec3A::new(a.x - b.x, 0.0, a.z - b.z).length()
}

/// What of `way` is left for one standing at `here`: from the point nearest it on.
fn rest_of(way: &VecDeque<Vec3A>, here: Vec3A) -> VecDeque<Vec3A> {
    let nearest = way
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| flat(**a, here).total_cmp(&flat(**b, here)))
        .map_or(0, |(index, _)| index);
    way.iter().copied().skip(nearest).collect()
}

/// Brings out the NPC of a layout for a FATE, as `Instance::insert_npc` does.
fn come(
    instance: &mut Instance,
    game_data: &mut GameData,
    fate_id: u32,
    npc: SpawnNpc,
) -> ObjectId {
    let actor_id = Instance::generate_actor_id();
    let npc = fate::of_the_fate(npc, fate_id);
    instance.insert_npc(actor_id, npc, &get_config(), game_data);
    actor_id
}

/// The own side's NPC of a layout comes (`QueuedTaskData::FateOwnSideComes`), if the FATE is still there.
pub fn own_side_comes(
    instance: &mut Instance,
    game_data: &mut GameData,
    fate_id: u32,
    group: usize,
    index: usize,
    now: Instant,
) {
    let Some(fate) = instance.find_fate_by_id_mut(fate_id) else {
        return;
    };
    let runs_since = fate.runs_since;
    let Some(side) = fate.own_side.get(group).cloned() else {
        return;
    };
    let Some(npc) = side
        .layouts
        .get(index)
        .and_then(|layout| instance.zone.get_battle_npc(*layout))
    else {
        tracing::warn!("FATE {fate_id} has no NPC {index} of its own side's {group} here!");
        return;
    };
    let mut npc = npc;
    npc.common.position = fate::scattered(
        npc.common.position,
        side.scatter,
        (fastrand::f32(), fastrand::f32()),
        instance.collision.as_deref(),
    );
    let actor_id = come(instance, game_data, fate_id, npc);
    takes_part(
        instance, actor_id, fate_id, group, index, &side, runs_since, now,
    );
}

/// Gives one of the own side its part.
#[allow(clippy::too_many_arguments)]
pub fn takes_part(
    instance: &mut Instance,
    actor_id: ObjectId,
    fate_id: u32,
    group: usize,
    index: usize,
    side: &OwnSide,
    runs_since: Option<Instant>,
    now: Instant,
) {
    let steps = side
        .steps
        .iter()
        .map(|step| {
            let from = match step.since {
                Since::Comes => Some(now),
                Since::Begins => runs_since,
                Since::Ends => None,
            };
            (from.map(|from| from + seconds(step.at)), step.clone())
        })
        .collect();
    // Nobody goes for one that stands by, nor for what is to be kept whole before the FATE runs.
    if side.stands_by || side.kept_whole && runs_since.is_none() {
        instance.untargetable_npcs.insert(actor_id);
    }
    instance.fate_cast.insert(
        actor_id,
        Member {
            fate_id,
            group: Some(group),
            stands_by: side.stands_by,
            kept_whole: side.kept_whole,
            together: side.together,
            goes_for: GoesFor::Anyone,
            takes_on: now,
            out_of_reach: side.kept_whole && runs_since.is_none(),
            steps,
            walk: None,
            post: side.posts.get(index).copied().map(Vec3A::from_array),
            cries: side.cries.clone(),
            cries_from: now,
        },
    );
}

/// Gives one of the enemies that has just come its way (`fate::bring_out`.)
pub fn enemy_comes(
    instance: &mut Instance,
    actor_id: ObjectId,
    fate_id: u32,
    comes: &Comes,
    now: Instant,
) {
    if comes.way.is_empty() && comes.goes_for == GoesFor::Anyone {
        return;
    }
    if comes.out_of_reach {
        instance.untargetable_npcs.insert(actor_id);
    }
    let mut steps = Vec::new();
    if !comes.way.is_empty() {
        steps.push((
            Some(now + seconds(SETS_OFF_AFTER)),
            Step {
                walk: comes.way.clone(),
                speed: comes.speed,
                ..Default::default()
            },
        ));
    }
    instance.fate_cast.insert(
        actor_id,
        Member {
            fate_id,
            group: None,
            stands_by: false,
            kept_whole: false,
            together: false,
            goes_for: comes.goes_for,
            takes_on: now + seconds(TAKES_ON_AFTER),
            out_of_reach: comes.out_of_reach,
            steps,
            walk: None,
            post: None,
            cries: Vec::new(),
            cries_from: now,
        },
    );
}

/// Its FATE runs now: what waited for that has its time, and what is to be kept whole can be gone for.
pub fn begins(network: &mut NetworkState, instance: &mut Instance, fate_id: u32, now: Instant) {
    let mut reached = Vec::new();
    for (id, member) in &mut instance.fate_cast {
        if member.fate_id != fate_id {
            continue;
        }
        for (when, step) in &mut member.steps {
            if step.since == Since::Begins && when.is_none() {
                *when = Some(now + seconds(step.at));
            }
        }
        if member.kept_whole && member.out_of_reach {
            member.out_of_reach = false;
            reached.push(*id);
        }
    }
    for id in reached {
        within_reach(network, instance, id);
    }
}

/// Its FATE is over: those with a step for that take it, and stay for it (`stays_on`.)
pub fn ends(instance: &mut Instance, fate_id: u32, now: Instant) {
    for member in instance.fate_cast.values_mut() {
        if member.fate_id != fate_id {
            continue;
        }
        // Whatever it had still to do before is behind it.
        member.steps.retain(|(_, step)| step.since == Since::Ends);
        for (when, step) in &mut member.steps {
            *when = Some(now + seconds(step.at));
        }
    }
}

/// Whether an NPC of an ended FATE leaves in its own time, not with the others.
pub fn stays_on(instance: &Instance, actor_id: ObjectId) -> bool {
    instance
        .fate_cast
        .get(&actor_id)
        .is_some_and(Member::leaves_itself)
}

/// Whether a FATE has a side of its own here, so that its end isn't over until they are gone (`tick`.)
pub fn has_own_side(instance: &Instance, fate_id: u32) -> bool {
    instance
        .fate_cast
        .values()
        .any(|member| member.fate_id == fate_id && member.group.is_some())
}

/// How many are left of what a FATE is to keep whole; none if it has nothing of the kind.
pub fn left_whole(instance: &Instance, fate_id: u32) -> Option<u8> {
    let mut any = false;
    let left = instance
        .fate_cast
        .iter()
        .filter(|(_, member)| member.fate_id == fate_id && member.kept_whole)
        .inspect(|_| any = true)
        .filter(|(id, _)| standing(instance, **id))
        .count();
    any.then_some(left.min(u8::MAX as usize) as u8)
}

fn standing(instance: &Instance, id: ObjectId) -> bool {
    instance.find_actor(id).is_some_and(|actor| {
        matches!(actor, NetworkedActor::Npc { state, .. } if *state != NpcState::Dead)
            && actor.get_common_spawn().health_points > 0
    })
}

/// It can be gone for from now on: everyone is told (retail: ActorControl 54 `[1]`.)
fn within_reach(network: &mut NetworkState, instance: &mut Instance, id: ObjectId) {
    instance.untargetable_npcs.remove(&id);
    if let Some(actor) = instance.find_actor_mut(id) {
        actor
            .get_common_spawn_mut()
            .display_flags
            .remove(DisplayFlag::UNK2);
    }
    network.send_ac_in_range_instance(
        instance,
        id,
        ActorControlCategory::SetTargetable { targetable: true },
    );
}

/// `id` has someone to fight: `npc_behavior` takes it up from its enmity.
fn takes_on(instance: &mut Instance, id: ObjectId, target: ObjectId) {
    if let Some(NetworkedActor::Npc {
        enmity,
        returning_home,
        ..
    }) = instance.find_actor_mut(id)
    {
        *returning_home = false;
        enmity.entry(target).or_insert(1);
    }
}

/// Whether an NPC stands about with nothing to fight.
fn idle(instance: &Instance, id: ObjectId) -> bool {
    matches!(
        instance.find_actor(id),
        Some(NetworkedActor::Npc { state, enmity, .. })
            if *state == NpcState::Wander && enmity.is_empty()
    )
}

/// The parts of every FATE's NPCs in the instance, once a tick before the NPCs move.
pub fn tick(
    network: &std::sync::Arc<Mutex<NetworkState>>,
    game_data: &std::sync::Arc<Mutex<GameData>>,
    instance: &mut Instance,
    now: Instant,
) {
    if instance.fate_cast.is_empty() && instance.fates_clearing.is_empty() {
        return;
    }
    let ids: Vec<ObjectId> = instance.fate_cast.keys().copied().collect();
    let here: Vec<ObjectId> = ids
        .into_iter()
        .filter(|id| instance.find_actor(*id).is_some())
        .collect();
    instance.fate_cast.retain(|id, _| here.contains(id));

    for id in here {
        if standing(instance, id) {
            steps(network, game_data, instance, id, now);
            walks(network, instance, id);
            cries(network, game_data, instance, id, now);
        }
    }
    goes_for(network, instance, now);
    kept_whole(network, instance);

    // A FATE that is over is gone with the last of its NPCs.
    let clearing: Vec<u32> = instance.fates_clearing.iter().copied().collect();
    for fate_id in clearing {
        let any = instance.actors.values().any(|actor| {
            matches!(actor, NetworkedActor::Npc { .. })
                && actor.get_common_spawn().fate_id as u32 == fate_id
        });
        if !any {
            instance.fates_clearing.remove(&fate_id);
            fate::tell_fate_state(&mut network.lock(), instance, fate_id, FateState::Unk0);
        }
    }
}

/// What an NPC's part has for it now.
fn steps(
    network: &std::sync::Arc<Mutex<NetworkState>>,
    game_data: &std::sync::Arc<Mutex<GameData>>,
    instance: &mut Instance,
    id: ObjectId,
    now: Instant,
) {
    let mut due = Vec::new();
    if let Some(member) = instance.fate_cast.get_mut(&id) {
        member.steps.retain(|(when, step)| {
            let is_due = when.is_some_and(|when| when <= now);
            if is_due {
                due.push(step.clone());
            }
            !is_due
        });
    }
    for step in due {
        if let Some(line) = step.say {
            say(network, game_data, instance, id, line);
        }
        if let Some(timeline_id) = step.pose {
            network.lock().send_ac_in_range_instance(
                instance,
                id,
                ActorControlCategory::PlayActionTimeline { timeline_id },
            );
        }
        if !step.walk.is_empty() {
            let walk = Walk {
                way: step.walk.iter().copied().map(Vec3A::from_array).collect(),
                speed: step
                    .speed
                    .unwrap_or(crate::server::npc_behavior::NPC_RUN_SPEED),
                leaves: step.leaves,
                sent_from: None,
            };
            if let Some(member) = instance.fate_cast.get_mut(&id) {
                member.walk = Some(walk);
            }
            // (Leaving, it is through with fighting.)
            stop(instance, id, step.leaves);
        } else if step.leaves {
            leave(&mut network.lock(), instance, id);
        }
    }
}

/// An NPC's line (NpcYell), under the row's name or its own when the row has none.
fn say(
    network: &std::sync::Arc<Mutex<NetworkState>>,
    game_data: &std::sync::Arc<Mutex<GameData>>,
    instance: &Instance,
    id: ObjectId,
    line: u32,
) {
    let name_id = match game_data.lock().get_npc_yell_name_id(line) {
        Some(name_id) if name_id != 0 => name_id,
        _ => instance
            .find_actor(id)
            .map_or(0, |actor| actor.get_common_spawn().name_id),
    };
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::NpcYell {
        object_id: ObjectTypeId {
            object_id: id,
            object_type: ObjectTypeKind::None,
        },
        name_id,
        npc_yell_id: line,
        param1: fastrand::u32(..99),
        param2: 0,
        param3: 0,
        param4: 0,
    });
    network.lock().send_in_range_instance(
        id,
        instance,
        FromServer::PacketSegment(ipc, id),
        DestinationNetwork::ZoneClients,
    );
}

/// One in a fight shouts, when it is time for it (`OwnSide::cries`.)
fn cries(
    network: &std::sync::Arc<Mutex<NetworkState>>,
    game_data: &std::sync::Arc<Mutex<GameData>>,
    instance: &mut Instance,
    id: ObjectId,
    now: Instant,
) {
    if !matches!(
        instance.find_actor(id),
        Some(NetworkedActor::Npc { state, .. }) if *state == NpcState::Hate
    ) {
        return;
    }
    let Some(member) = instance.fate_cast.get_mut(&id) else {
        return;
    };
    if member.cries_from > now {
        return;
    }
    let Some(line) = fastrand::choice(&member.cries).copied() else {
        return;
    };
    member.cries_from = now + Duration::from_secs(fastrand::u64(12..=15));
    say(network, game_data, instance, id, line);
}

/// Whatever it was walking to is forgotten; with `fight`, whom it fights too.
fn stop(instance: &mut Instance, id: ObjectId, fight: bool) {
    let Some(NetworkedActor::Npc {
        state,
        enmity,
        navmesh_target,
        navmesh_path,
        ..
    }) = instance.find_actor_mut(id)
    else {
        return;
    };
    if fight {
        enmity.clear();
    }
    if *state == NpcState::Wander {
        *navmesh_target = None;
        navmesh_path.clear();
    }
}

fn leave(network: &mut NetworkState, instance: &mut Instance, id: ObjectId) {
    instance.cancel_actor_tasks(id);
    network.remove_actor(instance, id);
    instance.fate_cast.remove(&id);
}

/// An NPC on its way goes on along it (`npc_behavior` walks it), again after a fight; at its end it is there. One of the
/// own side with a post and nothing else to do goes back to it.
fn walks(network: &std::sync::Arc<Mutex<NetworkState>>, instance: &mut Instance, id: ObjectId) {
    let Some(member) = instance.fate_cast.get(&id) else {
        return;
    };
    let (walk, post) = (
        member.walk.clone(),
        member
            .post
            .filter(|_| member.steps.iter().all(|(when, _)| when.is_none())),
    );
    let Some(NetworkedActor::Npc {
        state,
        enmity,
        spawn,
        navmesh_target,
        navmesh_path,
        home,
        returning_home,
        ..
    }) = instance.find_actor_mut(id)
    else {
        return;
    };
    let at = spawn.common.position.0;
    if *state != NpcState::Wander || !enmity.is_empty() {
        // It goes on from where the fight leaves it.
        if let Some(walk) = instance
            .fate_cast
            .get_mut(&id)
            .and_then(|member| member.walk.as_mut())
        {
            walk.sent_from = None;
        }
        return;
    }
    let to_its_post = |leaves_walk: Option<Walk>| match (leaves_walk, post) {
        (None, Some(post)) if flat(at, post) > POST_WITHIN => Some(Walk {
            way: [post].into(),
            speed: crate::server::npc_behavior::NPC_RUN_SPEED,
            leaves: false,
            sent_from: None,
        }),
        (walk, _) => walk,
    };
    let Some(mut walk) = to_its_post(walk) else {
        return;
    };
    // (Where it stands is its home meanwhile: it neither gives up a fight for being far from where it came nor runs back.)
    *home = at;
    *returning_home = false;
    let there = walk
        .way
        .back()
        .is_none_or(|end| flat(at, *end) <= THERE_WITHIN);
    if there {
        *navmesh_target = None;
        navmesh_path.clear();
        if walk.leaves {
            leave(&mut network.lock(), instance, id);
            return;
        }
        // On to its post, if that is elsewhere.
        let next = to_its_post(None);
        if let Some(member) = instance.fate_cast.get_mut(&id) {
            member.walk = next;
        }
        return;
    }
    if walk.sent_from.is_none() || navmesh_target.is_none() {
        // Straight, if it was sent on and got nowhere.
        let stuck = walk.sent_from.is_some_and(|from| flat(from, at) < 0.1);
        walk.way = rest_of(&walk.way, at);
        walk.sent_from = Some(at);
        let path = if stuck {
            walk.way.clone()
        } else {
            path_along(&instance.navmesh, at, &walk.way)
        };
        let end = walk.way.back().copied();
        if let Some(NetworkedActor::Npc {
            navmesh_target,
            navmesh_path,
            navmesh_path_lerp,
            last_position,
            ..
        }) = instance.find_actor_mut(id)
        {
            *navmesh_target = end.map(NpcTarget::Position);
            *navmesh_path = path;
            *navmesh_path_lerp = 0.0;
            *last_position = Some(at);
        }
        if let Some(member) = instance.fate_cast.get_mut(&id) {
            member.walk = Some(walk);
        }
    }
}

/// The way as it's walked: over the navmesh from each of its points to the next, straight where that has none.
fn path_along(
    navmesh: &crate::navmesh::Navmesh,
    from: Vec3A,
    way: &VecDeque<Vec3A>,
) -> VecDeque<Vec3A> {
    let mut path = VecDeque::new();
    let mut here = from;
    for next in way {
        let (leg, short) = navmesh.find_path(here, *next);
        // (A path starts where it stands: no step there.)
        path.extend(leg.iter().copied().filter(|point| flat(*point, here) > 0.1));
        if leg.is_empty() || short {
            path.push_back(*next);
        }
        here = *next;
    }
    path
}

/// Enemies take on what they came for once they are there, and the own side stands by its own.
fn goes_for(network: &std::sync::Arc<Mutex<NetworkState>>, instance: &mut Instance, now: Instant) {
    let mut arrived: Vec<(ObjectId, u32, GoesFor, bool)> = instance
        .fate_cast
        .iter()
        .filter(|(_, member)| member.group.is_none() && member.takes_on <= now)
        .filter(|(_, member)| member.walk.is_none() && member.steps.is_empty())
        .map(|(id, member)| (*id, member.fate_id, member.goes_for, member.out_of_reach))
        .collect();
    arrived.sort_by_key(|(id, ..)| id.0);
    for (id, fate_id, goes_for, out_of_reach) in arrived {
        if !standing(instance, id) {
            continue;
        }
        if out_of_reach {
            within_reach(&mut network.lock(), instance, id);
            if let Some(member) = instance.fate_cast.get_mut(&id) {
                member.out_of_reach = false;
            }
        }
        if goes_for == GoesFor::Anyone || !idle(instance, id) {
            continue;
        }
        let mut targets: Vec<ObjectId> = instance
            .fate_cast
            .iter()
            .filter(|(_, member)| member.fate_id == fate_id)
            .filter(|(_, member)| match goes_for {
                GoesFor::KeptWhole => member.kept_whole,
                _ => member.fights(),
            })
            .map(|(id, _)| *id)
            .filter(|id| standing(instance, *id))
            .collect();
        targets.sort_by_key(|id| id.0);
        if let Some(target) = fastrand::choice(&targets).copied() {
            takes_on(instance, id, target);
            // Whoever it goes for has seen it coming.
            if goes_for == GoesFor::OwnSide && idle(instance, target) {
                takes_on(instance, target, id);
            }
        }
    }

    // One of a group that fights together at someone: the rest of it with it.
    let mut fought: Vec<(u32, usize, ObjectId)> = Vec::new();
    let mut waiting: Vec<(u32, usize, ObjectId)> = Vec::new();
    for (id, member) in &instance.fate_cast {
        let (Some(group), true) = (member.group, member.together && member.fights()) else {
            continue;
        };
        if member.walk.as_ref().is_some_and(|walk| walk.leaves) || !standing(instance, *id) {
            continue;
        }
        if let Some(NetworkedActor::Npc { enmity, .. }) = instance.find_actor(*id) {
            match enmity.keys().min_by_key(|foe| foe.0) {
                Some(foe) => fought.push((member.fate_id, group, *foe)),
                None if idle(instance, *id) => waiting.push((member.fate_id, group, *id)),
                None => {}
            }
        }
    }
    for (fate_id, group, id) in waiting {
        if let Some((_, _, foe)) = fought
            .iter()
            .find(|(fate, of, _)| *fate == fate_id && *of == group)
        {
            takes_on(instance, id, *foe);
        }
    }
}

/// What is left of what each FATE is to keep whole: told as it changes (`FateStatus`), and with the last of it gone the
/// FATE has failed.
fn kept_whole(network: &std::sync::Arc<Mutex<NetworkState>>, instance: &mut Instance) {
    let running: Vec<(u32, u8)> = instance
        .fates
        .iter()
        .filter(|fate| fate.fate_state == FateState::Running)
        .filter_map(|fate| Some((fate.fate_id, left_whole(instance, fate.fate_id)?)))
        .collect();
    for (fate_id, left) in running {
        let Some(fate) = instance.find_fate_by_id_mut(fate_id) else {
            continue;
        };
        let before = fate.left_whole.replace(left);
        if before.is_none_or(|before| before == left) {
            continue;
        }
        fate::tell_status(&mut network.lock(), instance, fate_id);
        if left == 0 {
            instance.insert_task(
                ClientId::default(),
                ObjectId::default(),
                Duration::ZERO,
                QueuedTaskData::EndFate { fate_id },
            );
        }
    }
}

/// One of the own side has fallen (its Defeated has gone out): another comes for it, if its FATE sends one.
pub fn own_side_falls(instance: &mut Instance, fate_id: u32, layout_id: u32) {
    let Some(fate) = instance.find_fate_by_id_mut(fate_id) else {
        return;
    };
    let Some((group, index, after)) = fate.own_side.iter().enumerate().find_map(|(group, side)| {
        let index = side.layouts.iter().position(|of| *of == layout_id)?;
        Some((group, index, side.replaced?))
    }) else {
        return;
    };
    instance.insert_task(
        ClientId::default(),
        ObjectId::default(),
        seconds(after),
        QueuedTaskData::FateOwnSideComes {
            fate_id,
            group,
            index,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many came with each of the fifteen, twelve and fifteen defeated in FATEs 466, 487 and 227: never more than
    /// are left to come, which the horde sees to.
    #[test]
    fn how_many_come_with_each() {
        let comes = |with_each: &[u32]| Comes {
            with_each: with_each.to_vec(),
            ..Default::default()
        };
        let of = |comes: Comes, up_to: u32| (1..=up_to).map(|n| comes.with(n)).collect::<Vec<_>>();
        assert_eq!(
            of(comes(&[0, 0, 3, 1]), 12),
            [0, 0, 3, 1, 0, 0, 3, 1, 0, 0, 3, 1]
        );
        assert_eq!(of(comes(&[3, 0, 0]), 10), [3, 0, 0, 3, 0, 0, 3, 0, 0, 3]);
        assert_eq!(of(Comes::default(), 3), [1, 1, 1]);
        let after = Comes {
            after: [0.1, 0.5],
            ..Default::default()
        };
        assert_eq!(after.delay(0.0), Duration::from_secs_f32(0.1));
        assert_eq!(after.delay(1.0), Duration::from_secs_f32(0.5));
    }

    /// FATE 227's enemies came at spots of their own, never two at one.
    #[test]
    fn they_come_where_nobody_stands() {
        let comes = Comes {
            spots: vec![[77.0, 52.9, 207.8], [79.7, 55.9, 220.1]],
            ..Default::default()
        };
        let first = comes.spot(&[], |_| 0).unwrap();
        assert_eq!(first, Vec3A::new(77.0, 52.9, 207.8));
        assert_eq!(comes.spot(&[first], |_| 0).unwrap().x, 79.7);
        assert_eq!(Comes::default().spot(&[], |_| 0), None);
    }

    #[test]
    fn a_way_goes_on_from_where_it_was_left() {
        let way: VecDeque<Vec3A> = [0.0, 10.0, 20.0, 30.0]
            .map(|x| Vec3A::new(x, 0.0, 0.0))
            .into();
        assert_eq!(rest_of(&way, Vec3A::new(-5.0, 0.0, 0.0)).len(), 4);
        assert_eq!(
            rest_of(&way, Vec3A::new(19.0, 3.0, 2.0)).front(),
            Some(&Vec3A::new(20.0, 0.0, 0.0))
        );
    }
}

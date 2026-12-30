use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
    time::{Duration, Instant},
};

use crate::{
    ClientId, FromServer, GameData, StatusEffects,
    server::{
        WorldServer,
        effect::send_effects_list,
        instance::Instance,
        job_gauge::JobGauge,
        network::{DestinationNetwork, NetworkState},
        npc_behavior::PendingAction,
        party::get_party_id_from_actor_id,
        party_bot::ShownAsPlayer,
        placement::Placement,
        rotation::RotationState,
        task::QueuedTaskData,
    },
    zone_connection::{BaseParameters, TeleportQuery},
};
use glam::Vec3A;
use kawari::{
    common::{
        CharacterMode, DEAD_FADE_OUT_TIME, DistanceRange, ObjectId, ObjectTypeId, ObjectTypeKind,
        Position, SharedGroupTimelineState, Timeline, TimepointData, should_respawn_mobs,
    },
    config::get_config,
    ipc::zone::{
        ActionRequest, ActionType, ActorControlCategory, BattleNpcSubKind, CommonSpawn, Conditions,
        ObjectKind, ServerZoneIpcData, ServerZoneIpcSegment, SpawnNpc, SpawnObject, SpawnPlayer,
        SpawnTreasure,
    },
};
use parking_lot::Mutex;

#[derive(Debug, Clone, PartialEq)]
pub enum NpcState {
    /// Wanders in random directions.
    Wander,
    /// Follows its owner NPC.
    Follow,
    /// Actively targetting another actor.
    Hate,
    /// DEAD!
    Dead,
    /// Currently following a path.
    OnPath {
        /// The layout ID of the ServerPath object.
        layout_id: u32,
        /// The index of the control point we're going to.
        index: usize,
    },
    /// This NPC is in AoE test mode.
    AoeTest,
}

impl NpcState {
    /// Determines the natural state of this NPC.
    ///
    /// For example, normal NPCs should wander after resetting agro. Pets need to follow their owners instead.
    pub fn natural_state_of(spawn: &SpawnNpc) -> Self {
        if spawn.common.owner_id.is_valid() {
            Self::Follow
        } else {
            Self::Wander
        }
    }
}

#[derive(Debug, Clone)]
pub enum NpcTarget {
    Actor(ObjectId),
    Position(Vec3A),
}

/// An NPC's cast, as it was when the cast started: area attacks land where they were aimed then.
#[derive(Debug, Clone, Copy)]
pub struct NpcCast {
    /// When the cast finishes.
    pub until: Instant,
    /// How long it is from start to finish (one too quick to get out of isn't dodged: `dodge::dangers`.)
    pub length: std::time::Duration,
    /// Where its target was.
    pub target_position: Vec3A,
    /// Which way it was facing.
    pub rotation: f32,
    /// What it's casting (party bots get out of enemies' area attacks: `dodge.rs`.)
    pub action_id: u32,
    /// Whom it names (its ActorCast's target): a circle drawn round someone follows them (`npc_behavior::area_centre`.)
    pub target: ObjectId,
}

impl NpcCast {
    /// How much longer its bar runs: none for an instant action, or one waiting for its swing.
    pub fn bar_left(&self, now: Instant) -> std::time::Duration {
        if self.length.is_zero() {
            std::time::Duration::ZERO
        } else {
            self.until.saturating_duration_since(now)
        }
    }
}

#[derive(Debug, Clone)]
pub enum NetworkedActor {
    Player {
        spawn: SpawnPlayer,
        /// This actor's status effects.
        status_effects: StatusEffects,
        teleport_query: TeleportQuery,
        distance_range: DistanceRange,
        // TODO: make this is the single source-of-truth, instead of ZoneConnection handling it?
        conditions: Conditions,
        /// If this actor is currently executing a gimmick jump, and has yet to land.
        executing_gimmick_jump: bool,
        // If this actor is currently inside of an instance exit range.
        inside_instance_exit: bool,
        /// Stat parameters.
        parameters: BaseParameters,
        /// Their current duel opponent.
        dueling_opponent_id: ObjectId,
        /// Whether or not cooldowns should be cheatily removed.
        remove_cooldowns: bool,
        /// Whether the player can execute a combo action. If so, contains a Some of the last action used.
        last_combo_action: u16,
        /// Sequence into the current combo.
        combo_sequence: u8,
        /// Their current auto-attack target, if any.
        autoattack_target: Option<ObjectId>,
        /// In half-seconds (the current server logic tick.)
        autoattack_timing: i64,
        /// Server-side job gauge state (e.g. White Mage Lilies.)
        job_gauge: JobGauge,
        /// Homepoint aetheryte.
        homepoint: i32,
    },
    Npc {
        state: NpcState,
        navmesh_path: VecDeque<Vec3A>,
        navmesh_path_lerp: f32,
        navmesh_target: Option<NpcTarget>,
        last_position: Option<Vec3A>,
        spawn: SpawnNpc,
        timeline: Timeline,
        /// In half-seconds (the current server logic tick.)
        timeline_position: i64,
        /// A `from_pull` timeline: up to which of its ticks (`timeline_position`) its points have been looked at, so a
        /// point due while it was busy casting comes once it's done rather than never.
        timeline_checked: i64,
        /// A `from_pull` timeline: the action whose last use its clock counts from (`Timepoint::after`; `None` the
        /// pull), and which of its `hp_below` points have come (bits, by their place in the timeline.)
        timeline_anchor: Option<u32>,
        timeline_hp_done: u64,
        /// How much this NPC hates each actor (damage dealt to it, and so on.) It goes after whoever it hates most.
        enmity: HashMap<ObjectId, u32>,
        /// In half-seconds since it last auto-attacked (or picked up its target.)
        autoattack_timing: i64,
        /// Whether this NPC is currently invulnerable to all attacks.
        currently_invulnerable: bool,
        /// This actor's status effects.
        status_effects: StatusEffects,
        /// The last time the mob wandered.
        last_wander_timestamp: Instant,
        /// Stat parameters.
        parameters: BaseParameters,
        /// Where it spawned: it wanders around here, and gives up a chase that takes it too far away.
        home: Vec3A,
        /// Which way it faced there: an NPC that stands at a post turns back to it when it gets home.
        home_rotation: f32,
        /// It gave up a chase and is heading home, ignoring everyone until it's there.
        returning_home: bool,
        /// The cast it's in the middle of, if any. It stands still until it's done.
        cast: Option<NpcCast>,
        /// Where it is in its class rotation (`Timeline::rotation`), if it has one.
        rotation_state: RotationState,
        /// How many times it has used each of its shouting actions (`Timeline::shouts`.)
        shouts_used: HashMap<u32, u32>,
        /// Where it should stand beyond reaching its target: near its anchors, behind the tank's target (the
        /// director's `keep_near` and `stand_behind`.)
        placement: Placement,
        /// A party bot shown to clients as another player (a SpawnPlayer, `party_bot::player_spawn`) rather than an
        /// NPC; the server still treats it as this NPC. None for every other NPC.
        shown_as_player: Option<ShownAsPlayer>,
        /// A timeline action it's walking into reach to use (`npc_behavior::PendingAction`.)
        pending_action: Option<PendingAction>,
    },
    Object {
        object: SpawnObject,
        /// Name of the layer that the object originates from. Can be empty.
        layer_name: String,
    },
    Treasure {
        treasure: SpawnTreasure,
        /// When it was opened for rolls: someone coming into range then is sent the time left
        /// (`loot::show_opened`.)
        opened_at: Option<Instant>,
    },
}

impl NetworkedActor {
    pub fn get_common_spawn(&self) -> &CommonSpawn {
        match &self {
            NetworkedActor::Player { spawn, .. } => &spawn.common,
            NetworkedActor::Npc { spawn, .. } => &spawn.common,
            _ => unreachable!(),
        }
    }

    pub fn get_common_spawn_mut(&mut self) -> &mut CommonSpawn {
        match self {
            NetworkedActor::Player { spawn, .. } => &mut spawn.common,
            NetworkedActor::Npc { spawn, .. } => &mut spawn.common,
            _ => unreachable!(),
        }
    }

    /// Makes this NPC hate `actor_id` a bit more. Does nothing for other actors.
    pub fn add_enmity(&mut self, actor_id: ObjectId, amount: u32) {
        if let NetworkedActor::Npc { enmity, .. } = self {
            let entry = enmity.entry(actor_id).or_default();
            *entry = entry.saturating_add(amount.max(1));
        }
    }

    /// Puts `actor_id` at the top of this NPC's enmity (Provoke.) Does nothing for other actors.
    pub fn provoke(&mut self, actor_id: ObjectId) {
        if let NetworkedActor::Npc { enmity, .. } = self {
            let top = enmity.values().copied().max().unwrap_or(0);
            enmity.insert(actor_id, top.saturating_add(1).max(1));
        }
    }

    pub fn get_player_spawn(&self) -> Option<&SpawnPlayer> {
        match &self {
            NetworkedActor::Player { spawn, .. } => Some(spawn),
            _ => None,
        }
    }

    pub fn get_npc_spawn(&self) -> Option<&SpawnNpc> {
        match &self {
            NetworkedActor::Npc { spawn, .. } => Some(spawn),
            _ => None,
        }
    }

    pub fn position(&self) -> Position {
        match &self {
            NetworkedActor::Player { spawn, .. } => spawn.common.position,
            NetworkedActor::Npc { spawn, .. } => spawn.common.position,
            NetworkedActor::Object { object, .. } => object.position,
            NetworkedActor::Treasure { treasure, .. } => treasure.position,
        }
    }

    pub fn rotation(&self) -> f32 {
        match &self {
            NetworkedActor::Player { spawn, .. } => spawn.common.rotation,
            NetworkedActor::Npc { spawn, .. } => spawn.common.rotation,
            NetworkedActor::Object { object, .. } => object.rotation,
            NetworkedActor::Treasure { treasure, .. } => treasure.rotation,
        }
    }

    pub fn in_range_of(&self, other: &NetworkedActor) -> bool {
        // This only makes sense for players
        if let NetworkedActor::Player { distance_range, .. } = self {
            // Retail doesn't take into account Y
            let mut self_pos = self.position().0;
            self_pos.y = 0.0;

            let mut other_pos = other.position().0;
            other_pos.y = 0.0;

            let distance = Vec3A::distance(self_pos, other_pos);
            distance < distance_range.distance()
        } else {
            false
        }
    }

    /// Really only applies to Players, whether or not they have loaded in yet.
    pub fn is_valid(&self) -> bool {
        if let NetworkedActor::Player { spawn, .. } = self {
            !spawn.common.name.is_empty()
        } else {
            true
        }
    }

    /// Returns this actor's status effects list.
    pub fn status_effects(&self) -> Option<&StatusEffects> {
        match self {
            NetworkedActor::Player { status_effects, .. } => Some(status_effects),
            NetworkedActor::Npc { status_effects, .. } => Some(status_effects),
            _ => None,
        }
    }

    /// Returns this actor's status effects list.
    pub fn status_effects_mut(&mut self) -> Option<&mut StatusEffects> {
        match self {
            NetworkedActor::Player { status_effects, .. } => Some(status_effects),
            NetworkedActor::Npc { status_effects, .. } => Some(status_effects),
            _ => None,
        }
    }
}

pub fn set_player_minion(
    data: &mut WorldServer,
    network: &mut NetworkState,
    minion_id: u32,
    from_actor_id: ObjectId,
) {
    // Update our common spawn to reflect the new minion
    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
        return;
    };

    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
        return;
    };

    let NetworkedActor::Player { spawn, .. } = actor else {
        return;
    };

    spawn.common.active_minion = minion_id as u16;

    network.send_ac_in_range_inclusive(
        data,
        from_actor_id,
        ActorControlCategory::MinionSpawnControl { minion_id },
    );
}

pub fn set_character_mode(
    instance: &mut Instance,
    network: &mut NetworkState,
    from_actor_id: ObjectId,
    mode: CharacterMode,
    mode_arg: u8,
    inform_client: bool,
) {
    let is_npc;

    // Update internal data model for new spawns
    {
        let Some(actor) = instance.find_actor_mut(from_actor_id) else {
            return;
        };

        is_npc = matches!(actor, NetworkedActor::Npc { .. });

        // Skip if this mode is already set.
        if actor.get_common_spawn().mode == mode && actor.get_common_spawn().mode_arg == mode_arg {
            return;
        }

        actor.get_common_spawn_mut().mode = mode;
        actor.get_common_spawn_mut().mode_arg = mode_arg;
    }

    if is_npc {
        network.send_in_range_instance(
            from_actor_id,
            instance,
            FromServer::ActorControl(
                from_actor_id,
                ActorControlCategory::SetMode {
                    mode,
                    mode_arg: mode_arg as u32,
                },
            ),
            DestinationNetwork::ZoneClients,
        );
    } else {
        // Tell the client of their new CharacterMode, they will be in charge of distributing that information to other players
        if inform_client {
            network.send_to_by_actor_id(
                from_actor_id,
                FromServer::SetCharacterMode(mode, mode_arg),
                DestinationNetwork::ZoneClients,
            );
        }
    }
}

pub fn set_shared_group_timeline_state(
    instance: &mut Instance,
    network: &mut NetworkState,
    from_actor_id: ObjectId,
    timelines: &[u32],
) {
    let mut state = SharedGroupTimelineState::empty();
    for timeline in timelines {
        state.toggle(match timeline {
            1 => SharedGroupTimelineState::TIMELINE_1,
            2 => SharedGroupTimelineState::TIMELINE_2,
            3 => SharedGroupTimelineState::TIMELINE_3,
            4 => SharedGroupTimelineState::TIMELINE_4,
            5 => SharedGroupTimelineState::TIMELINE_5,
            6 => SharedGroupTimelineState::TIMELINE_6,
            7 => SharedGroupTimelineState::TIMELINE_7,
            8 => SharedGroupTimelineState::TIMELINE_8,
            9 => SharedGroupTimelineState::TIMELINE_9,
            10 => SharedGroupTimelineState::TIMELINE_10,
            11 => SharedGroupTimelineState::TIMELINE_11,
            12 => SharedGroupTimelineState::TIMELINE_12,
            13 => SharedGroupTimelineState::TIMELINE_13,
            14 => SharedGroupTimelineState::TIMELINE_14,
            15 => SharedGroupTimelineState::TIMELINE_15,
            16 => SharedGroupTimelineState::TIMELINE_16,
            _ => unimplemented!(),
        });
    }

    // Update internal data model for new spawns
    {
        let Some(actor) = instance.find_actor_mut(from_actor_id) else {
            return;
        };

        let NetworkedActor::Object { object, .. } = actor else {
            return;
        };

        object.args1 = state.bits();
    }

    // Inform actors
    network.send_ac_in_range_inclusive_instance(
        instance,
        from_actor_id,
        ActorControlCategory::SetSharedGroupTimelineState {
            state,
            arg2: 0,
            object_type: 0,
            layout_id: 0,
        },
    );
}

// Sends the ActorControls to inform the actor that they're dead.
pub fn kill_actor(network: Arc<Mutex<NetworkState>>, instance: &mut Instance, actor_id: ObjectId) {
    // One with a dying action uses it first, and dies after (`Timeline::dying_action`.)
    if begin_dying(&network, instance, actor_id) {
        return;
    }
    // Duty Support's player at a boss lost to before is caught instead (`second_wind.rs`.)
    if crate::server::second_wind::catches(&network, instance, actor_id, std::time::Instant::now())
    {
        return;
    }
    let was_dying = instance.dying.remove(&actor_id);
    // Its statuses go, all but the permanent ones and the raise's (`gamedata::stays_at_a_death`), and their ends with
    // them; the status list shows it, with no LoseEffect for any, as retail's (Bob: "all statuses are stripped when you
    // die save for one ... related to being revived"; his captures' 22 deaths.)
    let stripped: Vec<u16> = instance
        .find_actor(actor_id)
        .and_then(|actor| actor.status_effects())
        .map(|effects| {
            effects
                .ids()
                .filter(|id| !crate::gamedata::stays_at_a_death(*id, effects.never_ends(*id)))
                .collect()
        })
        .unwrap_or_default();
    if !stripped.is_empty() {
        if let Some(effects) = instance
            .find_actor_mut(actor_id)
            .and_then(|actor| actor.status_effects_mut())
        {
            for id in &stripped {
                effects.remove(*id);
            }
        }
        instance.retain_tasks(|task| {
            !(task.from_actor_id == actor_id
                && matches!(task.data, QueuedTaskData::LoseStatusEffect { effect_id, .. } if stripped.contains(&effect_id)))
        });
        crate::server::effect::process_effects_list(network.clone(), instance, actor_id);
    }
    // Whomever it held is let go (`modifiers::ENDS_WITH_ITS_SOURCE`.)
    let held: Vec<(ObjectId, u16)> = instance
        .actors
        .iter()
        .filter_map(|(id, actor)| Some((*id, actor.status_effects()?)))
        .flat_map(|(id, effects)| {
            crate::server::modifiers::ENDS_WITH_ITS_SOURCE
                .iter()
                .filter(move |status| {
                    effects
                        .get(**status)
                        .is_some_and(|held| held.source_actor_id == actor_id)
                })
                .map(move |status| (id, *status))
        })
        .collect();
    for (id, status) in held {
        crate::server::effect::lose_effect_instance(network.clone(), instance, id, status);
    }
    // An NPC that dies mid-cast: the cast is cut off, and everyone sees its bar go (retail: ActorControl 15 with 540, 1,
    // the action, 1, just before the death animation; the Copperbell Mines' second boss, Bob's captures of 2026-10-25.)
    let cancelled = if matches!(
        instance.find_actor(actor_id),
        Some(NetworkedActor::Npc { .. })
    ) {
        instance.cancel_actor_casts(actor_id)
    } else {
        Vec::new()
    };
    let cast_cut = match instance.find_actor(actor_id) {
        Some(NetworkedActor::Npc { spawn, .. }) => cast_cut_at_death(spawn.common.base_id),
        _ => CAST_CUT_AT_DEATH,
    };
    if let Some(NetworkedActor::Npc { cast, .. }) = instance.find_actor_mut(actor_id) {
        *cast = None;
    }

    let mut network = network.lock();
    // A player who dies mid-cast isn't casting any more: retail's Condition at the death has no Casting, and no
    // CancelCast comes (four deaths mid-cast in Bob's Chronofoil captures, 0.4-0.8 s into Cure and Stone casts.) The
    // cast's task goes with the rest of theirs below, and it was what took Casting off: left set, the client refused
    // every action after the wipe's reset (Bob's bundle 20261110-141944: "it all sees me as casting", 1.5 s into a
    // Cure II.)
    if matches!(
        instance.find_actor(actor_id),
        Some(NetworkedActor::Player { .. })
    ) {
        crate::server::action::set_casting(&mut network, actor_id, false);
    }
    for action_id in cancelled {
        network.send_ac_in_range_inclusive_instance(
            instance,
            actor_id,
            ActorControlCategory::CancelCast {
                unk1: cast_cut,
                unk2: 1,
                action_id,
                unk3: 1,
            },
        );
    }

    // First, set their state (otherwise they can still walk)
    set_character_mode(
        instance,
        &mut network,
        actor_id,
        CharacterMode::Dead,
        0,
        true,
    );

    // What their quests had brought out for them goes with them.
    if matches!(
        instance.find_actor(actor_id),
        Some(NetworkedActor::Player { .. })
    ) {
        quest_enemies_leave(&mut network, instance, actor_id);
    }

    // Then, play the death animation.
    {
        let ac = ActorControlCategory::Kill { animation_id: 0 };

        network.send_ac_in_range_inclusive_instance(instance, actor_id, ac);
    }

    // A player's gear wears down as they die (retail.)
    if matches!(
        instance.find_actor(actor_id),
        Some(NetworkedActor::Player { .. })
    ) {
        network.send_to_by_actor_id(
            actor_id,
            FromServer::PlayerDied,
            DestinationNetwork::ZoneClients,
        );
    }

    // Inform the director that their actor died
    let mut npc_id = None;
    let mut base_id = 0;
    let mut position = None;
    let mut fate_id = None;
    if let Some(actor) = instance.find_actor(actor_id)
        && let Some(npc) = actor.get_npc_spawn()
    {
        npc_id = Some(npc.common.layout_id);
        base_id = npc.common.base_id;
        fate_id = Some(npc.common.fate_id);
    }

    // Let whoever defeated it know, for quests that ask you to defeat enemies; a FATE's enemy counts them in it.
    let credited = credit_battle_npc_kill(&mut network, instance, actor_id);
    let npc_fate_id = instance
        .find_actor(actor_id)
        .map(|actor| actor.get_common_spawn().fate_id as u32)
        .unwrap_or(0);
    if npc_fate_id != 0 {
        // Only those who fought it themselves (not their party elsewhere) take part in the FATE.
        let fighters: Vec<ObjectId> = match instance.find_actor(actor_id) {
            Some(NetworkedActor::Npc { enmity, .. }) => credited
                .into_iter()
                .filter(|player| enmity.contains_key(player))
                .collect(),
            _ => Vec::new(),
        };
        let participants = instance.fate_participants.entry(npc_fate_id).or_default();
        for player in fighters {
            if !participants.contains(&player) {
                participants.push(player);
            }
        }
    }

    // Retail tells everyone nearby who defeated it 2.0-2.09 s after the death animation starts (ActorControl Defeated,
    // the killer twice; Bob's Chronofoil captures, 1,586 NPC and 92 player deaths.) The one it hated most stands in
    // for the killer; nobody (an invalid ID) if it hated no one.
    let killer = match instance.find_actor(actor_id) {
        Some(NetworkedActor::Npc { enmity, .. }) => enmity
            .iter()
            .max_by_key(|(_, amount)| **amount)
            .map(|(actor, _)| *actor)
            .unwrap_or_default(),
        _ => ObjectId::default(),
    };
    // Queued from no actor: the actor's own tasks are cancelled below.
    instance.insert_task(
        ClientId::default(),
        ObjectId::default(),
        DEFEATED_DELAY,
        QueuedTaskData::SendDefeated { actor_id, killer },
    );

    // Transistion into the dead state so they stop moving.
    if let Some(actor) = instance.find_actor_mut(actor_id)
        && let NetworkedActor::Npc { state, spawn, .. } = actor
    {
        *state = NpcState::Dead;
        position = Some(spawn.common.position);
    }

    // (One that used a dying action was heard of as it began, `begin_dying`.)
    if let Some(npc_id) = npc_id
        && !was_dying
        && let Some(director) = &mut instance.directors.first_mut()
    {
        director.on_actor_death(npc_id, position.unwrap(), actor_id);
    }

    let is_player = matches!(
        instance.find_actor(actor_id),
        Some(NetworkedActor::Player { .. })
    );
    if is_player && let Some(director) = &mut instance.directors.first_mut() {
        director.on_player_death();
    }

    // If we're associated with a Fate, that's handled by a completely different system!
    if let Some(fate_id) = fate_id
        && let Some(fate) = instance.find_fate_by_id_mut(fate_id as u32)
    {
        fate.data.on_actor_death();
    }

    // One of a FATE's own side: another may come for it (`OwnSide::replaced`.)
    if let Some(fate_id) = fate_id
        && let Some(layout_id) = npc_id
        && instance.fate_cast.contains_key(&actor_id)
    {
        instance.insert_task(
            ClientId::default(),
            ObjectId::default(),
            DEFEATED_DELAY,
            QueuedTaskData::FateOwnSideFalls {
                fate_id: fate_id as u32,
                layout_id,
            },
        );
    }

    // One of a horde FATE's enemies (`fate:defeat_enemies`) counts as its Defeated goes out, as retail's did.
    if let Some(fate_id) = fate_id
        && let Some(layout_id) = npc_id
        && instance
            .find_fate_by_id_mut(fate_id as u32)
            .and_then(|fate| fate.horde.as_ref())
            .is_some_and(|horde| horde.standing.contains(&layout_id))
    {
        instance.insert_task(
            ClientId::default(),
            ObjectId::default(),
            DEFEATED_DELAY,
            QueuedTaskData::FateDefeat {
                fate_id: fate_id as u32,
                layout_id,
                base_id,
            },
        );
    }

    // Cancel existing tasks, but not the ends of the statuses it keeps (Weakness): they stay on it while it lies, so
    // they must still go when they end. With their ends cancelled and the statuses left on, a bot that died under Regen
    // got up with it for good, shown at 0 s and never ticking (Bob's mark of 2026-11-26: "regen is staying on in rare
    // cases when it reaches 0"; Regen 18 s on a bot 4.1 s before it fell, still listed at 0.0 s from its raise on.)
    instance.retain_tasks(|task| {
        task.from_actor_id != actor_id
            || matches!(task.data, QueuedTaskData::LoseStatusEffect { .. })
    });
    let intended_use = instance.zone.intended_use;
    let quest_spawned = instance.quest_spawned_npcs.remove(&actor_id);

    // A party bot lies where it fell, as a player does, to be raised or to get up by itself (`party_bot.rs`.)
    if instance.party_bots.contains_key(&actor_id) {
        return;
    }

    // A quest's escort: what was after it turns on its owner.
    crate::server::escort::fell(instance, actor_id);

    // One its director has lie where it falls (`director:lie_fallen`) isn't faded out or taken away.
    if instance.lies_fallen.contains(&actor_id) {
        return;
    }

    // Queue up despawn if this is an NPC
    if let Some(actor) = instance.find_actor_mut(actor_id)
        && let NetworkedActor::Npc {
            spawn, timeline, ..
        } = actor
    {
        let mut new_timeline_states = Vec::new();

        // Play any timeline actions on death.
        // TODO: please de-duplicate with the other handler if possible!
        for action in &timeline.on_death {
            match action {
                TimepointData::TimelineState { states } => {
                    // Find the event object bound to our gimmick.
                    let gimmick_id = spawn.gimmick_id;
                    new_timeline_states.push((gimmick_id, states.clone()));
                }
                _ => unimplemented!(),
            }
        }

        let respawn_layout_id = comes_back(
            actor.get_common_spawn().layout_id,
            actor.get_common_spawn().fate_id,
            quest_spawned,
            should_respawn_mobs(intended_use),
        );

        for (gimmick_id, states) in new_timeline_states {
            let actor_id;
            {
                actor_id = instance.find_object_by_bind_layout_id(gimmick_id);
            }
            if let Some(actor_id) = actor_id {
                set_shared_group_timeline_state(instance, &mut network, actor_id, &states);
            }
        }

        instance.insert_task(
            ClientId::default(),
            actor_id,
            DEAD_FADE_OUT_TIME,
            QueuedTaskData::DeadFadeOut {
                actor_id,
                respawn_layout_id,
            },
        );
    }
}

/// An NPC whose timeline has a dying action (`Timeline::dying_action`) and whose health has run out begins to die: it
/// stops (its casts cut off), shows it (SetMode `[2, 2]`), uses the action on itself and dies (`FinishDying`) its
/// `death_after` later. Its director hears of its fall now, as retail's converter counted the Gyre Spumes from their
/// bursts. Returns whether it began (not one already dying, which dies now.)
pub fn begin_dying(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
) -> bool {
    if instance.dying.contains(&actor_id) {
        return false;
    }
    let Some(NetworkedActor::Npc {
        timeline, spawn, ..
    }) = instance.find_actor(actor_id)
    else {
        return false;
    };
    let Some(dying) = timeline.dying_action.clone() else {
        return false;
    };
    let (layout_id, position) = (spawn.common.layout_id, spawn.common.position);
    instance.dying.insert(actor_id);
    instance.cancel_actor_casts(actor_id);
    if let Some(NetworkedActor::Npc { cast, state, .. }) = instance.find_actor_mut(actor_id) {
        *cast = None;
        *state = NpcState::Dead;
    }
    set_character_mode(
        instance,
        &mut network.lock(),
        actor_id,
        CharacterMode::Dead,
        DYING_MODE_ARG,
        true,
    );
    instance.insert_task(
        ClientId::default(),
        actor_id,
        Duration::ZERO,
        QueuedTaskData::CastAction {
            request: ActionRequest {
                action_id: dying.action,
                action_type: ActionType::Action,
                rotation1: spawn_rotation(instance, actor_id),
                target: ObjectTypeId {
                    object_id: actor_id,
                    object_type: ObjectTypeKind::None,
                },
                ..Default::default()
            },
            interruptible: false,
        },
    );
    instance.insert_task(
        ClientId::default(),
        actor_id,
        Duration::from_secs_f32(dying.death_after.max(0.0)),
        QueuedTaskData::FinishDying,
    );
    if let Some(director) = instance.directors.first_mut() {
        director.on_actor_death(layout_id, position, actor_id);
    }
    true
}

/// An NPC using the action that ends it (`Timeline::ends_with`): SetMode `[2, 2]` goes out just before its ActionEffect, it
/// does nothing more, and it dies `death_after` later. Its director hears of its fall now, as with `begin_dying`.
pub fn ends_with_its_action(
    network: &mut NetworkState,
    instance: &mut Instance,
    actor_id: ObjectId,
    action_id: u32,
) {
    if instance.dying.contains(&actor_id) {
        return;
    }
    let Some(NetworkedActor::Npc {
        timeline,
        spawn,
        cast,
        state,
        ..
    }) = instance.find_actor_mut(actor_id)
    else {
        return;
    };
    let Some(ends) = timeline
        .ends_with
        .clone()
        .filter(|ends| ends.action == action_id && spawn.common.health_points > 0)
    else {
        return;
    };
    *cast = None;
    *state = NpcState::Dead;
    let (layout_id, position) = (spawn.common.layout_id, spawn.common.position);
    instance.dying.insert(actor_id);
    set_character_mode(
        instance,
        network,
        actor_id,
        CharacterMode::Dead,
        DYING_MODE_ARG,
        true,
    );
    instance.insert_task(
        ClientId::default(),
        actor_id,
        Duration::from_secs_f32(ends.death_after.max(0.0)),
        QueuedTaskData::FinishDying,
    );
    if let Some(director) = instance.directors.first_mut() {
        director.on_actor_death(layout_id, position, actor_id);
    }
}

/// SetMode's argument while an NPC uses its dying action (`begin_dying`): retail's `[2, 2]`.
pub const DYING_MODE_ARG: u8 = 2;

fn spawn_rotation(instance: &Instance, actor_id: ObjectId) -> f32 {
    instance
        .find_actor(actor_id)
        .map(|actor| actor.get_common_spawn().rotation)
        .unwrap_or_default()
}

/// An NPC that lay where it fell (`Instance::lies_fallen`) gets up, whole: retail's Thornmarch (Hard) moogles, all
/// seven at once 6.1 s after the last fell, each with ActorControl SetMode `[1]` and its full health in its status
/// list (Bob's Chronofoil capture a6893e03, 2026-12-02: 25760 of 25760 where the list at its death had 0.) It hates
/// no one and has no target; whether it's targetable or held is the director's to say. Returns whether it was down.
pub fn raise_npc(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
) -> bool {
    let Some(NetworkedActor::Npc {
        state,
        enmity,
        spawn,
        ..
    }) = instance.find_actor_mut(actor_id)
    else {
        return false;
    };
    if *state != NpcState::Dead {
        return false;
    }
    *state = NpcState::Wander;
    enmity.clear();
    spawn.common.health_points = spawn.common.max_health_points;
    spawn.common.target_id = Default::default();
    {
        let mut network = network.lock();
        set_character_mode(
            instance,
            &mut network,
            actor_id,
            CharacterMode::Normal,
            0,
            true,
        );
    }
    update_actor_hp_mp(network.clone(), instance, actor_id);
    crate::server::effect::process_effects_list(network, instance, actor_id);
    true
}

/// How long after its fade a quest's enemy is taken away when its player falls (retail: 1.06 s, eleven of them.)
pub const QUEST_ENEMY_GONE_AFTER: Duration = Duration::from_millis(1060);

/// The enemies a quest brought out for this player (`spawn_quest_bnpc`: theirs as `owner_id`) that still stand leave:
/// retail fades each as the player falls (ActorControl 607 `[itself, 1, 0]`, with its weapon put away and its fight
/// and target over) and deletes it 1.06 s later; none is defeated, nothing is counted. Bob's Chronofoil capture
/// a6893e03 (2026-12-02), The Gifted's last ambush lost twice: the four, then the two still standing, each time at
/// the moment of his death; walking back into the range brought all four out again and set the count back to none
/// (the quest's script.) Until then the survivors stood where they were, hurt, and being "already out" weren't
/// brought out again. Returns who left.
pub fn quest_enemies_leave(
    network: &mut NetworkState,
    instance: &mut Instance,
    owner: ObjectId,
) -> Vec<ObjectId> {
    let leaving: Vec<ObjectId> = instance
        .quest_spawned_npcs
        .iter()
        .copied()
        .filter(|id| {
            matches!(
                instance.find_actor(*id),
                Some(NetworkedActor::Npc { state, spawn, .. })
                    if *state != NpcState::Dead && spawn.common.owner_id == owner
            )
        })
        .collect();
    for &actor_id in &leaving {
        for action_id in instance.cancel_actor_casts(actor_id) {
            network.send_ac_in_range_inclusive_instance(
                instance,
                actor_id,
                ActorControlCategory::CancelCast {
                    unk1: 538,
                    unk2: 1,
                    action_id,
                    unk3: 0,
                },
            );
        }
        instance.cancel_actor_tasks(actor_id);
        instance.quest_spawned_npcs.remove(&actor_id);
        // Their connection hears it's out no more: the range that brought it out answers again.
        if let Some(NetworkedActor::Npc { spawn, .. }) = instance.find_actor(actor_id) {
            network.send_to_by_actor_id(
                owner,
                FromServer::QuestEnemyGone(spawn.common.layout_id),
                DestinationNetwork::ZoneClients,
            );
        }
        // Their escort goes with the rest, and their scripts hear of it.
        crate::server::escort::left(network, instance, actor_id);
        if let Some(NetworkedActor::Npc {
            state,
            enmity,
            cast,
            ..
        }) = instance.find_actor_mut(actor_id)
        {
            // Out of the fight: it does nothing more until it's taken away.
            *state = NpcState::Dead;
            enmity.clear();
            *cast = None;
        }
        network.send_ac_in_range_inclusive_instance(
            instance,
            actor_id,
            ActorControlCategory::FadeOut {
                actor: actor_id,
                kind: 1,
                unk: 0,
                time: 0,
            },
        );
        instance.insert_task(
            ClientId::default(),
            ObjectId::default(),
            QUEST_ENEMY_GONE_AFTER,
            QueuedTaskData::DeadDespawn {
                actor_id,
                respawn_layout_id: None,
            },
        );
    }
    leaving
}

/// A battle NPC a key item took goes (`event_item_effects.json`'s `captures`; Don't Let the Cat out of the Bag's
/// hecatoncheir, Bob's Chronofoil capture 651981e7): retail's ActorControl 2 `[2]` and 14 `[0]`, an EffectResult with
/// its health at 0, and its DeleteActor 0.49 s later. It isn't defeated: no Defeated, no kill counted for anyone, no
/// director told. An open-world one comes back as after a death.
pub fn capture_battle_npc(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    quietly: bool,
) {
    const GONE_AFTER: Duration = Duration::from_millis(490);
    let Some(NetworkedActor::Npc { state, spawn, .. }) = instance.find_actor_mut(actor_id) else {
        return;
    };
    if *state == NpcState::Dead {
        return;
    }
    *state = NpcState::Dead;
    spawn.common.health_points = 0;
    let max_health = spawn.common.max_health_points;
    let class_job = spawn.common.classjob_id;
    let layout_id = spawn.common.layout_id;
    let fate = spawn.common.fate_id;
    let owner = spawn.common.owner_id;
    instance.cancel_actor_tasks(actor_id);
    let quest_spawned = instance.quest_spawned_npcs.remove(&actor_id);
    if quest_spawned {
        network.lock().send_to_by_actor_id(
            owner,
            FromServer::QuestEnemyGone(layout_id),
            DestinationNetwork::ZoneClients,
        );
    }
    // Quietly: no defeat shown, only gone (retail's zu egg, Shocking Discoveries' ITEM0: ActorControl 607 and its
    // DeleteActor 1.11 s later, nothing between; Bob's Chronofoil capture b58bf0d5, 2026-11-23.)
    if !quietly {
        let mut network = network.lock();
        set_character_mode(
            instance,
            &mut network,
            actor_id,
            CharacterMode::Dead,
            0,
            true,
        );
        network.send_ac_in_range_inclusive_instance(
            instance,
            actor_id,
            ActorControlCategory::Kill { animation_id: 0 },
        );
        let sequence = network.global_action_sequence;
        network.global_action_sequence += 1;
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::EffectResult(
            kawari::ipc::zone::EffectResult {
                count: 1,
                global_sequence: sequence,
                target_id: actor_id,
                health_points: 0,
                max_health_points: max_health,
                classjob_id: class_job,
                ..Default::default()
            },
        ));
        network.send_in_range_inclusive_instance(
            actor_id,
            instance,
            FromServer::PacketSegment(ipc, actor_id),
            DestinationNetwork::ZoneClients,
        );
    }
    let respawn_layout_id = comes_back(
        layout_id,
        fate,
        quest_spawned,
        should_respawn_mobs(instance.zone.intended_use),
    );
    instance.insert_task(
        ClientId::default(),
        ObjectId::default(),
        GONE_AFTER,
        QueuedTaskData::DeadDespawn {
            actor_id,
            respawn_layout_id,
        },
    );
}

/// How long after an actor dies everyone is told who defeated it (retail: 2.0-2.09 s.)
/// CancelCast's first number as an NPC dies mid-cast: 540 for most.
const CAST_CUT_AT_DEATH: u32 = 540;
/// And 541 for the bases retail sent that for (`resources/data/cast_cut_codes.json`: 46 of the captures' 135 that
/// died casting, The Striking Tree (Hard)'s Ramuh, helpers and arbiters among them.)
const CAST_CUT_AT_DEATH_OTHER: u32 = 541;

#[derive(serde::Deserialize)]
struct CastCutCodes {
    cut_541: Vec<u32>,
}

/// Which CancelCast an NPC of this BNpcBase dying mid-cast sends.
pub(crate) fn cast_cut_at_death(base_id: u32) -> u32 {
    static CODES: std::sync::OnceLock<std::collections::HashSet<u32>> = std::sync::OnceLock::new();
    let other = CODES.get_or_init(|| {
        serde_json::from_str::<CastCutCodes>(include_str!(
            "../../../../resources/data/cast_cut_codes.json"
        ))
        .expect("resources/data/cast_cut_codes.json doesn't read")
        .cut_541
        .into_iter()
        .collect()
    });
    if other.contains(&base_id) {
        CAST_CUT_AT_DEATH_OTHER
    } else {
        CAST_CUT_AT_DEATH
    }
}

const DEFEATED_DELAY: Duration = Duration::from_millis(2000);

/// Informs the players that defeated a battle NPC, so their quests can count it.
///
/// Credit goes to every player it hated (that is, who fought it), along with their party members in the same instance.
fn credit_battle_npc_kill(
    network: &mut NetworkState,
    instance: &mut Instance,
    actor_id: ObjectId,
) -> Vec<ObjectId> {
    let Some(NetworkedActor::Npc { spawn, enmity, .. }) = instance.find_actor(actor_id) else {
        return Vec::new();
    };
    let spawn = spawn.clone();
    let is_player_here =
        |id: ObjectId| matches!(instance.find_actor(id), Some(NetworkedActor::Player { .. }));

    let mut credited = Vec::new();
    for &fighter in enmity.keys() {
        // (A familiar's kill is its master's.)
        let fighter = crate::server::familiar::master_of(instance, fighter).unwrap_or(fighter);
        if !is_player_here(fighter) {
            continue;
        }
        if !credited.contains(&fighter) {
            credited.push(fighter);
        }

        if let Some(party_id) = get_party_id_from_actor_id(network, fighter)
            && let Some(party) = network.parties.get(&party_id)
        {
            for member in &party.members {
                if member.is_valid()
                    && !credited.contains(&member.actor_id)
                    && is_player_here(member.actor_id)
                {
                    credited.push(member.actor_id);
                }
            }
        }
    }

    // What a quest brought out for a player (`spawn_quest_bnpc`: the quest as its handler, the player its owner) is
    // told to that player whoever felled it: You Have Selected Regicide's escort fell to an
    // ambusher and retail's quest said so to the player with its Defeated (event LogMessage 3703; Bob's Chronofoil
    // capture a6893e03, 2026-12-02.)
    let owner = spawn.common.owner_id;
    if spawn.common.handler_id.0 != 0 && is_player_here(owner) && !credited.contains(&owner) {
        credited.push(owner);
    }

    let drops_gil = drops_gil(instance, actor_id);
    // The Beastmasters whose Capture took.
    let captured: Vec<(ObjectId, u8)> = credited
        .iter()
        .filter_map(|player| {
            let beast =
                crate::server::familiar::captured(instance, actor_id, *player, fastrand::f32())?;
            Some((*player, beast))
        })
        .collect();
    for player_id in credited.iter().copied() {
        let gil = if drops_gil {
            // At the owner's rate (`drop_rates.rs`.)
            crate::server::drop_rates::gil(kill_gil(spawn.common.level, fastrand::f32()), "kills")
        } else {
            0
        };
        network.send_to_by_actor_id(
            player_id,
            FromServer::BattleNpcKilled {
                actor_id,
                base_id: spawn.common.base_id,
                name_id: spawn.common.name_id,
                layout_id: spawn.common.layout_id,
                level: spawn.common.level,
                gil,
                beast: captured
                    .iter()
                    .find(|(by, _)| *by == player_id)
                    .map(|(_, beast)| *beast),
            },
            DestinationNetwork::ZoneClients,
        );
    }
    credited
}

/// Whether a defeated enemy drops gil: in a duty, one of the zone's own enemies (not one its director spawned, the
/// bosses and the adds), with another player there. Bob's Chronofoil captures c99fe374 and cc62ad94: in the Duty Finder
/// runs (three or four other players) every kill of the dungeons' own enemies dropped gil (133 of 133) and none of the
/// bosses', their adds' or the scripted waves' (0 of 83); the Duty Support runs (no other player) dropped none (0 of
/// 208 kills.) Party bots stand in for the Duty Finder's other players and count as players (since 2026-11-10: Bob's
/// roulette of the Brayflox's Longstop, alone with three bots, dropped no gil, bundle 20261110-111747); Duty Support's
/// members (party NPCs) don't.
fn drops_gil(instance: &Instance, actor_id: ObjectId) -> bool {
    let players = instance
        .actors
        .values()
        .filter(|actor| matches!(actor, NetworkedActor::Player { .. }))
        .count()
        + instance
            .party_bots
            .values()
            .filter(|bot| bot.party_npc.is_none())
            .count();
    instance.content_finder_condition_id != 0
        && players > 1
        && instance.layout_npcs.contains(&actor_id)
}

/// The gil an enemy drops, for a roll in [0, 1): its level × 0.400-0.532, rounded down, the widest range that keeps to
/// retail's 273 drops in Bob's Chronofoil captures (level 15: 6-7 gil, mean 6.58; 16: 6-8, 6.88; 17: 6-9, 7.30.)
pub fn kill_gil(level: u8, roll: f32) -> u32 {
    let factor = KILL_GIL_LOW + (KILL_GIL_HIGH - KILL_GIL_LOW) * roll;
    (level as f32 * factor).floor() as u32
}

const KILL_GIL_LOW: f32 = 0.400;
const KILL_GIL_HIGH: f32 = 0.532;

/// Whether this is an enemy (not a party NPC, pet or chocobo): retail never sends one's UpdateHpMpTp. Its health reaches
/// clients with the hits that change it (their EffectResultBasic), and its StatusEffectList otherwise (a damage over time
/// tick: ActorControl 1541, then the list). Bob's Copperbell Mines capture with Duty Support (2026-10-25): 562
/// UpdateHpMpTp, all the player's and the party NPCs', none from the 1,500 enemy results.
fn is_enemy(actor: &NetworkedActor) -> bool {
    matches!(actor, NetworkedActor::Npc { .. })
        && matches!(
            actor.get_common_spawn().object_kind,
            ObjectKind::BattleNpc(BattleNpcSubKind::Enemy | BattleNpcSubKind::Part)
        )
}

/// Updates others about this actor's HP and MP after a hit an ActionEffect shows: the same as `update_actor_hp_mp`, but
/// nothing for an enemy, whose new health its EffectResultBasic carries as the hit lands (`action.rs`).
pub fn update_actor_hp_mp_after_hit(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    target_actor_id: ObjectId,
) {
    if instance.find_actor(target_actor_id).is_some_and(is_enemy) {
        kill_if_dead(network, instance, target_actor_id);
    } else {
        update_actor_hp_mp(network, instance, target_actor_id);
    }
}

/// Starts this actor's death if its health ran out.
fn kill_if_dead(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    target_actor_id: ObjectId,
) {
    if let Some(actor) = instance.find_actor(target_actor_id) {
        let common_spawn = actor.get_common_spawn();
        if common_spawn.health_points == 0 && common_spawn.mode != CharacterMode::Dead {
            kill_actor(network, instance, target_actor_id);
        }
    }
}

/// Updates other actors about this actor's HP and MP: only when they changed since last time (Kawari sent the same
/// numbers about every half second, 2,295 lists to retail's 562 in the same stretch of the Copperbell Mines), and for
/// an enemy as its StatusEffectList (see `is_enemy`).
pub fn update_actor_hp_mp(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    target_actor_id: ObjectId,
) {
    let mut send_kill_actor = false;
    // Inform the client of the new actor's HP/MP
    {
        let Some(actor) = instance.find_actor(target_actor_id) else {
            return;
        };

        let common_spawn = actor.get_common_spawn();
        let numbers = (
            common_spawn.health_points,
            common_spawn.resource_points,
            common_spawn.max_resource_points,
        );
        let unchanged = instance.last_hp_mp.get(&target_actor_id) == Some(&numbers);
        let died = common_spawn.health_points == 0 && common_spawn.mode != CharacterMode::Dead;

        if unchanged {
            // Nothing new to tell anyone.
        } else if crate::common::is_crafter(common_spawn.classjob_id) || is_enemy(actor) {
            // UpdateHpMpTp has no CP: the client takes it from StatusEffectList only (7.57: 0x140B383A0 writes MP and
            // GP, 0x140B38500 the class's own resource.)
            send_effects_list(network.clone(), instance, target_actor_id);
        } else {
            // Its last field is GP (the client writes it to CharacterData.GatheringPoints); MP for anyone else.
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::UpdateHpMpTp {
                hp: common_spawn.health_points,
                mp: common_spawn.resource_points,
                max_mp: if crate::common::is_gatherer(common_spawn.classjob_id) {
                    common_spawn.resource_points
                } else {
                    common_spawn.max_resource_points
                },
            });
            let mut network = network.lock();
            network.send_in_range_inclusive_instance(
                target_actor_id,
                instance,
                FromServer::PacketSegment(ipc, target_actor_id),
                DestinationNetwork::ZoneClients,
            );
        }

        if died {
            send_kill_actor = true;
        }
        instance.last_hp_mp.insert(target_actor_id, numbers);
    }

    if send_kill_actor {
        kill_actor(network.clone(), instance, target_actor_id);
    }
}

pub fn spawn_custom_bnpc(
    data: &mut WorldServer,
    game_data: &mut GameData,
    from_actor_id: ObjectId,
    base_id: u32,
    name_id: u32,
) -> Option<ObjectId> {
    let actor_id = Instance::generate_actor_id();
    {
        let instance = data.find_actor_instance_mut(from_actor_id)?;
        let actor = instance.find_actor(from_actor_id)?;

        let NetworkedActor::Player { spawn, .. } = actor else {
            return None;
        };

        let base_npc =
            create_npc_common_spawn(game_data, base_id, name_id, None, spawn.common.level as u32);
        let npc_spawn = SpawnNpc {
            common: CommonSpawn {
                position: spawn.common.position,
                ..base_npc.common
            },
            ..base_npc
        };

        let config = get_config();
        instance.insert_npc(actor_id, npc_spawn.clone(), &config, game_data);
    }

    Some(actor_id)
}

/// Creates the NPC spawn data based off of game data and whatever parameters you require.
/// The health of an ordinary enemy by level (1 to 50), from Sapphire's BnpcBaseHp table. Retail keeps enemy stats on
/// its servers, so they aren't in the game data. Kawari Bestiary's recording of the Central Shroud on retail matched it
/// at every level it saw (1-14, 28-34), except 43, where retail has 1891 rather than Sapphire's 1872. Drop-ins can
/// still set `hp` per enemy (for elites and the like), and enemies above level 50 use the old player-style calculation.
const BNPC_BASE_HP: [u32; 50] = [
    44, 51, 59, 68, 91, 108, 126, 143, 160, 192, 217, 243, 268, 293, 319, 344, 369, 394, 420, 413,
    458, 493, 532, 568, 594, 641, 677, 714, 750, 780, 887, 965, 1055, 1142, 1220, 1306, 1409, 1515,
    1587, 1601, 1703, 1789, 1891, 2008, 2112, 2180, 2314, 2383, 2501, 2589,
];

/// Heavensward's field zones (ExVersion 1) use higher HP from level 50 (Bob's Chronofoil captures: exactly one HP per
/// level for ordinary enemies, levels 50-60; 60 is from Azys Lla only.)
const BNPC_BASE_HP_HEAVENSWARD: [(u8, u32); 11] = [
    (50, 6679),
    (51, 7320),
    (52, 7939),
    (53, 8525),
    (54, 9084),
    (55, 9647),
    (56, 9980),
    (57, 10394),
    (58, 10800),
    (59, 11072),
    (60, 11068),
];
/// Shadowbringers' field zones (ExVersion 3), levels 70-80 (74 wasn't seen: between 73's and 75's.) 80 is also the
/// plain trash HP in level 80 dungeons.
const BNPC_BASE_HP_SHADOWBRINGERS: [(u8, u32); 11] = [
    (70, 30677),
    (71, 34907),
    (72, 35942),
    (73, 36868),
    (74, 37673),
    (75, 38478),
    (76, 39129),
    (77, 40048),
    (78, 40901),
    (79, 41915),
    (80, 42687),
];

/// An ordinary field enemy's health in a zone of this expansion (TerritoryType's ExVersion) at this level, if retail's
/// was seen: A Realm Reborn's table for ExVersion 0 (and anything below level 50), Heavensward's and Shadowbringers'
/// where they apply.
pub fn field_enemy_base_hp(ex_version: u8, level: u8) -> Option<u32> {
    let table: &[(u8, u32)] = match ex_version {
        1 => &BNPC_BASE_HP_HEAVENSWARD,
        3 => &BNPC_BASE_HP_SHADOWBRINGERS,
        _ => &[],
    };
    table
        .iter()
        .find(|(at, _)| *at == level)
        .map(|(_, hp)| *hp)
        .or_else(|| bnpc_base_hp(level))
}

/// Ordinary enemies' health at this level, if it's in the table.
pub fn bnpc_base_hp(level: u8) -> Option<u32> {
    level
        .checked_sub(1)
        .and_then(|index| BNPC_BASE_HP.get(index as usize))
        .copied()
}

pub fn create_npc_common_spawn(
    game_data: &mut GameData,
    base_id: u32,
    name_id: u32,
    hp: Option<u32>,
    level: u32,
) -> SpawnNpc {
    let (model_chara, battalion, customize, rank, equip, behavior) =
        game_data.find_bnpc(base_id).unwrap();

    let usable_hp;
    if let Some(hp) = hp {
        usable_hp = hp;
    } else if let Some(hp) = level
        .checked_sub(1)
        .and_then(|index| BNPC_BASE_HP.get(index as usize))
    {
        usable_hp = *hp;
    } else {
        let classjob_id = 0; // Pretty sure it's this for all enemies
        let modifiers = game_data
            .get_class_job_modifiers(classjob_id as u32)
            .expect("Failed to read param grow");

        let tribe_row = game_data
            .get_tribe(classjob_id)
            .expect("Failed to read racial attributes");

        let param_grow = game_data
            .get_param_grow(level)
            .expect("Failed to read param grow");

        let mut base_parameters = BaseParameters::default();
        let primary_stat = game_data
            .get_job_primary_stat(classjob_id as u16)
            .unwrap_or(1);
        base_parameters.perform_calculations(primary_stat, &tribe_row, &param_grow, &modifiers);
        base_parameters.calculate_potencies(&param_grow, None); // TODO: If NPCs have classjob modifiers and such, change that None!

        usable_hp = base_parameters.hp;
    }

    SpawnNpc {
        character_data_icon: rank,
        common: CommonSpawn {
            base_id,
            name_id,
            max_health_points: usable_hp,
            health_points: usable_hp,
            model_chara,
            object_kind: ObjectKind::BattleNpc(BattleNpcSubKind::Enemy),
            battalion,
            level: level as u8,
            look: customize,
            behavior,
            ..game_data.get_npc_equip(equip as u32).unwrap_or_default()
        },
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::kill_gil;

    /// Retail's ranges (Bob's Chronofoil captures: 273 drops at levels 15-17.)
    #[test]
    fn kill_gil_as_retail() {
        for (level, low, high) in [(15, 6, 7), (16, 6, 8), (17, 6, 9)] {
            assert_eq!(kill_gil(level, 0.0), low, "level {level}");
            assert_eq!(kill_gil(level, 0.9999), high, "level {level}");
        }
    }
}

/// The layout a defeated NPC is to come back from once its zone's time for that has passed (`RespawnMob`), if it
/// does: the zone's own enemies do, where zones bring theirs back; one a quest brought out doesn't, and neither does
/// a FATE's, which brings out its own. Bob's mark of 2026-12-19 on `fe67ed2`: FATE 555's zombies came back 71 s after
/// each fell as the zone's (no FATE on them, eleven of the 26 he had defeated when he marked it), fought like the
/// rest and counted for nothing: "killed far and above more than 15 before it showed even half progress".
pub(crate) fn comes_back(
    layout_id: u32,
    fate_id: u16,
    quest_spawned: bool,
    zone_brings_back: bool,
) -> Option<u32> {
    (layout_id != 0 && fate_id == 0 && !quest_spawned && zone_brings_back).then_some(layout_id)
}

use glam::{Affine3A, EulerRot, Vec3A};
use parking_lot::Mutex;
use std::{
    collections::HashMap,
    env::consts::EXE_SUFFIX,
    process::Command,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::mpsc::Receiver;

use crate::{
    GameData, Navmesh, WarpInfo, WorldDatabase,
    lua::KawariLua,
    server::{
        action::{
            event_item_on_ground_landed, execute_action, handle_action_messages,
            targets_event_object, use_action_among_event_npcs, use_action_on_event_object,
            use_event_item,
        },
        actor::{
            NetworkedActor, NpcState, kill_actor, set_character_mode, set_player_minion,
            spawn_custom_bnpc, update_actor_hp_mp,
        },
        chat::handle_chat_messages,
        director::{
            DirectorData, director_tick, handle_director_messages, handle_director_trigger,
            send_director_vars,
        },
        effect::{handle_effect_messages, remove_effect, send_effects_list},
        fate::{ended_fate, fate_tick, start_fate, unk10_fate},
        instance::{
            EventActionInterruption, Instance, NavmeshGenerationStep, WEATHER_WINDOW_SECONDS,
            remove_actor_from_instance,
        },
        linkshell::handle_linkshell_messages,
        network::{DestinationNetwork, NetworkState},
        party::{
            NUM_TARGET_SIGNS, get_party_id_from_actor_id, handle_party_messages,
            send_party_positions, update_party_position, update_party_waymark,
            update_party_waymarks,
        },
        social::handle_social_messages,
        spawn_allocator::SpawnAllocator,
        task::QueuedTaskData,
        zone::{
            MapGimmick, change_zone_to_player, change_zone_warp_to_entrance,
            change_zone_warp_to_pop_range, do_change_zone, handle_zone_messages,
        },
    },
};
use kawari::{
    common::{
        CharacterMode, DEAD_DESPAWN_TIME, HandlerId, HandlerType, LogMessageType,
        MAX_SPAWNED_ACTORS, MAX_SPAWNED_OBJECTS, MOB_RESPAWN_TIME, ObjectId, ObjectTypeId,
        ObjectTypeKind, Position, WarpType, determine_initial_pop_range, euler_to_direction,
        mob_respawn_time, timestamp_secs,
    },
    config::get_config,
    ipc::zone::{
        ActionRequest, ActionType, ActorControlCategory, BattleNpcSubKind, ClientTriggerCommand,
        ClientTriggerTarget, Condition, Conditions, DutyFinderSetting, EnmityList, Hater,
        HaterList, ObjectKind, PlayerEnmity, PlayerVisibility, PrepareZoning, PrepareZoningFlag,
        ServerNoticeMessage, ServerZoneIpcData, ServerZoneIpcSegment, WaymarkPreset, WeatherChange,
    },
};

use super::{ClientId, FromServer, ToServer};

mod action;
mod actor;
pub mod bot_friends;
mod bot_rotation;
mod brink;
mod channel;
mod chat;
mod companion;
pub use action::TargetSide;
pub use companion::{
    COMMAND_FOLLOW, COMMAND_HEALER, COMMAND_WITHDRAW, CompanionProfile, MAX_RANK, eat_onion,
    gain_exp,
};
pub use familiar::{BEASTS, BeastOrder, Bestiary, FAMILIAR_BASE, same_beast};
pub mod daily;
mod director;
mod dodge;
pub mod drop_rates;
pub mod duty_finder;
mod effect;
mod fall;
pub(crate) use channel::HELD_FLAGS as HELD_STATUS_FLAGS;
pub(crate) use fall::is_flying;
pub mod game_events;
mod gate;
mod glamour;
mod instance;
pub use instance::InstanceQuery;
mod instinct;
mod job_gauge;
mod keybound;
mod keybound_mechanics;
mod landings;
mod launcher;
pub(crate) use keybound::DUTY as KEYBOUND_DUTY;
pub(crate) use keybound::{
    ITEM_COFFER as KEYBOUND_COFFER, ITEM_MGC as KEYBOUND_MGC, LOG_COFFER as KEYBOUND_LOG_COFFER,
    LOG_MGC as KEYBOUND_LOG_MGC, LOG_MGP as KEYBOUND_LOG_MGP, rewards as keybound_rewards,
};
mod loot;
mod modifiers;
use job_gauge::CLASSJOB_WHITE_MAGE;
mod barrier;
mod linkshell;
mod network;
mod paralysis;
mod party;
mod party_bot;
pub(crate) use party_bot::{CreatorLook, GearRow};
mod escort;
mod familiar;
mod follow;
mod party_npc;
mod periodic;
mod pet;
pub(crate) use director::QUEST_BATTLE_ECHO_HP;
pub use paralysis::STATUS_PARALYSIS;
use paralysis::paralysis_tick;
pub use party::{Party, PartyMember};
pub(crate) use party::{own_cutscene_state, own_status_icon};
pub use party_bot::BOT_LEVEL;
pub use party_npc::chosen_members;
use periodic::periodic_tick;

/// The navmeshes being made (their paths), so each zone's is made once however many instances of it are up.
fn navmesh_generations() -> parking_lot::MutexGuard<'static, std::collections::HashSet<String>> {
    static GENERATING: std::sync::OnceLock<Mutex<std::collections::HashSet<String>>> =
        std::sync::OnceLock::new();
    GENERATING.get_or_init(Default::default).lock()
}
pub use rotation::{ActionMechanics, GCD_GROUP};
#[cfg(test)]
mod bundle_tests;
#[cfg(test)]
mod contract_tests;
mod fate;
mod fate_cast;
#[cfg(test)]
mod fate_tests;
mod first_attack;
mod npc_behavior;
mod placement;
mod rotation;
mod rush;
mod second_wind;
mod social;
mod spawn_allocator;
mod status_floor;
mod sweep;
#[cfg(test)]
mod test_world;
mod thunderhead;
mod wipe;
// Stage 2 of the world bots, being wired into `world_bots` (docs/src/fork/world-bots.md.)
#[allow(dead_code)]
mod questing;
mod reflect;
mod resistance;
mod world_bot_life;
pub(crate) use world_bot_life::{
    listed as world_bots_listed, listed_by_content_id as world_bot_listed,
    search_entry as world_bot_search_entry,
};
mod task;
mod world_bots;
mod world_turn;
mod zone;
pub use zone::MapRange;

#[derive(Default, Debug, Clone)]
struct ClientState {
    actor_allocator: SpawnAllocator<MAX_SPAWNED_ACTORS, 1>, // Indices start at 1 because the player always takes the 0 index.
    object_allocator: SpawnAllocator<MAX_SPAWNED_OBJECTS>,
    /// When the client came into its zone (world bots are shown to it a while after: `world_bots::may_spawn`.)
    zoned_in: Option<Instant>,
}

impl ClientState {
    /// Check if this client has spawned said `object_id`.
    pub fn has_spawned(&self, object_id: ObjectId) -> bool {
        self.actor_allocator.contains(object_id) || self.object_allocator.contains(object_id)
    }
}

#[derive(Default, Debug)]
struct WorldServer {
    instances: Vec<Instance>,
    /// Each player's chocobo companion (`companion.rs`), by their actor.
    companions: HashMap<ObjectId, companion::Companion>,
    /// Each Beastmaster's beasts (`familiar.rs`), by their actor.
    beastmasters: HashMap<ObjectId, familiar::Beastmaster>,
    /// The bots of each player's party on their way with them to another zone (`party_bot::pack_for_travel`), until
    /// the player has loaded in there (`party_bot::arrive`).
    travelling_bots: HashMap<ObjectId, Vec<party_bot::TravellingBot>>,
    /// Bots shown as players about the world (`world_bots.rs`.)
    world_bots: world_bots::WorldBots,
    // TODO: Eventually remove these once we can reliably and ergonomically run misc. tasks on slower intervals!
    rested_exp_counter: i32,
    /// The festivals came or went since the last turn: the zones' weather is worked out again (Starlight's snow.)
    festivals_changed: bool,
    party_positions_counter: i32,
}

/// A new quest battle's instance before its director is set up: quest battles often take place in a copy of an
/// overworld zone, but nothing from the overworld happens in them (everything that fights is spawned by the script),
/// and it waits for its opening as a duty does (`Instance::awaiting_commence`, `director::waits_for_its_opening`), so
/// the NPCs its `onSetup` brings out neither act nor put the player in combat until the opening is over. The wait was
/// only set where duties' instances are made (`create_instance_for_content`) until 2026-11-12, so quest battles, made
/// here, never waited: Notorious Biggs' NPCs fought through Bob's opening and hit him three times in it (bundles
/// 20261111-194208 and 20261112-185310).
/// A new actor ID for something the server spawns, as retail numbers them (`Instance::generate_actor_id`).
pub(crate) fn new_actor_id() -> ObjectId {
    Instance::generate_actor_id()
}

/// A FATE's enemies still standing leave (it's over: one that ran out of time would leave its boss standing there
/// for good, and the next one beside it.)
fn remove_fate_enemies(network: &Arc<Mutex<NetworkState>>, instance: &mut Instance, fate_id: u32) {
    let left: Vec<ObjectId> = instance
        .actors
        .iter()
        .filter(|(_, actor)| match actor {
            NetworkedActor::Npc { spawn, state, .. } => {
                spawn.common.fate_id as u32 == fate_id && *state != NpcState::Dead
            }
            _ => false,
        })
        .map(|(id, _)| *id)
        // (Those of its own side with somewhere to go leave by themselves.)
        .filter(|id| !fate_cast::stays_on(instance, *id))
        .collect();
    if !left.is_empty() {
        let mut network = network.lock();
        for actor_id in left {
            instance.cancel_actor_tasks(actor_id);
            network.remove_actor(instance, actor_id);
        }
    }
}

fn prepare_quest_battle_instance(instance: &mut Instance) {
    instance.fates.clear();
    instance.fate_groups.clear();
    instance.fate_cast.clear();
    instance.fates_clearing.clear();
    instance
        .directors
        .retain(|x| x.id.handler_type() != HandlerType::Fate);
    instance.queued_tasks.retain(|x| {
        !matches!(
            x.data,
            QueuedTaskData::EndFate { .. }
                | QueuedTaskData::FateBringOut { .. }
                | QueuedTaskData::FateDefeat { .. }
                | QueuedTaskData::FateEnemiesLeave { .. }
                | QueuedTaskData::FateOwnSideComes { .. }
                | QueuedTaskData::BeginFate { .. }
                | QueuedTaskData::NextFate { .. }
        )
    });
    instance
        .actors
        .retain(|_, actor| !matches!(actor, NetworkedActor::Npc { .. }));
    instance.awaiting_commence = director::waits_for_its_opening(HandlerType::QuestBattle);
}

impl WorldServer {
    /// Ensures an instance exists, and creates one if not found.
    fn ensure_exists_query(
        &mut self,
        game_data: &mut GameData,
        lua: &KawariLua,
        zone_id: u16,
        query: InstanceQuery,
    ) -> &mut Instance {
        // create a new instance if necessary
        if !self
            .instances
            .iter()
            .any(|x| x.zone.id == zone_id && x.query == query)
        {
            self.instances
                .push(Instance::new(zone_id, query, game_data, lua));
            return self.instances.last_mut().unwrap();
        }

        self.instances
            .iter_mut()
            .find(|x| x.zone.id == zone_id && x.query == query)
            .unwrap()
    }

    /// A new instance of a duty for whoever is entering it. Upstream finds one by its query
    /// (`ensure_exists_query`), which puts a second party asking for the same duty with the same settings into the
    /// first party's run; the fork's duties are each party's own, as retail's.
    fn create_instance_for_content(
        &mut self,
        game_data: &mut GameData,
        lua: &KawariLua,
        zone_id: u16,
        content_finder_condition_id: u16,
        content_settings: DutyFinderSetting,
    ) -> &mut Instance {
        self.instances.push(Instance::new(
            zone_id,
            InstanceQuery::InstancedContent {
                content_finder_condition_id,
                content_settings,
            },
            game_data,
            lua,
        ));
        self.instances.last_mut().unwrap()
    }

    /// Safer version of `ensure_exists_query` when you just need to enter an area.
    ///
    /// This checks if the zone is valid - and if not - will force the player to a safe area.
    fn ensure_exists(
        &mut self,
        network: &mut NetworkState,
        game_data: &mut GameData,
        lua: &KawariLua,
        from_actor_id: ObjectId,
        mut zone_id: u16,
        position: &mut Position,
        rotation: &mut f32,
    ) -> &mut Instance {
        let query = game_data
            .determine_default_query(zone_id)
            .unwrap_or_else(|| {
                let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ServerNoticeMessage(
                    ServerNoticeMessage {
                        message: "Moved you to a safe area to prevent a crash!".to_owned(),
                        ..Default::default()
                    },
                ));

                network.send_to_by_actor_id(
                    from_actor_id,
                    FromServer::PacketSegment(ipc, from_actor_id),
                    DestinationNetwork::ZoneClients,
                );

                // If the zone is invalid or any reason, reset back to a known good position and zone ID
                zone_id = 132;
                *position = Default::default();
                *rotation = Default::default();

                InstanceQuery::Public
            });
        self.ensure_exists_query(game_data, lua, zone_id, query)
    }

    /// Finds the instance associated with an actor, or returns None if they are not found.
    fn find_actor_instance(&self, actor_id: ObjectId) -> Option<&Instance> {
        self.instances
            .iter()
            .find(|instance| instance.actors.contains_key(&actor_id))
    }

    /// Finds the instance associated with an actor, or returns None if they are not found.
    fn find_actor_instance_mut(&mut self, actor_id: ObjectId) -> Option<&mut Instance> {
        self.instances
            .iter_mut()
            .find(|instance| instance.actors.contains_key(&actor_id))
    }

    /// Creates a new instance for a quest battle, which is always solo.
    fn create_instance_for_quest_battle(
        &mut self,
        zone_id: u16,
        quest_battle_id: u32,
        game_data: &mut GameData,
        server_lua: &KawariLua,
    ) -> &mut Instance {
        tracing::info!(
            "Creating new instance for quest battle {quest_battle_id} (zone {zone_id})!"
        );

        // The instance needs the server's Lua state (for FATEs, which are then removed), the director gets its own.
        let mut instance = Instance::new(
            zone_id,
            InstanceQuery::UniqueInstance,
            game_data,
            server_lua,
        );
        let lua = KawariLua::new();
        instance.content_id = quest_battle_id as u16;

        prepare_quest_battle_instance(&mut instance);

        // A quest's solo duty that no QuestBattle row answers to is an InstanceContent (Operation Archon's
        // QUESTBATTLE0 is 5060, Cape Westwind: retail's director was 0x800313C4, and it began as a duty does,
        // DutyCommence and no scene 60000; Bob's Chronofoil capture 667a68c5.) It's made here all the same: entered
        // from its quest, alone, with the script's start spot, and won into the quest's next step.
        let quest_battle = game_data.get_quest_battle(quest_battle_id);
        let solo_duty = match quest_battle {
            Some(_) => None,
            None => game_data.quest_content_finder(quest_battle_id, zone_id),
        };
        let id = HandlerId::new(
            if solo_duty.is_some() {
                HandlerType::InstanceContent
            } else {
                HandlerType::QuestBattle
            },
            quest_battle_id as u16,
        );
        let mut director = DirectorData {
            id,
            ..Default::default()
        };
        instance.quest_solo_duty = solo_duty.is_some();

        let info = quest_battle.unwrap_or_default();
        instance.duration = Some(Duration::from_mins(match solo_duty {
            Some(_) => game_data
                .find_content_time_limit(quest_battle_id as u16)
                .unwrap_or_default() as u64,
            None => info.time_limit as u64,
        }));
        director.quest_battle_quest_id = info.quest_id;

        // It's a duty of its own (ContentFinderCondition 349 for Trial by Wind's): the client hears of it in ZoneInit,
        // and the player is synced to its level, as retail did (Bob's Chronofoil capture b23b91ef: a level 14 there;
        // without it, a level 21 fought it at 21, Bob's bundle of 2026-10-27.)
        if let Some(content_finder_condition) =
            solo_duty.or_else(|| game_data.quest_battle_content_finder(quest_battle_id, zone_id))
        {
            instance.content_finder_condition_id = content_finder_condition;
            instance.synced_level = game_data.find_content_synced_level(content_finder_condition);
            instance.synced_item_level =
                game_data.find_content_synced_item_level(content_finder_condition);
        }

        // The QuestBattle's variables (the NPCs it spawns and such) are available to its script, like a quest's.
        for (name, value) in &info.variables {
            if let Err(err) = lua.0.globals().set(name.as_str(), *value) {
                tracing::warn!("Failed to set {name} for quest battle {quest_battle_id}: {err:?}");
            }
        }

        // The shared battle framework (roles, focus, phases, heals: content/lib/Battle.lua) comes first, so the
        // battle's script can describe its fight with it.
        let library = get_config()
            .filesystem
            .locate_script_file("content/lib/Battle.lua");
        if let Ok(file) = std::fs::read(&library)
            && let Err(err) = lua.0.load(file).set_name("@".to_string() + &library).exec()
        {
            tracing::warn!("Syntax error in {library}: {err:?}");
        }

        let file_name = get_config()
            .filesystem
            .locate_script_file(&format!("content/questbattle/{quest_battle_id}.lua"));
        match std::fs::read(&file_name) {
            Ok(file) => {
                if let Err(err) = lua
                    .0
                    .load(file)
                    .set_name("@".to_string() + &file_name)
                    .exec()
                {
                    tracing::warn!(
                        "Syntax error in {file_name}: {err:?} the quest battle won't be scripted!"
                    );
                } else {
                    // Where the player starts, since quest battles don't have an entrance like other content.
                    let start: Option<(Position, f32)> = (|| {
                        let position: mlua::Table = lua.0.globals().get("START_POSITION").ok()?;
                        let rotation: f32 =
                            lua.0.globals().get("START_ROTATION").unwrap_or_default();
                        Some((
                            Position(Vec3A::new(
                                position.get("x").ok()?,
                                position.get("y").ok()?,
                                position.get("z").ok()?,
                            )),
                            rotation,
                        ))
                    })();
                    instance.quest_battle_start = start;
                    // Where a win sends them, when it isn't back where they came from: Lord of the Inferno's sends
                    // them on to Southern Thanalan.
                    let exit: Option<(u16, Position, f32)> = (|| {
                        let exit: mlua::Table = lua.0.globals().get("EXIT_AFTER_WIN").ok()?;
                        Some((
                            exit.get("territory").ok()?,
                            Position(Vec3A::new(
                                exit.get("x").ok()?,
                                exit.get("y").ok()?,
                                exit.get("z").ok()?,
                            )),
                            exit.get("rotation").unwrap_or_default(),
                        ))
                    })();
                    instance.quest_battle_win_exit = exit;

                    director.lua = lua;
                    director.setup();
                }
            }
            Err(err) => {
                tracing::warn!(
                    "Failed to load {file_name}: {err:?} the quest battle won't be scripted!"
                );
            }
        }

        instance.directors.push(director);
        self.instances.push(instance);
        self.instances.last_mut().unwrap()
    }

    fn find_actor_by_name(&self, name: &str) -> ObjectId {
        for instance in &self.instances {
            for (id, actor) in &instance.actors {
                if let Some(spawn) = actor.get_player_spawn()
                    && spawn.common.name == name
                {
                    return *id;
                }
            }
        }

        ObjectId::default()
    }

    /// Removes instances without players in them, which wastes resources.
    ///
    /// An instance whose navmesh is still being generated is kept too, so the result gets loaded. (This used to be the
    /// other way around: an instance with a navmesh generating was removed even with players in it, which left them
    /// stuck on the loading screen at their next zone change.)
    fn cleanup_dead_instances(&mut self) {
        self.instances.retain(|instance| {
            matches!(
                instance.generate_navmesh,
                NavmeshGenerationStep::Started(..)
            ) || instance
                .actors
                .iter()
                .any(|x| matches!(x.1, NetworkedActor::Player { .. }))
        });
    }
}

/// Moving during the last half second of a cast doesn't interrupt it ("slidecasting"), like retail.
const SLIDECAST_WINDOW_MS: u64 = 500;
/// How often the server logic runs, in milliseconds.
pub(crate) const SERVER_TICK_MILLISECONDS: u32 = 500;

/// How often players regenerate HP and MP, and how much MP (retail, from Bob's Chronofoil captures.)
const PLAYER_REGEN_INTERVAL: Duration = Duration::from_secs(3);
const MP_REGEN_IN_COMBAT: u32 = 200;
const MP_REGEN_OUT_OF_COMBAT: u32 = 600;

/// GP a gatherer gets back every tick away from a node: 5, one more each with the Enhanced GP Regeneration traits at
/// 70, 80 and 83 (Trait sheet Values 1/2/3; GatherBuddy Reborn's model. The traits' quests aren't checked.)
fn gp_regen(level: u8) -> u16 {
    match level {
        83.. => 8,
        80.. => 7,
        70.. => 6,
        _ => 5,
    }
}

/// How often queued tasks (finished casts, event actions, despawns...) are checked, in milliseconds. Much finer than
/// the logic tick, so a cast resolves when its cast bar ends rather than up to half a second later.
const TASK_TICK_MILLISECONDS: u32 = 20;

/// The enemies newly on a player's HaterList, each with its number (`ActorControlCategory::EnemyListJoin`): `next`
/// counts on from the player's arrival and goes round after `ENEMY_LIST_JOINS - 1`.
fn enemy_list_joins(
    last: Option<&HaterList>,
    now: &HaterList,
    next: &mut u32,
) -> Vec<(u32, ObjectId)> {
    now.list
        .iter()
        .filter(|hater| {
            !last.is_some_and(|last| last.list.iter().any(|old| old.actor_id == hater.actor_id))
        })
        .map(|hater| {
            let index = *next;
            *next = (*next + 1) % ENEMY_LIST_JOINS;
            (index, hater.actor_id)
        })
        .collect()
}

/// Retail's count of them went 0 to 25 and round again (82 times in the captures.)
const ENEMY_LIST_JOINS: u32 = 26;

/// A player's enmity on an enemy's list as a percentage of the top (floor), as the HaterList shows it.
fn enmity_percent(enemy: &NetworkedActor, player: ObjectId) -> u32 {
    let NetworkedActor::Npc { enmity, .. } = enemy else {
        return 0;
    };
    let top = enmity.values().copied().max().unwrap_or(0);
    let theirs = enmity.get(&player).copied().unwrap_or(0);
    if top == 0 {
        0
    } else {
        (theirs as u64 * 100 / top as u64) as u32
    }
}

/// An enemy's list as the EnmityList shows it: the players on it and the rest of their party (party bots, Duty Support's
/// members: `shown`), highest first, as percentages of the top of them. Not NPCs outside the party fighting beside
/// them: retail's quest battle 61 listed
/// the player alone, at 100, while the boss was on the gladiator ally (Bob's Chronofoil captures, five runs); Kawari
/// listed the allies too (Bob's bundle 20261110-122816).
fn target_enmity_list(enemy: &NetworkedActor, shown: impl Fn(ObjectId) -> bool) -> EnmityList {
    let NetworkedActor::Npc { enmity, .. } = enemy else {
        return EnmityList::default();
    };
    let listed: Vec<(&ObjectId, &u32)> = enmity.iter().filter(|(id, _)| shown(**id)).collect();
    let top = listed.iter().map(|(_, amount)| **amount).max().unwrap_or(0);
    let mut list: Vec<PlayerEnmity> = listed
        .into_iter()
        .map(|(actor_id, amount)| PlayerEnmity {
            actor_id: *actor_id,
            enmity: if top == 0 {
                0
            } else {
                (*amount as u64 * 100 / top as u64) as u32
            },
        })
        .collect();
    list.sort_by(|a, b| {
        b.enmity
            .cmp(&a.enmity)
            .then(a.actor_id.0.cmp(&b.actor_id.0))
    });
    list.truncate(8);
    EnmityList {
        count: list.len() as u32,
        list,
    }
}

/// Status: a revive offered by Raise and the like (see `EffectsBuilder::offer_revive`.)
const STATUS_REVIVE_OFFER: u16 = 148;
/// ClientTrigger 200's choice for accepting a Raise (8 is returning to the starting point.)
const REVIVE_ACCEPT_RAISE: u32 = 5;
/// Weakness and Brink of Death (after a second raise while weakened), 100 s each, and the 5 s status retail gives a
/// raised player (418, gone on their first action.)
const STATUS_WEAKNESS: u16 = 43;
const STATUS_BRINK_OF_DEATH: u16 = 44;
const STATUS_RAISED: u16 = action::STATUS_RAISED;
const WEAKNESS_DURATION: f32 = 100.0;
const RAISED_DURATION: f32 = 5.0;

/// Sends a player back to the duty's starting point, alive with full HP and MP and no Weakness or Brink of Death (as
/// retail): `prepare` (its warp type and look) then the warp to the entrance. A dead player's Return, and everyone after
/// a party wipe (`wipe.rs`).
/// A player walked towards an actor whatever they do (`EffectsBuilder::walk_to_caster`): with `start`, ForcedMoveTowards
/// (speed, the actor) to them, else ForcedMoveEnd; and `pose`, if any, shown on them to everyone near (ActorControl 82,
/// retail's 1132 as Lady Amandine's Beguiling Mist landed and 0 as it ended; what it is isn't known.)
fn walk_to_caster(
    network: &mut NetworkState,
    instance: &Instance,
    player: ObjectId,
    start: Option<(ObjectId, u8)>,
    pose: Option<u32>,
) {
    let data = match start {
        Some((target_id, speed)) => ServerZoneIpcData::ForcedMoveTowards { speed, target_id },
        None => ServerZoneIpcData::ForcedMoveEnd { unk: [0; 8] },
    };
    network.send_to_by_actor_id(
        player,
        FromServer::PacketSegment(ServerZoneIpcSegment::new(data), player),
        DestinationNetwork::ZoneClients,
    );
    if let Some(pose) = pose {
        network.send_ac_in_range_inclusive_instance(
            instance,
            player,
            ActorControlCategory::Unknown {
                category: ACTOR_CONTROL_POSE,
                param1: pose,
                param2: 0,
                param3: 0,
                param4: 0,
                param5: 0,
            },
        );
    }
}

/// ActorControl 82: Lady Amandine's Beguiling Mist put each player it walked in 1132 and back to 0 (Bob's Chronofoil
/// captures of Haukke Manor); Kawari has no name for it.
const ACTOR_CONTROL_POSE: u32 = 82;

/// Someone dead goes back to where they start from: whole again, without the raise they were offered or its weakness.
pub(crate) fn back_to_full(
    network: &Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    actor_id: ObjectId,
) {
    if let Some(actor) = instance.find_actor_mut(actor_id) {
        let common = actor.get_common_spawn_mut();
        common.health_points = common.max_health_points;
        common.resource_points = common.max_resource_points;
        if let Some(effects) = actor.status_effects_mut() {
            effects.remove(STATUS_REVIVE_OFFER);
            effects.remove(STATUS_WEAKNESS);
            effects.remove(STATUS_BRINK_OF_DEATH);
        }
    }
    update_actor_hp_mp(network.clone(), instance, actor_id);
}

fn return_to_start(
    network: &Arc<Mutex<NetworkState>>,
    game_data: &Arc<Mutex<GameData>>,
    instance: &mut Instance,
    actor_id: ObjectId,
    prepare: PrepareZoning,
) {
    back_to_full(network, instance, actor_id);

    let mut network = network.lock();
    let mut game_data = game_data.lock();
    let warp_type = prepare.warp_type;
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::PrepareZoning(prepare));
    network.send_to_by_actor_id(
        actor_id,
        FromServer::PacketSegment(ipc, actor_id),
        DestinationNetwork::ZoneClients,
    );
    // A quest's solo duty has its script's start spot, not an entrance (Cape Westwind.)
    if let Some((position, rotation)) = instance.quest_battle_start {
        do_change_zone(
            &mut network,
            instance,
            false,
            Some(position),
            Some(rotation),
            actor_id,
            &WarpInfo {
                warp_type,
                ..Default::default()
            },
        );
        return;
    }
    change_zone_warp_to_entrance(
        &mut network,
        &mut game_data,
        instance,
        false,
        actor_id,
        &WarpInfo {
            warp_type,
            ..Default::default()
        },
    );
}

/// Brings a dead player back after they accepted a Raise, as retail (Bob's Chronofoil captures, 19 raises): 20 % of
/// their HP and MP, Weakness (or Brink of Death if already weakened) and status 418, through the same warp a revive
/// uses (PrepareZoning with the raise's effect 181, warp type 5) to their raiser (`party_bot::raiser_position`; where
/// they lie if the raiser has gone.)
fn revive_in_place(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    from_id: ClientId,
    actor_id: ObjectId,
) {
    let beside = party_bot::raiser_position(instance, actor_id);
    let Some(actor) = instance.find_actor_mut(actor_id) else {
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
    let position = beside.unwrap_or(common.position);
    common.position = position;
    let rotation = common.rotation;

    let penalty = if weakened {
        STATUS_BRINK_OF_DEATH
    } else {
        STATUS_WEAKNESS
    };
    for (status, duration) in [
        (penalty, WEAKNESS_DURATION),
        (STATUS_RAISED, RAISED_DURATION),
    ] {
        crate::server::effect::gain_effect_instance(
            network.clone(),
            from_id,
            instance,
            actor_id,
            status,
            0,
            duration,
            ObjectId(0xE000_0000),
            true,
        );
    }
    update_actor_hp_mp(network.clone(), instance, actor_id);

    let mut network = network.lock();
    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::PrepareZoning(PrepareZoning {
        territory_type_id: instance.zone.id,
        warp_type: WarpType::Revive,
        vfx_id: 181,
        player_visibility: PlayerVisibility::FadeOut,
        fade_out_length: 3,
        flags: PrepareZoningFlag::UNK2,
        ..Default::default()
    }));
    network.send_to_by_actor_id(
        actor_id,
        FromServer::PacketSegment(ipc, actor_id),
        DestinationNetwork::ZoneClients,
    );
    do_change_zone(
        &mut network,
        instance,
        false,
        Some(position),
        Some(rotation),
        actor_id,
        &WarpInfo {
            warp_type: WarpType::Revive,
            ..Default::default()
        },
    );
}

/// How long natural weather changes fade in, in seconds (retail's WeatherId: 20.0.)
const WEATHER_FADE_SECONDS: f32 = 20.0;

/// A player's time between auto-attacks, in milliseconds: their weapon's delay sped up or slowed by haste (2 s if
/// they have no weapon.)
fn auto_attack_delay_ms(parameters: &crate::zone_connection::BaseParameters) -> i64 {
    let delay = if parameters.weapon_delay_ms == 0 {
        2000
    } else {
        parameters.weapon_delay_ms
    };
    (delay as i64 * parameters.haste.max(1) as i64 / 100).max(500)
}

/// A player goes into battle or leaves it: ActorControl 4 (SetBattle), sent after the HaterList that got its first
/// enemy or lost its last one (retail: with it every time, 1,367 of 1,367 going in and 1,365 of 1,372 out, Bob's
/// Chronofoil captures since 2026-11-03), to the player and to those near. **The client only starts auto-attacking
/// in battle**: since the 2026.11.03 client a weaponskill used before this turned it on none of 198 times (it came on
/// a second or two later, once in battle) and in battle 107 of 121 at once, and without it Bob's client never asked for
/// auto-attack (a Samurai's whole fight on 2026-12-28 without a swing, a Gladiator's on 12-26.)
fn set_player_battle(
    network: &mut NetworkState,
    instance: &Instance,
    actor_id: ObjectId,
    battle: bool,
) {
    network.send_in_range_inclusive_instance(
        actor_id,
        instance,
        FromServer::ActorControl(actor_id, ActorControlCategory::SetBattle { battle }),
        DestinationNetwork::ZoneClients,
    );
}

fn server_logic_tick(
    data: Arc<Mutex<WorldServer>>,
    network: Arc<Mutex<NetworkState>>,
    game_data: Arc<Mutex<GameData>>,
    lua: Arc<Mutex<KawariLua>>,
) {
    let mut actors_to_update_hp_mp = Vec::new();
    // Who's at war with the players' side (auto-attacks only land on them, `action::at_war`.)
    let players_enemies = game_data
        .lock()
        .get_battalion_enemies(action::PLAYER_BATTALION);

    {
        let mut data = data.lock();
        let rested_exp_counter = data.rested_exp_counter;
        let festivals_changed = std::mem::take(&mut data.festivals_changed);
        let party_positions_counter = data.party_positions_counter;

        data.cleanup_dead_instances();
        // Players about the world: their decisions, walks, and showing them where players are.
        world_bots::update(&mut data, &network, &game_data);
        // Chocobo companions: their time, leaving, and following their owner into fights.
        companion::update(&mut data, &network);
        // Familiars: following their masters into fights, up in level, and away.
        familiar::update(&mut data, &network);

        // Send a periodic update to all parties about where their members are in the world.
        // TODO: On retail this is sent once every 5 seconds, so sending this at a slower interval would be more ideal.
        if party_positions_counter == 0 {
            let mut network = network.lock();
            send_party_positions(&mut network);
        }

        for instance in &mut data.instances {
            // A duty whose players have all seen its opening begins.
            director::begin_when_due(&network, &game_data, instance, std::time::Instant::now());
            // Party bots decide what to do before the NPCs move.
            party_bot::update(&network, &game_data, instance);
            // Quest escorts follow, stand and call out before the NPCs move.
            escort::update(&network, &game_data, instance, std::time::Instant::now());
            // A FATE's NPCs go their ways, say their lines and take on what they came for.
            fate_cast::tick(&network, &game_data, instance, std::time::Instant::now());
            // Pets left far behind (a teleport) go back beside their owner before they walk.
            pet::catch_up(&mut network.lock(), instance);
            // Bots choose for coffers' items, and items whose time is up are decided.
            loot::tick(&mut network.lock(), instance);
            // NPCs a knockback threw fly and land.
            action::update_knockbacks(&mut network.lock(), instance, std::time::Instant::now());
            // Whoever of its bots is past the edge of an arena over nothing falls (`director:floor`.)
            brink::update(&network, instance, std::time::Instant::now());
            // Unseen launchers rain their attack on their spots while the party is near (`launcher`.)
            launcher::tick(&network, &game_data, instance);
            let mut haters = HashMap::new();
            npc_behavior::npc_behavior(network.clone(), game_data.clone(), instance, &mut haters);

            let mut actors_now_gimmick_jumping = Vec::new();
            // Who walked over a line on to elsewhere in the zone (`MapGimmick::FakeExit`.)
            let mut actors_to_send_on = Vec::new();
            let mut actors_now_inside_instance_exits = Vec::new();
            let mut actors_now_outside_instance_entrances = Vec::new();
            let mut actors_autoattacking = Vec::new();
            let mut combat_over = Vec::new();
            // NPCs whose spawn went out to someone this tick (`Instance::shown_at`.)
            let mut shown_now = Vec::new();
            let mut combat_begun = Vec::new();
            let mut incapacitation_changes = Vec::new();
            let mut enmity_updates = Vec::new();

            // Player area stuffs
            for (id, actor) in &instance.actors {
                // Only check players
                let NetworkedActor::Player {
                    conditions,
                    executing_gimmick_jump,
                    inside_instance_exit: inside_instance_entrance,
                    autoattack_target,
                    autoattack_timing,
                    parameters,
                    ..
                } = actor
                else {
                    continue;
                };

                // The enmity UI as retail fills it (Bob's Chronofoil captures, 39,248 lists): the HaterList has each
                // enemy that has the player on its list with the player's enmity as a percentage of its top; the
                // EnmityList is the player's target's list (players only, at most 8, highest first, the top at 100.)
                // Sent only when they change (below); they used to go out every half second with everything at 100.
                let hater_list = {
                    let mut list: Vec<Hater> = haters
                        .get(id)
                        .map(|haters| {
                            haters
                                .iter()
                                .map(|enemy| Hater {
                                    actor_id: *enemy,
                                    enmity: instance
                                        .find_actor(*enemy)
                                        .map(|enemy| enmity_percent(enemy, *id))
                                        .unwrap_or(0),
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    // In the order they were last sent, newcomers after: retail's list kept its order as enemies
                    // joined (the capture above), and the enemies here come in no particular order each tick.
                    if let Some((last, _)) = instance.last_enmity_lists.get(id) {
                        let place = |actor: &ObjectId| {
                            last.list
                                .iter()
                                .position(|hater| hater.actor_id == *actor)
                                .unwrap_or(usize::MAX)
                        };
                        list.sort_by_key(|hater| (place(&hater.actor_id), hater.actor_id.0));
                    } else {
                        list.sort_by_key(|hater| hater.actor_id.0);
                    }
                    list.truncate(32);
                    HaterList {
                        count: list.len() as u32,
                        list,
                    }
                };
                let enmity_list = instance
                    .find_actor(actor.get_common_spawn().target_id.object_id)
                    .map(|enemy| {
                        target_enmity_list(enemy, |id| {
                            matches!(instance.find_actor(id), Some(NetworkedActor::Player { .. }))
                                || instance.party_bots.contains_key(&id)
                        })
                    })
                    .unwrap_or_default();
                enmity_updates.push((*id, hater_list, enmity_list));

                // Find the ClientState for this player.
                let mut network = network.lock();

                let Some((handle, state)) = network.get_by_actor_mut(*id) else {
                    continue;
                };

                // TODO: find a better place for this
                if autoattack_target.is_some() {
                    // Schedule any pending auto-attacks: one every weapon delay (`autoattack_timing` counts
                    // milliseconds, see the regeneration loop), on the player's current target when it's in reach
                    // (`auto_attack_target`); otherwise the swing waits, ready, until it is.
                    let should_auto_attack = *autoattack_timing >= auto_attack_delay_ms(parameters);
                    if should_auto_attack
                        && let Some(target) =
                            action::auto_attack_target(instance, *id, &players_enemies)
                    {
                        actors_autoattacking.push((*id, target));
                    }
                }

                // Check for overlapping map ranges
                let overlapping_ranges =
                    instance.zone.get_overlapping_map_ranges(actor.position().0);
                let in_sanctuary = overlapping_ranges.iter().filter(|x| x.sanctuary).count() > 0;

                // We're on the 10 second mark, and you're in a sanctuary...
                if in_sanctuary && rested_exp_counter == 0 {
                    // Update rested EXP! (This means it only has a ten second granularity, but who cares?)
                    let msg = FromServer::IncrementRestedExp;
                    if handle.send(msg).is_err() {
                        // TODO: remove as needed
                        //self.to_remove.push(id);
                    }
                }

                let mut inside_any_instance_entrances = false;

                // Process gimmicks
                if !executing_gimmick_jump {
                    for range in &overlapping_ranges {
                        if let Some(gimmick) = &range.gimmick {
                            match gimmick {
                                MapGimmick::Generic => {
                                    if let Some(director) = &mut instance.directors.first_mut() {
                                        director.on_gimmick_rect(range.instance_id);
                                    }
                                }
                                MapGimmick::Jump {
                                    to_position,
                                    gimmick_jump_type,
                                    sgb_animation_id,
                                    eobj_instance_id,
                                } => {
                                    // Tell the client to execute the gimmick jump
                                    let msg = FromServer::ActorControlSelf(
                                        ActorControlCategory::ExecuteGimmickJump {
                                            landing_position_x: to_position.x,
                                            landing_position_y: to_position.y,
                                            landing_position_z: to_position.z,
                                            gimmick_jump_type: *gimmick_jump_type,
                                            unk1: 0,
                                        },
                                    );
                                    actors_now_gimmick_jumping.push(*id);
                                    if handle.send(msg).is_err() {
                                        // TODO: remove as needed
                                        //self.to_remove.push(id);
                                    }

                                    // Play the corresponding animation for the EObj
                                    if let Some(eobj) = instance.find_object(*eobj_instance_id) {
                                        let msg = FromServer::ActorControl(
                                            eobj,
                                            ActorControlCategory::PlaySharedGroupTimeline {
                                                timeline_id: *sgb_animation_id,
                                            },
                                        );
                                        if handle.send(msg).is_err() {
                                            // TODO: remove as needed
                                            //self.to_remove.push(id);
                                        }
                                    }
                                }
                                // (Once: they're in it still as the screen fades, and sent on from the server's side
                                // already.)
                                MapGimmick::FakeExit {
                                    exit_pop_range_id,
                                    row,
                                    log_message,
                                } => {
                                    if !instance.arriving.contains_key(id) {
                                        actors_to_send_on.push((
                                            *id,
                                            *exit_pop_range_id,
                                            *row,
                                            *log_message,
                                        ));
                                    }
                                }
                            }
                        }
                        if range.entrance {
                            inside_any_instance_entrances = true;
                            if !inside_instance_entrance {
                                let msg =
                                    FromServer::EnteredInstanceEntranceRange(range.instance_id);
                                actors_now_inside_instance_exits.push(*id);
                                if handle.send(msg).is_err() {
                                    // TODO: remove as needed
                                    //self.to_remove.push(id);
                                }
                            }
                        }
                    }
                }

                if !inside_any_instance_entrances {
                    actors_now_outside_instance_entrances.push(*id);
                }

                // Retail's InCombat condition, while any enemy is after them: the client won't Teleport, Return, mount
                // or start talking to NPCs while it's set, and it's what the HP/MP regeneration below waits on.
                let in_combat = haters.get(id).is_some_and(|haters| !haters.is_empty());
                if in_combat != conditions.has_condition(Condition::InCombat) {
                    let _ =
                        handle.send(FromServer::ToggleCondition(Condition::InCombat, in_combat));
                    if in_combat {
                        combat_begun.push(*id);
                    } else {
                        combat_over.push(*id);
                    }
                }

                // A status that stops them (`modifiers::is_incapacitated`: the Navel's Granite Gaol) holds a player as
                // retail held them (Bob's Chronofoil captures 650dbfd8 and 48aaf6fe, gaoled twice): the conditions
                // SufferingStatusAffliction and SufferingStatusAffliction2, which stop the client moving and acting,
                // and untargetable (ActorControl 54) as it comes; all three undone as it goes. Kawari gave the status
                // alone, and the gaoled player walked out of the gaol (Bob's bundle 20261109-195426.)
                let incapacitated = actor
                    .status_effects()
                    .is_some_and(modifiers::is_incapacitated);
                // Keybound Brawler's players keep the first of the two for the whole duty, with its status
                // (`keybound::PLAYER_STATUS`); this took it off them a tick after they came in.
                let keybound = instance.content_finder_condition_id == keybound::DUTY;
                if !keybound
                    && incapacitated
                        != conditions.has_condition(Condition::SufferingStatusAffliction)
                {
                    for condition in [
                        Condition::SufferingStatusAffliction,
                        Condition::SufferingStatusAffliction2,
                    ] {
                        let _ = handle.send(FromServer::ToggleCondition(condition, incapacitated));
                    }
                    incapacitation_changes.push((*id, incapacitated));
                }

                // A status that keeps them where they stand (`modifiers::is_held_in_place`): retail's condition 43
                // while it's on them, which stops the client walking and leaves it its actions.
                let held_in_place = actor
                    .status_effects()
                    .is_some_and(modifiers::is_held_in_place);
                if held_in_place != conditions.has_condition(Condition::SufferingStatusAffliction72)
                {
                    let _ = handle.send(FromServer::ToggleCondition(
                        Condition::SufferingStatusAffliction72,
                        held_in_place,
                    ));
                }

                let is_in_duel_area = overlapping_ranges.iter().filter(|x| x.duel).count() > 0;
                let has_duel_condition = conditions.has_condition(Condition::InDuelingArea);

                if is_in_duel_area != has_duel_condition {
                    // Update conditions
                    {
                        let mut conditions = *conditions;
                        conditions.toggle_condition(Condition::InDuelingArea, is_in_duel_area);

                        let msg = FromServer::Conditions(conditions);
                        if handle.send(msg).is_err() {
                            // TODO: remove as needed
                            //self.to_remove.push(id);
                        }
                    }

                    // Send log message
                    {
                        let log_message = if is_in_duel_area {
                            LogMessageType::DuelsPermittedInCurrentArea as u32
                        } else {
                            LogMessageType::DuelsNotPermittedInCurrentArea as u32
                        };

                        let msg =
                            FromServer::ActorControlSelf(ActorControlCategory::LogMessagePlayer {
                                log_message,
                                param1: 0,
                                param2: 0,
                                param3: 0,
                                param4: 0,
                                param5: 0,
                            });
                        if handle.send(msg).is_err() {
                            // TODO: remove as needed
                            //self.to_remove.push(id);
                        }
                    }
                }

                // World bots come after everyone else, a few a tick, a while after the client came in, and never in the
                // last slots (`world_bots::may_spawn`): the zone's own NPCs load first.
                let now = Instant::now();
                let zoned_in = *state.zoned_in.get_or_insert(now);
                let mut world_bots_walked_in = Vec::new();

                // We want to prioritize actors closest to us!
                let mut actors_by_distance = instance.actors.iter().collect::<Vec<_>>();
                actors_by_distance.sort_by(|a, b| {
                    let a_position = a.1.position();
                    let b_position = b.1.position();

                    let a_distance = Vec3A::distance(actor.position().0, a_position.0);
                    let b_distance = Vec3A::distance(actor.position().0, b_position.0);

                    a_distance.total_cmp(&b_distance)
                });
                let mut aoe_actors_to_evaluate = Vec::new();
                for (other_id, other_actor) in actors_by_distance {
                    // We're always in our own view
                    if *id == *other_id {
                        continue;
                    }

                    // If the actor isn't valid, don't bother spawning yet.
                    if !other_actor.is_valid() {
                        continue;
                    }

                    // If the actor _should_ be in the view of the other.
                    let in_range = actor.in_range_of(other_actor);
                    let has_been_spawned = state.has_spawned(*other_id);

                    // There are four states:
                    // Walked out = (Has been spawned, no longer in range)
                    // Walked in = (Hasn't been spawned, in range)
                    // Still in = (Has been spawned, in range)
                    // Still out = (Hasn't been spawned, not in range)

                    let walked_out = has_been_spawned && !in_range;
                    let walked_in = !has_been_spawned && in_range;
                    let still_in = has_been_spawned && in_range;
                    let still_out = !has_been_spawned && !in_range;

                    if walked_out {
                        if let Some(spawn_index) = state.actor_allocator.free(*other_id) {
                            let msg = FromServer::DeleteActor(*other_id, spawn_index);

                            if handle.send(msg).is_err() {
                                // TODO: remove as needed
                                //self.to_remove.push(id);
                            }
                        } else if let Some(spawn_index) = state.object_allocator.free(*other_id) {
                            let msg = FromServer::DeleteObject(spawn_index);

                            if handle.send(msg).is_err() {
                                // TODO: remove as needed
                                //self.to_remove.push(id);
                            }
                        }
                    } else if walked_in && instance.world_bots.contains(other_id) {
                        world_bots_walked_in.push((*other_id, other_actor));
                    } else if walked_in {
                        // No slot left: the furthest world bot shown gives way.
                        if state.actor_allocator.used() >= MAX_SPAWNED_ACTORS
                            && let Some(furthest) =
                                world_bots::furthest_shown(instance, actor.position().0, |bot| {
                                    state.actor_allocator.contains(bot)
                                })
                            && let Some(spawn_index) = state.actor_allocator.free(furthest)
                        {
                            let _ = handle.send(FromServer::DeleteActor(furthest, spawn_index));
                        }
                        // Spawn this actor
                        if let Some(msg) = NetworkState::spawn_existing_actor_message(
                            state,
                            *other_id,
                            other_actor,
                        ) {
                            if matches!(other_actor, NetworkedActor::Npc { .. }) {
                                shown_now.push(*other_id);
                            }
                            if handle.send(msg).is_err() {
                                // TODO: remove as needed
                                //self.to_remove.push(id);
                            }
                        } else {
                            // Early exit if the client refuses to spawn any more actors
                            continue;
                        }
                    } else if still_in || still_out {
                        // Do nothing
                    } else {
                        unreachable!();
                    }

                    if still_in
                        && let NetworkedActor::Npc { state, .. } = other_actor
                        && *state == NpcState::AoeTest
                    {
                        aoe_actors_to_evaluate.push(*other_id);
                    }
                }

                for (shown, (other_id, other_actor)) in world_bots_walked_in.into_iter().enumerate()
                {
                    if !world_bots::may_spawn(
                        state.actor_allocator.used(),
                        now.duration_since(zoned_in),
                        shown,
                    ) {
                        break;
                    }
                    if let Some(msg) =
                        NetworkState::spawn_existing_actor_message(state, other_id, other_actor)
                    {
                        let _ = handle.send(msg);
                    }
                }

                // Process AoEs (currently only test actors) and a cone at that
                for aoe_actor_id in &aoe_actors_to_evaluate {
                    let Some(aoe_actor) = instance.find_actor(*aoe_actor_id) else {
                        continue;
                    };

                    let our_position = actor.position().0;
                    let their_position = aoe_actor.position().0;
                    let their_rotation = aoe_actor.rotation();

                    let max_cone_distance = 12.0;
                    let max_cone_angle = 60.0;

                    let mut pass =
                        Vec3A::distance(our_position, their_position) < max_cone_distance;

                    let direction_to_target = their_position - our_position;
                    let forward = Vec3A::new(0.0, 0.0, -1.0).rotate_y(their_rotation);
                    let cone_angle =
                        Vec3A::angle_between(forward, direction_to_target).to_degrees();
                    if pass && cone_angle > max_cone_angle {
                        pass = false;
                    }

                    let lockon_id = if pass {
                        136 // green checkmark
                    } else {
                        137 // red cross
                    };

                    let msg = FromServer::ActorControlSelf(ActorControlCategory::ShowLockonVfx {
                        id: lockon_id,
                        target: handle.actor_id,
                    });
                    if handle.send(msg).is_err() {
                        // TODO: remove as needed
                        //self.to_remove.push(id);
                    }
                }
            }

            // Send each player's enmity lists when they've changed (an empty HaterList once as their fight ends.)
            for (id, hater_list, enmity_list) in enmity_updates {
                let last = instance.last_enmity_lists.get(&id);
                let hater_changed = last.is_none_or(|(haters, _)| *haters != hater_list)
                    && !(last.is_none() && hater_list.list.is_empty());
                let enmity_changed = last.is_none_or(|(_, enmity)| *enmity != enmity_list)
                    && !(last.is_none() && enmity_list.list.is_empty());
                let mut network = network.lock();
                // Each enemy that has just put them on its list, before the list that has it (as retail.)
                let mut next = instance.enemies_joined.get(&id).copied().unwrap_or(0);
                for (index, enemy) in
                    enemy_list_joins(last.map(|(haters, _)| haters), &hater_list, &mut next)
                {
                    network.send_to_by_actor_id(
                        id,
                        FromServer::ActorControl(
                            id,
                            ActorControlCategory::EnemyListJoin { index, enemy },
                        ),
                        DestinationNetwork::ZoneClients,
                    );
                }
                instance.enemies_joined.insert(id, next);
                if hater_changed {
                    let ipc =
                        ServerZoneIpcSegment::new(ServerZoneIpcData::HaterList(hater_list.clone()));
                    network.send_to_by_actor_id(
                        id,
                        FromServer::PacketSegment(ipc, id),
                        DestinationNetwork::ZoneClients,
                    );
                }
                if enmity_changed {
                    let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::EnmityList(
                        enmity_list.clone(),
                    ));
                    network.send_to_by_actor_id(
                        id,
                        FromServer::PacketSegment(ipc, id),
                        DestinationNetwork::ZoneClients,
                    );
                }
                instance
                    .last_enmity_lists
                    .insert(id, (hater_list, enmity_list));
            }

            // The party's NPCs too (`Instance::incapacitated_party`): retail's Duty Support members gaoled with the
            // player in the Porta Decumana were sent ActorControl 54 with them, and enemies and the party's bots let
            // them be till the gaol went (Bob's Chronofoil captures 9ba7d981, 6320ae56 and 50e72631.)
            let mut incapacitation_changes = incapacitation_changes;
            incapacitation_changes.extend(party_incapacitation_changes(instance));

            // Retail's ActorControl 54 (SetTargetable) as an incapacitating status comes and goes (above.)
            // (Not with Deep Freeze or a second wind's: `modifiers::stays_targetable`. As it goes, a targetable one
            // is told so again, which changes nothing.)
            for (id, incapacitated) in incapacitation_changes {
                if incapacitated
                    && instance
                        .find_actor(id)
                        .and_then(|actor| actor.status_effects())
                        .is_some_and(modifiers::stays_targetable)
                {
                    continue;
                }
                network.lock().send_ac_in_range_instance(
                    instance,
                    id,
                    ActorControlCategory::SetTargetable {
                        targetable: !incapacitated,
                    },
                );
            }

            let now = Instant::now();
            for id in shown_now {
                instance.shown_at.entry(id).or_insert(now);
            }
            // In and out of battle (ActorControl 4), for them and everyone near, with the first and the last of the
            // HaterList above (`set_player_battle`.)
            for (ids, battle) in [(&combat_begun, true), (&combat_over, false)] {
                for id in ids {
                    set_player_battle(&mut network.lock(), instance, *id, battle);
                }
            }
            // Their fight is over: nobody claims them any more (FirstAttack cleared, see first_attack.rs.)
            for id in combat_over {
                first_attack::clear(&mut network.lock(), instance, id);
            }
            // Jog ends as a fight begins (`effect::jog_ends`.)
            for id in combat_begun {
                effect::jog_ends(network.clone(), instance, id);
            }

            // Process any auto-attacks
            for (actor, target) in &actors_autoattacking {
                let Some(NetworkedActor::Player { spawn, .. }) = instance.find_actor_mut(*actor)
                else {
                    continue;
                };

                let request = ActionRequest {
                    action_id: 7, // TODO: Unsure if this is actually the correct player auto-attack
                    action_type: ActionType::Action,
                    rotation1: spawn.common.rotation,
                    // Retail's auto-attacks name their target with no object type (Bob's Chronofoil captures, all
                    // 663); Kawari's said EObjOrNpc (1).
                    target: ObjectTypeId {
                        object_id: *target,
                        object_type: ObjectTypeKind::None,
                    },
                    ..Default::default()
                };

                instance.insert_task(
                    ClientId::default(),
                    *actor,
                    Duration::from_secs_f32(0.0),
                    QueuedTaskData::CastAction {
                        request: request.clone(),
                        interruptible: false,
                    },
                );
            }

            for (actor, exit_pop_range_id, row, log_message) in &actors_to_send_on {
                zone::send_on(
                    &mut network.lock(),
                    instance,
                    *actor,
                    *exit_pop_range_id,
                    HandlerId::new(HandlerType::GimmickRect, *row as u16),
                    *log_message,
                );
            }

            // Set players as gimmick jumping, as the client does *not* send position updates during it.
            for actor in &actors_now_gimmick_jumping {
                let Some(NetworkedActor::Player {
                    executing_gimmick_jump,
                    ..
                }) = instance.find_actor_mut(*actor)
                else {
                    continue;
                };

                *executing_gimmick_jump = true;
            }

            // TODO: we probably need a better "we just entered this maprect" event instead of this
            for actor in &actors_now_inside_instance_exits {
                let Some(NetworkedActor::Player {
                    inside_instance_exit,
                    ..
                }) = instance.find_actor_mut(*actor)
                else {
                    continue;
                };

                *inside_instance_exit = true;
            }

            for actor in &actors_now_outside_instance_entrances {
                let Some(NetworkedActor::Player {
                    inside_instance_exit,
                    ..
                }) = instance.find_actor_mut(*actor)
                else {
                    continue;
                };

                *inside_instance_exit = false;
            }

            // Job gauges that fill over time (e.g. White Mage Lilies.)
            {
                let mut gauge_updates = Vec::new();
                for (id, actor) in &mut instance.actors {
                    if let NetworkedActor::Player {
                        spawn, job_gauge, ..
                    } = actor
                        && spawn.common.health_points > 0
                    {
                        let lilies = spawn.common.classjob_id == CLASSJOB_WHITE_MAGE
                            && job_gauge.tick_white_mage(
                                SERVER_TICK_MILLISECONDS,
                                haters.contains_key(id),
                                spawn.common.level,
                            );
                        // Life of the Dragon, Polyglot (`JobGauge::tick`.)
                        let timed = job_gauge.tick(
                            SERVER_TICK_MILLISECONDS,
                            spawn.common.classjob_id,
                            spawn.common.level,
                        );
                        if lilies || timed {
                            gauge_updates.push((*id, job_gauge.to_ipc(spawn.common.classjob_id)));
                        }
                    }
                }
                // Party bots' gauges pass with time too (their own, `PartyBot::gauge`.)
                let bot_jobs: Vec<(ObjectId, u8, u8)> = instance
                    .party_bots
                    .keys()
                    .filter_map(|id| {
                        instance.find_actor(*id).map(|actor| {
                            let common = actor.get_common_spawn();
                            (*id, common.classjob_id, common.level)
                        })
                    })
                    .collect();
                for (id, classjob, level) in bot_jobs {
                    if let Some(bot) = instance.party_bots.get_mut(&id) {
                        bot.gauge.tick(SERVER_TICK_MILLISECONDS, classjob, level);
                    }
                }

                if !gauge_updates.is_empty() {
                    let mut network = network.lock();
                    for (id, ipc) in gauge_updates {
                        network.send_to_by_actor_id(
                            id,
                            FromServer::PacketSegment(ipc, id),
                            DestinationNetwork::ZoneClients,
                        );
                    }
                }
            }

            // Damage/healing over time
            periodic_tick(network.clone(), instance);
            // Paralysed actors seizing up.
            paralysis_tick(network.clone(), &game_data, instance);

            // A running duty's time left is re-sent every 300 s, as retail.
            director::resync_duty_clock(&mut network.lock(), instance);

            // Unspoiled, legendary and ephemeral gathering points come and go with the Eorzea time.
            instance.update_timed_gathering_points(&mut network.lock(), timestamp_secs() as u64);

            // Out in the world the weather moves on at each 1400 s boundary, sent with retail's 20 s fade.
            // (And as a festival with a weather of its own comes or goes: Starlight's snow.)
            let weather_window = timestamp_secs() / WEATHER_WINDOW_SECONDS;
            if (weather_window != instance.weather_window || festivals_changed)
                && instance.content_id == 0
                && instance.content_finder_condition_id == 0
            {
                instance.weather_window = weather_window;
                let weather = game_data
                    .lock()
                    .get_weather(instance.zone.id as u32)
                    .unwrap_or_default() as u8;
                if weather != instance.weather_id {
                    instance.weather_id = weather;
                    let ipc =
                        ServerZoneIpcSegment::new(ServerZoneIpcData::WeatherId(WeatherChange {
                            weather_id: weather,
                            fade_length: WEATHER_FADE_SECONDS,
                            ..Default::default()
                        }));
                    let players: Vec<ObjectId> = instance
                        .actors
                        .iter()
                        .filter(|(_, actor)| matches!(actor, NetworkedActor::Player { .. }))
                        .map(|(id, _)| *id)
                        .collect();
                    let mut network = network.lock();
                    for player in players {
                        network.send_to_by_actor_id(
                            player,
                            FromServer::PacketSegment(ipc.clone(), player),
                            DestinationNetwork::ZoneClients,
                        );
                    }
                }
            }

            // Players regenerate on retail's 3 s tick (Bob's Chronofoil captures; every point exact, levels 6 to 90): HP by
            // floor(max / 100) in combat and floor(max / 10) out of it; MP by 200 + floor(150 × (Piety − the level's main
            // stat) / the level's divisor) in combat and 600 out of it. (Retail ticks each actor on its own 3 s phase;
            // here one timer per instance.) It used to run every server tick (500 ms) and not at all in combat, so
            // casters ran dry mid-fight and couldn't cast again until it ended (2026-10-17).
            let now = Instant::now();
            let regen_now = instance.next_regen_tick.is_none_or(|next| now >= next);
            // Idle enemies only regenerate out in the world (in content scripts set their health.)
            let instance_is_open_world = instance.is_open_world();
            if regen_now {
                instance.next_regen_tick = Some(now + PLAYER_REGEN_INTERVAL);
            }
            for (id, actor) in &mut instance.actors {
                if let NetworkedActor::Player {
                    spawn,
                    autoattack_timing,
                    autoattack_target,
                    parameters,
                    job_gauge,
                    ..
                } = actor
                {
                    let in_combat = haters.contains_key(id);
                    // Astral Fire stops MP coming back over time (the Black Mage's job guide, 7.x.)
                    let astral_fire = job_gauge.element() > 0;
                    let is_dead = spawn.common.health_points == 0;

                    // Auto-attacks come every weapon delay × haste / 100, as retail's (Bob's Chronofoil captures:
                    // Paladin 2.27 s for a 2.24 s weapon, Warrior 3.38-3.40 for 3.36, Bob's 2.41 for 2.4); they were
                    // every 2 s for everyone. A swing just made uses up one delay; one that couldn't be made (out of
                    // reach, casting, no enemy targeted) stays ready, so it comes as soon as it can, as retail's do
                    // (0.1 s after stepping back in). While not attacking it's ready at once (the first swing comes
                    // straight away.)
                    let delay = auto_attack_delay_ms(parameters);
                    if autoattack_target.is_some() {
                        if actors_autoattacking.iter().any(|(actor, _)| actor == id) {
                            *autoattack_timing -= delay;
                        }
                        if *autoattack_timing < delay {
                            *autoattack_timing += SERVER_TICK_MILLISECONDS as i64;
                        }
                    } else {
                        *autoattack_timing =
                            (*autoattack_timing + SERVER_TICK_MILLISECONDS as i64).min(delay);
                    }

                    if !regen_now || is_dead {
                        continue;
                    }

                    if in_combat {
                        let mut updated = false;
                        if spawn.common.resource_points < spawn.common.max_resource_points
                            && !astral_fire
                        {
                            // Piety's bonus: 150 per level divisor above the level's main stat (exact for all 17 of
                            // Bob's points, e.g. 46 Piety at 14 → 203, 440 synced to 50 → 304.)
                            let piety_bonus =
                                parameters.piety.saturating_sub(parameters.level_main) * 150
                                    / parameters.level_div.max(1);
                            let amount = (MP_REGEN_IN_COMBAT + piety_bonus) as u16;
                            spawn.common.resource_points = spawn
                                .common
                                .resource_points
                                .saturating_add(amount)
                                .min(spawn.common.max_resource_points);
                            updated = true;
                        }
                        if spawn.common.health_points < spawn.common.max_health_points {
                            spawn.common.health_points = (spawn.common.health_points
                                + spawn.common.max_health_points / 100)
                                .min(spawn.common.max_health_points);
                            updated = true;
                        }
                        if updated {
                            actors_to_update_hp_mp.push(*id);
                        }
                        continue;
                    }

                    let mut updated = false;
                    if spawn.common.health_points != spawn.common.max_health_points {
                        let amount = spawn.common.max_health_points / 10;
                        spawn.common.health_points = u32::clamp(
                            spawn.common.health_points + amount,
                            0,
                            spawn.common.max_health_points,
                        );
                        updated = true;
                    }

                    // CP doesn't come back during a synthesis, nor GP over time at a node (retail; CP fills up
                    // when a synthesis ends instead, `events/crafting.rs`.)
                    let busy = matches!(
                        spawn.common.mode,
                        CharacterMode::Crafting | CharacterMode::Gathering
                    );
                    if spawn.common.resource_points != spawn.common.max_resource_points
                        && !busy
                        && !astral_fire
                    {
                        let amount = if crate::common::is_gatherer(spawn.common.classjob_id) {
                            gp_regen(spawn.common.level)
                        } else {
                            MP_REGEN_OUT_OF_COMBAT as u16
                        };
                        spawn.common.resource_points = u16::clamp(
                            spawn.common.resource_points + amount,
                            0,
                            spawn.common.max_resource_points,
                        );
                        updated = true;
                    }

                    if updated {
                        actors_to_update_hp_mp.push(*id);
                    }
                } else if let NetworkedActor::Npc {
                    spawn,
                    parameters,
                    enmity,
                    state,
                    ..
                } = actor
                    && regen_now
                    && spawn.common.health_points > 0
                    && *state != NpcState::Dead
                    && let Some(bot) = instance.party_bots.get(id)
                {
                    // Party bots regain MP as players do (200 a tick plus Piety's bonus in combat, 600 out of it; none
                    // under Astral Fire, as on retail) and in combat 1 % of their HP; between fights 10 % (a guess:
                    // players' own is floor(max / 10).) Their spells cost MP and nothing gave it back, so a bot spent
                    // its 10000 and went on casting at none (2026-11-10.)
                    let in_combat = *state == NpcState::Hate || !enmity.is_empty();
                    let astral_fire = bot.gauge.element() > 0;
                    let mut updated = false;
                    if spawn.common.resource_points < spawn.common.max_resource_points
                        && !astral_fire
                    {
                        let amount = if in_combat {
                            MP_REGEN_IN_COMBAT
                                + parameters.piety.saturating_sub(parameters.level_main) * 150
                                    / parameters.level_div.max(1)
                        } else {
                            MP_REGEN_OUT_OF_COMBAT
                        };
                        spawn.common.resource_points = spawn
                            .common
                            .resource_points
                            .saturating_add(amount as u16)
                            .min(spawn.common.max_resource_points);
                        updated = true;
                    }
                    if spawn.common.health_points < spawn.common.max_health_points {
                        let share = if in_combat { 100 } else { 10 };
                        spawn.common.health_points = (spawn.common.health_points
                            + spawn.common.max_health_points / share)
                            .min(spawn.common.max_health_points);
                        updated = true;
                    }
                    if updated {
                        actors_to_update_hp_mp.push(*id);
                    }
                } else if let NetworkedActor::Npc {
                    spawn,
                    enmity,
                    state,
                    ..
                } = actor
                    && regen_now
                    && enmity.is_empty()
                    && *state != NpcState::Dead
                    && *state != NpcState::Hate
                    && spawn.common.health_points > 0
                    && spawn.common.health_points < spawn.common.max_health_points
                    && spawn.common.object_kind == ObjectKind::BattleNpc(BattleNpcSubKind::Enemy)
                    && !spawn.common.owner_id.is_valid()
                    && instance_is_open_world
                {
                    // Enemies out of combat (or going home after giving up a chase) get 10 % of their max HP back
                    // every 3 s (Bob's Chronofoil captures, 149 samples.)
                    spawn.common.health_points = (spawn.common.health_points
                        + spawn.common.max_health_points / 10)
                        .min(spawn.common.max_health_points);
                    actors_to_update_hp_mp.push(*id);
                }
            }

            // generate navmesh if necessary
            match &instance.generate_navmesh {
                NavmeshGenerationStep::None => {}
                // Another instance of the zone is already having it made: wait for that one.
                NavmeshGenerationStep::Needed(nvm_path)
                    if !navmesh_generations().insert(nvm_path.clone()) =>
                {
                    instance.generate_navmesh = NavmeshGenerationStep::Started(nvm_path.clone());
                }
                NavmeshGenerationStep::Needed(nvm_path) => {
                    tracing::info!(
                        "Missing navmesh {nvm_path:?}, we are going to generate it in the background now..."
                    );

                    let mut dir = std::env::current_exe().unwrap();
                    dir.pop();
                    dir.push(format!("kawari-navimesh{EXE_SUFFIX}"));

                    // start navimesh generator
                    match Command::new(dir)
                        .arg(instance.zone.id.to_string())
                        .arg(nvm_path)
                        .spawn()
                    {
                        Ok(_) => {
                            instance.generate_navmesh =
                                NavmeshGenerationStep::Started(nvm_path.clone())
                        }
                        Err(err) => {
                            tracing::error!(
                                "Unable to run kawari-navimesh due to the following error: {err}"
                            );
                            navmesh_generations().remove(nvm_path);
                            instance.generate_navmesh = NavmeshGenerationStep::None;
                        }
                    }
                }
                NavmeshGenerationStep::Started(nvm_path) => {
                    // kawari-navimesh writes the collision last, so the navmesh beside it is the new one.
                    let collision_path = crate::collision::path_for(std::path::Path::new(nvm_path));
                    // An older collision file there is the one being replaced: wait for the new one.
                    let barriers = crate::map_effect_barriers::indices(instance.zone.id);
                    if crate::collision::is_current(&collision_path, &barriers)
                        && let Ok(nvm_bytes) = std::fs::read(nvm_path)
                    {
                        if let Some(navmesh) = Navmesh::from_existing(&nvm_bytes) {
                            instance.navmesh = navmesh;

                            tracing::info!("Successfully loaded navimesh from {nvm_path:?}");
                        } else {
                            tracing::warn!(
                                "Failed to read {nvm_path:?}, monsters will not function correctly!"
                            );
                        }
                        instance.collision = crate::collision::Collision::load_shared(
                            std::path::Path::new(nvm_path),
                            &barriers,
                        );
                        navmesh_generations().remove(nvm_path);
                        instance.generate_navmesh = NavmeshGenerationStep::None;
                        instance.collision_loaded();
                    }
                }
            }

            // Every player down in a duty: the party wipe (`wipe.rs`.)
            wipe::wipe_tick(network.clone(), instance, game_data.clone());
            // Duty Support's second wind at a boss lost to before (`second_wind.rs`.)
            second_wind::tick(&network, instance, Instant::now());

            // Process any director tasks for this instance.
            director_tick(network.clone(), instance, game_data.clone());
            fate_tick(network.clone(), instance, game_data.clone());
            // The Gold Saucer's GATEs: their entrances, screens and set pieces.
            gate::gate_tick(network.clone(), instance, game_data.clone());
            // Keybound Brawler's duty: its waves, enemies and barrier.
            keybound::tick(network.clone(), instance, game_data.clone());
        }
        // An event the owner turned on or off, or whose schedule came or went: everyone is told the festivals
        // (`game_events.rs`; a zone's layers follow at the next zone change.)
        if let Some((ids, phases)) = game_events::changed(get_config().world.active_festivals) {
            tracing::info!("The festivals are now {ids:?} (phases {phases:?})");
            send_festivals(&mut network.lock(), ids, phases);
            data.festivals_changed = true;
        }
        // Ensure the rested EXP counter only happens every 10 seconds.
        data.rested_exp_counter += 1;
        if data.rested_exp_counter == 21 {
            data.rested_exp_counter = 0;
        }

        // Ensure the party positions counter only happens approx. every 5 seconds.
        data.party_positions_counter += 1;
        if data.party_positions_counter == 11 {
            data.party_positions_counter = 0;
        }
    }

    for id in actors_to_update_hp_mp {
        let mut data = data.lock();
        let instance = data.find_actor_instance_mut(id).unwrap();
        update_actor_hp_mp(network.clone(), instance, id);
    }
}

pub async fn server_main_loop(
    game_data: GameData,
    parties: HashMap<u64, Party>,
    linkshells: HashMap<u64, Vec<ObjectId>>,
    database: Arc<Mutex<WorldDatabase>>,
    mut recv: Receiver<ToServer>,
) -> Result<(), std::io::Error> {
    let data = Arc::new(Mutex::new(WorldServer::default()));
    let network = Arc::new(Mutex::new(NetworkState {
        parties,
        linkshells,
        ..Default::default()
    }));
    let game_data = Arc::new(Mutex::new(game_data));
    let lua = Arc::new(Mutex::new(KawariLua::new()));
    // The message loop and the tick each hold the world's turn for a whole step, so they never deadlock over the
    // order they take the locks above in (`world_turn`); the watchdog logs a step that never ends.
    let turn = world_turn::WorldTurn::default();
    turn.watch();

    // Run Init.lua and set up other Lua state
    {
        let mut lua = lua.lock();
        if let Err(err) = lua.init(game_data.clone(), database.clone()) {
            tracing::warn!("Failed to load Init.lua: {:?}", err);
        }
    }

    {
        let data = data.clone();
        let network = network.clone();
        let game_data = game_data.clone();
        let lua = lua.clone();
        let turn = turn.clone();
        tokio::task::spawn(async move {
            // Queued tasks run every TASK_TICK_MILLISECONDS, the general logic every SERVER_TICK_MILLISECONDS. Be careful
            // when changing the latter, as the rested EXP may become whacky.
            let mut interval =
                tokio::time::interval(Duration::from_millis(TASK_TICK_MILLISECONDS as u64));
            interval.tick().await;
            let ticks_per_logic_tick = SERVER_TICK_MILLISECONDS / TASK_TICK_MILLISECONDS;
            let mut ticks_until_logic = ticks_per_logic_tick;
            let ticks_per_director_timer =
                director::DIRECTOR_TIMER_MILLISECONDS / TASK_TICK_MILLISECONDS;
            let mut ticks_until_director_timer = ticks_per_director_timer;
            // One tick. A panic in it ends that tick, not the server (`contain::step`): the loop below runs the next.
            let mut tick = || {
                // Held for the whole tick: the logic and the queued tasks (nothing in them awaits.)
                let _turn = turn.take(world_turn::Step::Tick);

                // Execute general server logic
                ticks_until_logic -= 1;
                if ticks_until_logic == 0 {
                    ticks_until_logic = ticks_per_logic_tick;
                    server_logic_tick(
                        data.clone(),
                        network.clone(),
                        game_data.clone(),
                        lua.clone(),
                    );
                }

                // The directors' timers (`director_timer_tick`.)
                ticks_until_director_timer -= 1;
                if ticks_until_director_timer == 0 {
                    ticks_until_director_timer = ticks_per_director_timer;
                    let mut data = data.lock();
                    for instance in data.instances.iter_mut() {
                        director::director_timer_tick(network.clone(), instance, game_data.clone());
                        // (On the director's clock, not the half-second tick: `update_appearances`.)
                        director::update_appearances(
                            &mut network.lock(),
                            instance,
                            std::time::Instant::now(),
                        );
                    }
                }

                // Execute list of queued tasks
                {
                    let mut tasks_to_execute = Vec::new();

                    // Gather list of tasks to execute
                    {
                        let mut data = data.lock();
                        for (i, instance) in data.instances.iter_mut().enumerate() {
                            for task in &instance
                                .queued_tasks
                                .extract_if(.., |x| x.point <= Instant::now())
                                .collect::<Vec<_>>()
                            {
                                tasks_to_execute.push((i, task.clone()));
                            }
                        }
                    }

                    for (instance_index, task) in &tasks_to_execute {
                        // A player's cast landing: their Casting condition off first, as retail (`set_casting`.)
                        let player_cast =
                            action::ends_a_cast(&task.data)
                                && data.lock().instances.get(*instance_index).is_some_and(
                                    |instance| {
                                        matches!(
                                            instance.find_actor(task.from_actor_id),
                                            Some(NetworkedActor::Player { .. })
                                        )
                                    },
                                );
                        if player_cast {
                            action::set_casting(&mut network.lock(), task.from_actor_id, false);
                        }
                        match &task.data {
                            QueuedTaskData::EventItemOnGround {
                                request,
                                position,
                                landed_on,
                            } => {
                                event_item_on_ground_landed(
                                    network.clone(),
                                    data.clone(),
                                    game_data.clone(),
                                    task.from_id,
                                    task.from_actor_id,
                                    request,
                                    *position,
                                    *landed_on,
                                );
                            }
                            QueuedTaskData::CastAction { request, .. }
                                if request.action_type == ActionType::EventItem =>
                            {
                                use_event_item(
                                    network.clone(),
                                    data.clone(),
                                    game_data.clone(),
                                    task.from_id,
                                    task.from_actor_id,
                                    request,
                                );
                            }
                            QueuedTaskData::CastAction { request, .. }
                                if data.lock().instances.get(*instance_index).is_some_and(
                                    |instance| {
                                        targets_event_object(instance, task.from_actor_id, request)
                                    },
                                ) =>
                            {
                                use_action_on_event_object(
                                    network.clone(),
                                    data.clone(),
                                    game_data.clone(),
                                    task.from_id,
                                    task.from_actor_id,
                                    request,
                                );
                            }
                            QueuedTaskData::CastAction { request, .. }
                                if use_action_among_event_npcs(
                                    network.clone(),
                                    data.clone(),
                                    game_data.clone(),
                                    task.from_id,
                                    task.from_actor_id,
                                    request,
                                ) => {}
                            QueuedTaskData::CastAction { request, .. } => {
                                execute_action(
                                    network.clone(),
                                    data.clone(),
                                    game_data.clone(),
                                    lua.clone(),
                                    task.from_id,
                                    task.from_actor_id,
                                    request.clone(),
                                );
                            }
                            QueuedTaskData::ActionOnEventObjects { action, targets } => {
                                network.lock().send_to(
                                    task.from_id,
                                    FromServer::ActionOnEventObject(*action, targets.clone()),
                                    DestinationNetwork::ZoneClients,
                                );
                            }
                            QueuedTaskData::NpcBegins { request, cast_time } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index)
                                    && instance.find_actor(task.from_actor_id).is_some_and(
                                        |actor| {
                                            // (Unless it was stopped, or felled, in the meantime.)
                                            actor.get_common_spawn().health_points > 0
                                                && matches!(actor, NetworkedActor::Npc { cast: Some(cast), .. }
                                                    if cast.action_id == request.action_id)
                                        },
                                    )
                                {
                                    npc_behavior::begin_action(
                                        &network,
                                        &game_data,
                                        instance,
                                        task.from_actor_id,
                                        request.clone(),
                                        *cast_time,
                                        0.0,
                                    );
                                }
                            }
                            QueuedTaskData::NpcActs { action, target } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index)
                                    && instance.find_actor(task.from_actor_id).is_some_and(
                                        |actor| actor.get_common_spawn().health_points > 0,
                                    )
                                {
                                    npc_behavior::npc_use_action(
                                        &network,
                                        &game_data,
                                        instance,
                                        task.from_actor_id,
                                        *action,
                                        *target,
                                    );
                                }
                            }
                            QueuedTaskData::LoseStatusEffect {
                                effect_id,
                                effect_param,
                                effect_source_actor_id,
                            } => {
                                // Sprint running out leaves Jog, sent before Sprint's loss as retail's.
                                if *effect_id == effect::STATUS_SPRINT
                                    && let Some(instance) =
                                        data.lock().instances.get_mut(*instance_index)
                                {
                                    effect::sprint_ran_out(
                                        network.clone(),
                                        instance,
                                        task.from_actor_id,
                                    );
                                }
                                remove_effect(
                                    network.clone(),
                                    data.clone(),
                                    lua.clone(),
                                    task.from_id,
                                    task.from_actor_id,
                                    *effect_id,
                                    *effect_param,
                                    *effect_source_actor_id,
                                );
                            }
                            QueuedTaskData::Captured { actor_id, quietly } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index) {
                                    actor::capture_battle_npc(
                                        &network, instance, *actor_id, *quietly,
                                    );
                                }
                            }
                            QueuedTaskData::DeadFadeOut {
                                actor_id,
                                respawn_layout_id,
                            } => {
                                let mut network = network.lock();

                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index) {
                                    network.send_ac_in_range_instance(
                                        instance,
                                        *actor_id,
                                        ActorControlCategory::DeadFadeOut,
                                    );

                                    instance.insert_task(
                                        ClientId::default(),
                                        ObjectId::default(),
                                        DEAD_DESPAWN_TIME,
                                        QueuedTaskData::DeadDespawn {
                                            actor_id: *actor_id,
                                            respawn_layout_id: *respawn_layout_id,
                                        },
                                    );
                                } else {
                                    tracing::warn!(
                                        "Could not find instance to dead fade out {actor_id}?!"
                                    );
                                }
                            }
                            QueuedTaskData::LeapTo { target, short_of } => {
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                {
                                    let mut network = network.lock();
                                    npc_behavior::leap_to(
                                        &mut network,
                                        instance,
                                        task.from_actor_id,
                                        *target,
                                        *short_of,
                                    );
                                }
                            }
                            QueuedTaskData::FinishDying => {
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                    && instance.dying.contains(&task.from_actor_id)
                                {
                                    kill_actor(network.clone(), instance, task.from_actor_id);
                                }
                            }
                            QueuedTaskData::SendDefeated { actor_id, killer } => {
                                let mut network = network.lock();
                                let mut data = data.lock();
                                if let Some(instance) = data.find_actor_instance_mut(*actor_id) {
                                    network.send_ac_in_range_inclusive_instance(
                                        instance,
                                        *actor_id,
                                        ActorControlCategory::Defeated {
                                            id1: *killer,
                                            id2: *killer,
                                        },
                                    );
                                }
                            }
                            QueuedTaskData::DeadDespawn {
                                actor_id,
                                respawn_layout_id,
                            } => {
                                // despawn
                                let mut data = data.lock();
                                if let Some(instance) = data.find_actor_instance_mut(*actor_id) {
                                    let respawn_time = instance
                                        .find_actor(*actor_id)
                                        .map(|actor| {
                                            mob_respawn_time(actor.get_common_spawn().level)
                                        })
                                        .unwrap_or(MOB_RESPAWN_TIME);
                                    let mut network = network.lock();
                                    network.remove_actor(instance, *actor_id);

                                    if let Some(layout_id) = respawn_layout_id {
                                        instance.insert_task(
                                            ClientId::default(),
                                            ObjectId::default(),
                                            respawn_time,
                                            QueuedTaskData::RespawnMob {
                                                layout_id: *layout_id,
                                            },
                                        );
                                    }
                                }
                            }
                            QueuedTaskData::CastEventAction { target, id } => {
                                // The bar ends as a quest's does (`FromServer::QuestEventActionCast`): retail's
                                // ActorControlTarget EventAction [0, id] on the object, In the Eyes of Gods and Men's
                                // rosary (Bob's Chronofoil captures 130088ec, 3c56e09f and 21f967d2), to everyone near
                                // as its beginning (`LuaDirectorTask::BeginEventAction`.)
                                let mut data = data.lock();
                                if let Some(instance) = data.find_actor_instance(task.from_actor_id)
                                {
                                    // (The network's lock after the data's, as the rest of this loop takes them.)
                                    let mut network = network.lock();
                                    network.send_in_range_inclusive_instance(
                                        task.from_actor_id,
                                        instance,
                                        FromServer::ActorControlTarget(
                                            task.from_actor_id,
                                            ObjectTypeId {
                                                object_id: *target,
                                                object_type: ObjectTypeKind::None,
                                            },
                                            ActorControlCategory::EventAction { unk1: 0, id: *id },
                                        ),
                                        DestinationNetwork::ZoneClients,
                                    );
                                }
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                {
                                    instance.event_action_ended(task.from_actor_id, *target);
                                }
                            }
                            QueuedTaskData::QuestEventAction { .. } => {
                                let mut network = network.lock();
                                network.send_to(
                                    task.from_id,
                                    FromServer::QuestEventActionCast,
                                    DestinationNetwork::ZoneClients,
                                );
                            }
                            QueuedTaskData::FishBite => {
                                let mut network = network.lock();
                                network.send_to(
                                    task.from_id,
                                    FromServer::FishBite,
                                    DestinationNetwork::ZoneClients,
                                );
                            }
                            QueuedTaskData::WalkToCaster {
                                towards,
                                speed,
                                pose,
                            } => {
                                let data = data.lock();
                                if let Some(instance) = data.find_actor_instance(task.from_actor_id)
                                {
                                    walk_to_caster(
                                        &mut network.lock(),
                                        instance,
                                        task.from_actor_id,
                                        Some((*towards, *speed)),
                                        (*pose != 0).then_some(*pose),
                                    );
                                }
                            }
                            QueuedTaskData::WalkToCasterEnd { pose } => {
                                let data = data.lock();
                                if let Some(instance) = data.find_actor_instance(task.from_actor_id)
                                {
                                    walk_to_caster(
                                        &mut network.lock(),
                                        instance,
                                        task.from_actor_id,
                                        None,
                                        (*pose != 0).then_some(0),
                                    );
                                }
                            }
                            QueuedTaskData::SealBossWall { id, place_name } => {
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                    && let Some(director) = &mut instance.directors.first_mut()
                                {
                                    director.seal_boss_wall(*id, *place_name);
                                }
                            }
                            QueuedTaskData::ActionLanded {
                                layout_id,
                                action_id,
                                players,
                                caster,
                                npcs,
                            } => {
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                    && let Some(director) = &mut instance.directors.first_mut()
                                {
                                    if *players > 0 {
                                        director.on_action_landed(
                                            *layout_id, *action_id, *players, *caster,
                                        );
                                    }
                                    if !npcs.is_empty() {
                                        director.on_action_landed_on_npcs(
                                            *layout_id, *action_id, npcs, *caster,
                                        );
                                    }
                                }
                            }
                            QueuedTaskData::PlayerAction { action_id } => {
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                    && let Some(director) = &mut instance.directors.first_mut()
                                {
                                    director.on_player_action(task.from_actor_id, *action_id);
                                }
                            }
                            QueuedTaskData::ActionEvaded {
                                layout_id,
                                action_id,
                                caster,
                            } => {
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                    && let Some(director) = &mut instance.directors.first_mut()
                                {
                                    director.on_action_evaded(
                                        *layout_id,
                                        *action_id,
                                        *caster,
                                        task.from_actor_id,
                                    );
                                }
                            }
                            QueuedTaskData::PacketSegment { segment } => {
                                let mut network = network.lock();
                                network.send_to(
                                    task.from_id,
                                    FromServer::PacketSegment(segment.clone(), task.from_actor_id),
                                    DestinationNetwork::ZoneClients,
                                );
                            }
                            QueuedTaskData::MountArrives { segment } => {
                                let mut network = network.lock();
                                let data = data.lock();
                                let from = task.from_actor_id;
                                let mounted = |actor: &NetworkedActor| {
                                    actor.get_common_spawn().mode == CharacterMode::Mounted
                                };
                                // Still mounted (it wasn't dismounted, or the actor gone, in the meantime.)
                                if let Some(instance) = data.find_actor_instance(from)
                                    && instance.find_actor(from).is_some_and(mounted)
                                {
                                    network.send_in_range_inclusive_instance(
                                        from,
                                        instance,
                                        FromServer::PacketSegment(segment.clone(), from),
                                        DestinationNetwork::ZoneClients,
                                    );
                                }
                            }
                            QueuedTaskData::OrnamentArrives { id } => {
                                let mut network = network.lock();
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                {
                                    action::ornament_arrives(
                                        &mut network,
                                        instance,
                                        task.from_actor_id,
                                        *id,
                                    );
                                }
                            }
                            QueuedTaskData::FamiliarAppears { came_along } => {
                                let data = data.lock();
                                if let Some(instance) = data.find_actor_instance(task.from_actor_id)
                                {
                                    familiar::appears(
                                        &mut network.lock(),
                                        instance,
                                        task.from_actor_id,
                                        *came_along,
                                    );
                                }
                            }
                            QueuedTaskData::FamiliarLeaves { familiar } => {
                                familiar::leaves_if_its_out(
                                    &mut data.lock(),
                                    &network,
                                    task.from_actor_id,
                                    *familiar,
                                );
                            }
                            QueuedTaskData::InstinctCombo {
                                target,
                                action,
                                leaves,
                            } => {
                                familiar::combo_lands(
                                    &mut data.lock(),
                                    &network,
                                    task.from_id,
                                    task.from_actor_id,
                                    *target,
                                    *action,
                                    *leaves,
                                );
                            }
                            QueuedTaskData::InstinctFades => {
                                familiar::show_instinct(
                                    &mut data.lock(),
                                    &network,
                                    task.from_actor_id,
                                );
                            }
                            QueuedTaskData::DoomFalls { by } => {
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                {
                                    familiar::doom_falls(
                                        &network,
                                        instance,
                                        task.from_actor_id,
                                        *by,
                                    );
                                }
                            }
                            QueuedTaskData::StatusesLand { landing } => {
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                {
                                    landings::land(&network, instance, task.from_actor_id, landing);
                                }
                            }
                            QueuedTaskData::EffectResultLands { segment } => {
                                let mut network = network.lock();
                                let data = data.lock();
                                if let Some(instance) = data.find_actor_instance(task.from_actor_id)
                                {
                                    // The health as it is now, as the hit lands: taken when the action went off, a
                                    // result landing after other hits (half a second on) put back what they'd taken,
                                    // and the next took it off again (Bob's Copperbell Mines bundles of 2026-10-25:
                                    // 169 times in one run, the enemies' bars losing, gaining and losing health.)
                                    let mut segment = segment.clone();
                                    if let ServerZoneIpcData::EffectResultBasic {
                                        target_id,
                                        current_hp,
                                        ..
                                    } = &mut segment.data
                                        && let Some(target) = instance.find_actor(*target_id)
                                    {
                                        *current_hp = target.get_common_spawn().health_points;
                                    }
                                    network.send_in_range_inclusive_instance(
                                        task.from_actor_id,
                                        instance,
                                        FromServer::PacketSegment(segment, task.from_actor_id),
                                        DestinationNetwork::ZoneClients,
                                    );
                                }
                            }
                            QueuedTaskData::WarpToPopRange { zone_id, id } => {
                                let mut data = data.lock();
                                let mut network = network.lock();
                                let mut game_data = game_data.lock();
                                let lua = lua.lock();

                                change_zone_warp_to_pop_range(
                                    &mut data,
                                    &mut network,
                                    &mut game_data,
                                    &lua,
                                    *zone_id,
                                    *id,
                                    task.from_actor_id,
                                    None,
                                    &WarpInfo::default(),
                                );
                            }
                            QueuedTaskData::ResetCombo => {
                                let mut data = data.lock();
                                if let Some(instance) =
                                    data.find_actor_instance_mut(task.from_actor_id)
                                    && let Some(NetworkedActor::Player {
                                        last_combo_action,
                                        combo_sequence,
                                        ..
                                    }) = instance.find_actor_mut(task.from_actor_id)
                                {
                                    *last_combo_action = 0;
                                    *combo_sequence = 0;
                                }
                            }
                            QueuedTaskData::SheatheWeapon => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index)
                                    && let Some(NetworkedActor::Npc { state, .. }) =
                                        instance.find_actor(task.from_actor_id)
                                    && *state != NpcState::Hate
                                    && *state != NpcState::Dead
                                {
                                    let mut network = network.lock();
                                    network.send_ac_in_range_instance(
                                        instance,
                                        task.from_actor_id,
                                        ActorControlCategory::ToggleWeapon {
                                            shown: false,
                                            unk_flag: 1,
                                            unk2: 1,
                                        },
                                    );
                                    network.send_ac_in_range_instance(
                                        instance,
                                        task.from_actor_id,
                                        ActorControlCategory::SetBattle { battle: false },
                                    );
                                }
                            }
                            QueuedTaskData::RespawnMob { layout_id } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index)
                                    && let Some(npc) = instance.zone.get_battle_npc(*layout_id)
                                {
                                    let actor_id = ObjectId(fastrand::u32(..));
                                    let config = get_config();
                                    let mut game_data = game_data.lock();
                                    instance.insert_npc(actor_id, npc, &config, &mut game_data);
                                }
                            }
                            QueuedTaskData::FateState { fate_id, state } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index) {
                                    if *state == kawari::common::FateState::Ending {
                                        fate::tell_taking_part(
                                            &mut network.lock(),
                                            instance,
                                            *fate_id,
                                        );
                                    }
                                    fate::tell_fate_state(
                                        &mut network.lock(),
                                        instance,
                                        *fate_id,
                                        *state,
                                    );
                                }
                            }
                            QueuedTaskData::EndFate { fate_id } => {
                                let mut data = data.lock();
                                // Whether it was completed, and whether it was only waiting for its start NPC.
                                let mut ended = None;
                                let mut rewarded = Vec::new();
                                if let Some(instance) = data.instances.get_mut(*instance_index) {
                                    // A FATE completed before its time has another end waiting (its time limit's):
                                    // that one mustn't end the FATE's next run, or begin a FATE for one that's
                                    // already over.
                                    instance.queued_tasks.retain(|x| {
                                        !matches!(&x.data, QueuedTaskData::EndFate { fate_id: other } if other == fate_id)
                                    });
                                    let participants = instance
                                        .fate_participants
                                        .remove(fate_id)
                                        .unwrap_or_default();
                                    if let Some(fate_instance) =
                                        instance.fates.iter_mut().find(|x| x.fate_id == *fate_id)
                                    {
                                        // Completed (progress 100): everyone who helped gets its rewards.
                                        let completed = fate_instance.progress >= 100;
                                        if completed {
                                            rewarded = participants;
                                        }
                                        let waited = fate_instance.fate_state
                                            == kawari::common::FateState::Preparing;
                                        ended_fate(fate_instance);
                                        unk10_fate(fate_instance);
                                        ended = Some((completed, waited));
                                    }

                                    // Remove the instance
                                    instance.fates.retain(|x| x.fate_id != *fate_id);

                                    // One with a side of its own is over once they are gone (`fate_cast::tick`.)
                                    let own_side = fate_cast::has_own_side(instance, *fate_id);
                                    if ended.is_some() && own_side {
                                        fate_cast::ends(instance, *fate_id, Instant::now());
                                        instance.fates_clearing.insert(*fate_id);
                                    }

                                    match ended {
                                        Some((true, _)) if own_side => {
                                            instance.insert_task(
                                                ClientId::default(),
                                                ObjectId::default(),
                                                fate::OWN_SIDE_LEAVES_AFTER,
                                                QueuedTaskData::FateEnemiesLeave {
                                                    fate_id: *fate_id,
                                                },
                                            );
                                        }
                                        // Its enemies (none stand, if it was they who had to be defeated) go with
                                        // it.
                                        Some((true, _)) => {
                                            remove_fate_enemies(&network, instance, *fate_id);
                                        }
                                        // Out of time: its enemies leave a moment later, and its state goes to 0
                                        // (at once for one nobody began: retail's was 0.1 s after its 10.)
                                        Some((false, waited)) => {
                                            if !own_side {
                                                instance.insert_task(
                                                    ClientId::default(),
                                                    ObjectId::default(),
                                                    if waited {
                                                        fate::UNBEGUN_GONE_AFTER
                                                    } else {
                                                        fate::FAILED_GONE_AFTER
                                                    },
                                                    QueuedTaskData::FateState {
                                                        fate_id: *fate_id,
                                                        state: kawari::common::FateState::Unk0,
                                                    },
                                                );
                                            }
                                            instance.insert_task(
                                                ClientId::default(),
                                                ObjectId::default(),
                                                fate::FAILED_ENEMIES_LEAVE_AFTER,
                                                QueuedTaskData::FateEnemiesLeave {
                                                    fate_id: *fate_id,
                                                },
                                            );
                                        }
                                        None => {}
                                    }
                                }

                                if let Some(instance) = data.instances.get(*instance_index)
                                    && let Some((completed, waited)) = ended
                                {
                                    // Retail's states at a FATE's end: 7 for one completed, 6 then 8 for one out of
                                    // time; its context removed and 10 last (twelve ends in Bob's capture 76e7c0c8.)
                                    // One nobody began has neither (268 of them.)
                                    let states: &[kawari::common::FateState] = if completed {
                                        &[kawari::common::FateState::Ended]
                                    } else if waited {
                                        &[]
                                    } else {
                                        &[
                                            kawari::common::FateState::Unk6,
                                            kawari::common::FateState::Failed,
                                        ]
                                    };
                                    let mut network = network.lock();
                                    for state in states {
                                        fate::tell_fate_state(
                                            &mut network,
                                            instance,
                                            *fate_id,
                                            *state,
                                        );
                                    }
                                    // In retail's order (FATE 555's two ends): the quests of those who took part
                                    // hear of it, whoever synced to it is unsynced, its rewards, and only then its
                                    // context goes and its state 10.
                                    for player in &rewarded {
                                        if instance.find_actor(*player).is_some() {
                                            network.send_to_by_actor_id(
                                                *player,
                                                FromServer::FateCompletedBy(*fate_id),
                                                DestinationNetwork::ZoneClients,
                                            );
                                        }
                                    }
                                    network.send_to_instance(
                                        ObjectId::default(),
                                        instance,
                                        FromServer::FATEComplete(*fate_id),
                                        DestinationNetwork::ZoneClients,
                                    );
                                    for player in rewarded {
                                        // Only those still here.
                                        if instance.find_actor(player).is_none() {
                                            continue;
                                        }
                                        network.send_to_by_actor_id(
                                            player,
                                            FromServer::FateReward(*fate_id),
                                            DestinationNetwork::ZoneClients,
                                        );
                                    }
                                    network.send_to_instance(
                                        ObjectId::default(),
                                        instance,
                                        FromServer::ActorControlSelf(
                                            ActorControlCategory::RemoveFateContext {
                                                fate_id: *fate_id,
                                            },
                                        ),
                                        DestinationNetwork::ZoneClients,
                                    );
                                    fate::tell_fate_state(
                                        &mut network,
                                        instance,
                                        *fate_id,
                                        kawari::common::FateState::Unk10,
                                    );
                                }

                                // Its place is empty until another of its group comes (`fate_schedule`): not for an
                                // end with no FATE to it.
                                if ended.is_some()
                                    && let Some(instance) = data.instances.get_mut(*instance_index)
                                {
                                    fate::leaves_its_place(instance, *fate_id);
                                }
                            }
                            QueuedTaskData::FateBringOut {
                                fate_id,
                                layout_id,
                                base_id,
                            } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index) {
                                    let mut game_data = game_data.lock();
                                    fate::bring_out(
                                        instance,
                                        &mut game_data,
                                        *fate_id,
                                        *layout_id,
                                        *base_id,
                                    );
                                }
                            }
                            QueuedTaskData::FateOwnSideComes {
                                fate_id,
                                group,
                                index,
                            } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index) {
                                    let mut game_data = game_data.lock();
                                    fate_cast::own_side_comes(
                                        instance,
                                        &mut game_data,
                                        *fate_id,
                                        *group,
                                        *index,
                                        Instant::now(),
                                    );
                                }
                            }
                            QueuedTaskData::FateOwnSideFalls { fate_id, layout_id } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index) {
                                    fate_cast::own_side_falls(instance, *fate_id, *layout_id);
                                }
                            }
                            QueuedTaskData::BeginFate { fate_id } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index) {
                                    fate::begin_fate(&mut network.lock(), instance, *fate_id);
                                }
                            }
                            QueuedTaskData::FateDefeat {
                                fate_id,
                                layout_id,
                                base_id,
                            } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index)
                                    && let Some(status) =
                                        fate::horde_defeat(instance, *fate_id, *layout_id, *base_id)
                                {
                                    let mut network = network.lock();
                                    fate::tell_horde_defeat(
                                        &mut network,
                                        instance,
                                        *fate_id,
                                        status,
                                    );
                                }
                            }
                            QueuedTaskData::FateEnemiesLeave { fate_id } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index)
                                    // (Not those of its next run, if it has begun again already.)
                                    && instance.find_fate_by_id_mut(*fate_id).is_none()
                                {
                                    remove_fate_enemies(&network, instance, *fate_id);
                                }
                            }
                            QueuedTaskData::NextFate { group } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index)
                                    && let Some(fate_id) = fate::next_of_group(instance, *group)
                                {
                                    let mut network = network.lock();
                                    let mut game_data = game_data.lock();
                                    let lua = lua.lock();
                                    fate::spawn_fate(
                                        &mut network,
                                        &mut game_data,
                                        &lua,
                                        instance,
                                        fate_id,
                                    );
                                    // (A row it can't begin keeps no place: another comes instead.)
                                    if instance.find_fate_by_id_mut(fate_id).is_none() {
                                        fate::next_fate_comes(instance, *group);
                                    }
                                }
                            }
                            QueuedTaskData::TerminateDirector { handler_id } => {
                                let mut data = data.lock();
                                if let Some(instance) = data.instances.get_mut(*instance_index) {
                                    instance.directors.retain(|x| x.id != *handler_id);

                                    let mut network = network.lock();
                                    network.send_to_instance(
                                        ObjectId::default(),
                                        instance,
                                        FromServer::ActorControlSelf(
                                            ActorControlCategory::TerminateDirector {
                                                handler_id: *handler_id,
                                            },
                                        ),
                                        DestinationNetwork::ZoneClients,
                                    );
                                }
                            }
                        }
                    }
                }
            };
            loop {
                interval.tick().await;
                crate::contain::step("the tick", &mut tick);
            }
        });
    }

    // One message from a connection. A panic handling it drops that message, not the server (`contain::step`); so
    // what was the loop's body is a closure, and what skipped to the next message (`continue`) returns from it.
    let handle_message = |msg: ToServer| {
        // Held while the message is handled (nothing here awaits.)
        let _turn = turn.take(world_turn::Step::Message);
        let mut to_remove = Vec::new();

        let mut handled = handle_chat_messages(
            data.clone(),
            network.clone(),
            game_data.clone(),
            lua.clone(),
            &msg,
        );
        handled |= handle_social_messages(data.clone(), network.clone(), &msg);
        handled |= handle_zone_messages(
            data.clone(),
            network.clone(),
            game_data.clone(),
            lua.clone(),
            database.clone(),
            &msg,
        );
        handled |= handle_action_messages(data.clone(), game_data.clone(), network.clone(), &msg);
        handled |= handle_effect_messages(data.clone(), network.clone(), lua.clone(), &msg);
        handled |= handle_director_messages(data.clone(), network.clone(), game_data.clone(), &msg);
        handled |= handle_party_messages(data.clone(), network.clone(), &msg);
        handled |= handle_linkshell_messages(network.clone(), &msg);
        handled |=
            loot::handle_loot_messages(data.clone(), network.clone(), game_data.clone(), &msg);
        handled |= companion::handle_companion_messages(
            data.clone(),
            network.clone(),
            game_data.clone(),
            &msg,
        );
        handled |=
            familiar::handle_messages(data.clone(), network.clone(), game_data.clone(), &msg);
        handled |= party_bot::handle_bot_party_messages(
            data.clone(),
            network.clone(),
            game_data.clone(),
            lua.clone(),
            &msg,
        );

        if !handled {
            match msg {
                ToServer::NewClient(handle) => {
                    tracing::info!(
                        "New zone client {:?} created with actor {}",
                        handle.id,
                        handle.actor_id
                    );

                    let mut network = network.lock();
                    let mut party_id = None;
                    let handle_id = handle.id;

                    // Refresh the party member's client id, if applicable.
                    'outer: for (id, party) in &mut network.parties {
                        for member in &mut party.members {
                            if member.actor_id == handle.actor_id {
                                member.zone_client_id = handle.id;
                                party_id = Some(*id);
                                break 'outer;
                            }
                        }
                    }

                    network
                        .clients
                        .insert(handle.id, (handle.clone(), ClientState::default()));

                    if let Some(party_id) = party_id {
                        network.send_to(
                            handle_id,
                            FromServer::RejoinPartyAfterDisconnect(party_id),
                            DestinationNetwork::ZoneClients,
                        );
                    }
                }
                ToServer::NewChatClient(handle) => {
                    tracing::info!(
                        "New chat client {:?} created with actor {}",
                        handle.id,
                        handle.actor_id
                    );

                    let mut network = network.lock();

                    // Refresh the party member's client id, if applicable.
                    'outer: for party in &mut network.parties.values_mut() {
                        for member in &mut party.members {
                            if member.actor_id == handle.actor_id {
                                member.chat_client_id = handle.id; // The chat connection doesn't get informed here since it'll happen later.
                                break 'outer;
                            }
                        }
                    }

                    network
                        .chat_clients
                        .insert(handle.id, (handle, ClientState::default()));
                }
                ToServer::ReadySpawnPlayer(
                    from_id,
                    from_actor_id,
                    zone_id,
                    query,
                    position,
                    rotation,
                    city_state_opening,
                ) => {
                    tracing::info!("Player {from_id:?} is spawning into zone {zone_id}....");

                    let mut network = network.lock();
                    let mut data = data.lock();
                    let mut game_data = game_data.lock();
                    let lua = lua.lock();

                    let instance = data.ensure_exists_query(&mut game_data, &lua, zone_id, query);
                    instance.insert_empty_actor(from_actor_id);

                    let exit_position;
                    let exit_rotation;
                    if let Some(city_state) = city_state_opening {
                        // If spawning for the initial opening, we need to spawn them at this pop range *as soon as possible*
                        // The reason being is that this helps loading times and the initial camera rotation.
                        // Doing it in the opening Lua script happens far too late, as EnterTerritoryEvent will only be fired after ZoneInit is sent.
                        if let Some((object, _)) = instance
                            .zone
                            .find_pop_range(determine_initial_pop_range(city_state))
                        {
                            let (_, rotation, translation) =
                                Affine3A::from(object.transform).to_scale_rotation_translation();
                            exit_position = Position(translation.into());
                            exit_rotation = euler_to_direction(rotation.to_euler(EulerRot::XYZ));
                        } else {
                            exit_position = position;
                            exit_rotation = rotation;
                        }
                    } else {
                        exit_position = position;
                        exit_rotation = rotation;
                    }

                    // tell the client to load into the zone
                    let msg = FromServer::ChangeZone(
                        exit_position,
                        exit_rotation,
                        instance.lua_zone(),
                        instance.content_handler_id(),
                    );

                    network.send_to(from_id, msg, DestinationNetwork::ZoneClients);
                }
                ToServer::ActorMoved(
                    actor_id,
                    position,
                    rotation,
                    anim_type,
                    anim_state,
                    jump_state,
                    party_id,
                ) => {
                    let mut data = data.lock();

                    if let Some(instance) = data.find_actor_instance_mut(actor_id) {
                        let mut moved = false;
                        let mut turned = false;
                        let mut is_player = false;
                        if let Some((_, spawn)) = instance
                            .actors
                            .iter_mut()
                            .find(|actor| *actor.0 == actor_id)
                        {
                            is_player = matches!(spawn, NetworkedActor::Player { .. });
                            let common = spawn.get_common_spawn_mut();
                            moved = common.position != position;
                            turned = common.rotation != rotation;
                            common.position = position;
                            common.rotation = rotation;
                        }
                        if is_player {
                            fall::player_moved(
                                &network, instance, actor_id, position, anim_type, anim_state,
                                jump_state,
                            );
                            status_floor::player_moved(&network, instance, actor_id, position);
                            brink::player_moved(&network, instance, actor_id, position);
                        }
                        // Meditate and its kind end (`channel.rs`.)
                        if is_player && (moved || turned) {
                            let mut game_data = game_data.lock();
                            channel::break_off(
                                &network,
                                instance,
                                actor_id,
                                channel::BrokenBy::Moving,
                                |status| game_data.is_held_status(status),
                            );
                        }

                        // Send actor move!
                        {
                            let mut network = network.lock();
                            let msg = FromServer::ActorMove(
                                actor_id, position, rotation, anim_type, anim_state, jump_state,
                                None,
                            );
                            network.send_in_range_instance(
                                actor_id,
                                instance,
                                msg,
                                DestinationNetwork::ZoneClients,
                            );
                        }

                        if moved {
                            // Check if the actor has any in-progress actions, and cancel them if so. Moving in the last
                            // half second of a cast doesn't interrupt it ("slidecasting"), as on retail, where a
                            // player's cast resolves half a second before its bar ends.
                            let slidecast_from =
                                Instant::now() + Duration::from_millis(SLIDECAST_WINDOW_MS);
                            for task in instance.find_tasks(actor_id) {
                                if let QueuedTaskData::CastAction { interruptible, .. } = &task.data
                                    && *interruptible
                                    && task.point > slidecast_from
                                {
                                    instance.cancel_task(network.clone(), &task);
                                }
                            }
                            // Moving breaks off a quest's progress bar too, at any point of it (retail: 37 times,
                            // as late as 8.6 s into Seeing Eye to Winged Eye's 10 s look-out; only turning didn't.)
                            instance.interrupt_event_action(
                                &mut network.lock(),
                                actor_id,
                                EventActionInterruption::Moved,
                            );

                            // If the actor moved, and they're in a party, we need to update our information.
                            if let Some(party_id) = party_id {
                                let mut network = network.lock();
                                update_party_position(
                                    &mut network,
                                    &mut data,
                                    party_id,
                                    actor_id,
                                    position,
                                );
                            }
                        }
                    }
                }
                ToServer::ClientTrigger(from_id, from_actor_id, trigger) => {
                    match &trigger.trigger {
                        ClientTriggerCommand::TeleportQuery {
                            aetheryte_id, unk2, ..
                        } => {
                            let msg =
                                FromServer::ActorControlSelf(ActorControlCategory::TeleportStart {
                                    insufficient_gil: 0,
                                    aetheryte_id: *aetheryte_id,
                                });

                            {
                                let mut network = network.lock();
                                network.send_to(from_id, msg, DestinationNetwork::ZoneClients);
                            }

                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && let Some(actor) = instance.find_actor_mut(from_actor_id)
                            {
                                match actor {
                                    NetworkedActor::Player { teleport_query, .. } => {
                                        teleport_query.aetheryte_id = *aetheryte_id as u16;
                                        teleport_query.unk_flags = *unk2
                                    }
                                    _ => unreachable!(),
                                }
                            }
                        }
                        ClientTriggerCommand::WalkInTriggerFinished { unk1 } => {
                            // This is where we finally release the client after the walk-in trigger.
                            let msg = FromServer::Conditions(Conditions::default());

                            {
                                let mut network = network.lock();
                                network.send_to(from_id, msg, DestinationNetwork::ZoneClients);
                            }
                            // A director that sent them on it hears (`onWalkInFinished`: the Path Infernal's
                            // duty's first quick time event begins there.)
                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && let Some(director) = instance.directors.first_mut()
                            {
                                director.on_walk_in_finished(from_actor_id, *unk1);
                            }
                        }
                        ClientTriggerCommand::SummonMinion { minion_id } => {
                            let msg = FromServer::ActorSummonsMinion(*minion_id);

                            let mut network = network.lock();
                            network.send_to(from_id, msg, DestinationNetwork::ZoneClients);
                        }
                        ClientTriggerCommand::DespawnMinion => {
                            let msg = FromServer::ActorDespawnsMinion;

                            let mut network = network.lock();
                            network.send_to(from_id, msg, DestinationNetwork::ZoneClients);
                        }
                        ClientTriggerCommand::SetTarget {
                            actor_id,
                            actor_type,
                        } => {
                            // For whatever reason these don't match what the server has to send back, so they cannot be directly reused.
                            let actor_type = match *actor_type {
                                0 => ObjectTypeKind::None,
                                1 => ObjectTypeKind::EObjOrNpc,
                                2 => ObjectTypeKind::Minion,
                                _ => {
                                    tracing::warn!(
                                        "SetTarget: Unknown actor target type {}! Defaulting to None!",
                                        *actor_type
                                    );
                                    ObjectTypeKind::None
                                }
                            };

                            let object_type_id = ObjectTypeId {
                                object_id: *actor_id,
                                object_type: actor_type,
                            };

                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && let Some(actor) = instance.find_actor_mut(from_actor_id)
                            {
                                actor.get_common_spawn_mut().target_id = object_type_id;
                            }

                            let msg = FromServer::ActorControlTarget(
                                from_actor_id,
                                object_type_id,
                                ActorControlCategory::SetTarget,
                            );

                            let mut network = network.lock();
                            network.send_in_range(
                                from_actor_id,
                                &data,
                                msg,
                                DestinationNetwork::ZoneClients,
                            );
                        }
                        ClientTriggerCommand::SetSoftTarget => {
                            if let ClientTriggerTarget::Actor(actor) = trigger.target {
                                let msg = FromServer::ActorControlTarget(
                                    from_actor_id,
                                    actor,
                                    ActorControlCategory::SetSoftTarget,
                                );

                                let mut network = network.lock();
                                let data = data.lock();
                                network.send_in_range(
                                    from_actor_id,
                                    &data,
                                    msg,
                                    DestinationNetwork::ZoneClients,
                                );
                            }
                        }
                        ClientTriggerCommand::ChangePose { unk1, pose } => {
                            let msg = FromServer::ActorControl(
                                from_actor_id,
                                ActorControlCategory::Pose {
                                    unk1: *unk1,
                                    pose: *pose,
                                },
                            );

                            let mut network = network.lock();
                            let mut data = data.lock();
                            network.send_in_range(
                                from_actor_id,
                                &data,
                                msg,
                                DestinationNetwork::ZoneClients,
                            );

                            // Update data for respawns
                            {
                                if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                    && let Some(actor) = instance.find_actor_mut(from_actor_id)
                                    && let NetworkedActor::Player { spawn, .. } = actor
                                {
                                    spawn.pose = *pose as u8;
                                }
                            }
                        }
                        ClientTriggerCommand::ReapplyPose { unk1, pose } => {
                            let msg = FromServer::ActorControl(
                                from_actor_id,
                                ActorControlCategory::Pose {
                                    unk1: *unk1,
                                    pose: *pose,
                                },
                            );

                            let mut network = network.lock();
                            let mut data = data.lock();
                            network.send_in_range(
                                from_actor_id,
                                &data,
                                msg,
                                DestinationNetwork::ZoneClients,
                            );

                            // Update data for respawns
                            {
                                if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                    && let Some(actor) = instance.find_actor_mut(from_actor_id)
                                    && let NetworkedActor::Player { spawn, .. } = actor
                                {
                                    spawn.pose = *pose as u8;
                                }
                            }
                        }
                        ClientTriggerCommand::Emote { emote, hide_text } => {
                            if let ClientTriggerTarget::Actor(actor) = trigger.target {
                                let msg = FromServer::ActorControlTarget(
                                    from_actor_id,
                                    actor,
                                    ActorControlCategory::Emote {
                                        emote: *emote,
                                        hide_text: *hide_text,
                                        seat_facing: 0,
                                    },
                                );

                                let mut network = network.lock();
                                let mut data = data.lock();
                                network.send_in_range(
                                    from_actor_id,
                                    &data,
                                    msg,
                                    DestinationNetwork::ZoneClients,
                                );
                                // A quest may be waiting for it (retail's EventStart of type Emote follows the emote.)
                                network.send_to(
                                    from_id,
                                    FromServer::EmotedAt(*emote, actor),
                                    DestinationNetwork::ZoneClients,
                                );

                                // setup persistence if looping
                                let emote_mode;
                                {
                                    let mut game_data = game_data.lock();
                                    emote_mode = game_data.get_emote_mode(*emote);
                                }

                                if let Some(mode) = emote_mode
                                    && let Some(instance) =
                                        data.find_actor_instance_mut(from_actor_id)
                                {
                                    set_character_mode(
                                        instance,
                                        &mut network,
                                        from_actor_id,
                                        CharacterMode::EmoteLoop,
                                        mode,
                                        true,
                                    );
                                }
                            }
                        }
                        ClientTriggerCommand::ToggleWeapon { shown, unk_flag } => {
                            // Sheathing your weapon also stops auto-attacking, like Sapphire does. The client doesn't
                            // always send its own request to stop, so otherwise the next auto-attack draws it again.
                            if !*shown {
                                let mut data = data.lock();
                                if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                    && let Some(NetworkedActor::Player {
                                        autoattack_target, ..
                                    }) = instance.find_actor_mut(from_actor_id)
                                {
                                    *autoattack_target = None;
                                }
                            }

                            let msg = FromServer::ActorControl(
                                from_actor_id,
                                ActorControlCategory::ToggleWeapon {
                                    shown: *shown,
                                    unk_flag: *unk_flag,
                                    unk2: 0,
                                },
                            );

                            let mut network = network.lock();
                            let data = data.lock();
                            network.send_in_range(
                                from_actor_id,
                                &data,
                                msg,
                                DestinationNetwork::ZoneClients,
                            );
                        }
                        ClientTriggerCommand::ManuallyRemoveEffect {
                            effect_id,
                            source_actor_id,
                            effect_param,
                        } => {
                            // If there is a scheduled task to remove it, cancel it!
                            // This is harmless to keep, but it's better not to clog the queue.
                            {
                                let mut data = data.lock();
                                if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                {
                                    for task in instance.find_tasks(from_actor_id) {
                                        let target_effect_id = *effect_id as u16;
                                        let target_actor_id = *source_actor_id;
                                        // NOTE: I intentionally don't match on effect_param, I don't think that's truly reflective from CT?
                                        if let QueuedTaskData::LoseStatusEffect {
                                            effect_id,
                                            effect_source_actor_id,
                                            ..
                                        } = task.data
                                            && effect_id == target_effect_id
                                            && effect_source_actor_id == target_actor_id
                                        {
                                            instance.cancel_task(network.clone(), &task);
                                        }
                                    }
                                }
                            }

                            remove_effect(
                                network.clone(),
                                data.clone(),
                                lua.clone(),
                                from_id,
                                from_actor_id,
                                *effect_id as u16,
                                *effect_param as u16,
                                *source_actor_id,
                            );
                        }
                        ClientTriggerCommand::SetDistanceRange { range } => {
                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && let Some(actor) = instance.find_actor_mut(from_actor_id)
                            {
                                match actor {
                                    NetworkedActor::Player { distance_range, .. } => {
                                        *distance_range = *range;
                                    }
                                    _ => unreachable!(),
                                }
                            }
                        }
                        ClientTriggerCommand::GimmickJumpLanded { .. } => {
                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && let Some(actor) = instance.find_actor_mut(from_actor_id)
                            {
                                match actor {
                                    NetworkedActor::Player {
                                        executing_gimmick_jump,
                                        ..
                                    } => {
                                        *executing_gimmick_jump = false;
                                    }
                                    _ => unreachable!(),
                                }
                            }
                        }
                        ClientTriggerCommand::SetTitle { title_id } => {
                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && let Some(actor) = instance.find_actor_mut(from_actor_id)
                            {
                                match actor {
                                    NetworkedActor::Player { spawn, .. } => {
                                        spawn.title_id = *title_id as u16;
                                    }
                                    _ => unreachable!(),
                                }
                            }

                            // inform other players
                            let msg = FromServer::ActorControl(
                                from_actor_id,
                                ActorControlCategory::SetTitle {
                                    title_id: *title_id,
                                },
                            );

                            let mut network = network.lock();
                            network.send_in_range(
                                from_actor_id,
                                &data,
                                msg,
                                DestinationNetwork::ZoneClients,
                            );
                        }
                        ClientTriggerCommand::PlaceWaymark { id, pos } => {
                            let mut network = network.lock();
                            let data = data.lock();

                            update_party_waymark(
                                &mut network,
                                &data,
                                from_actor_id,
                                *id,
                                Some(*pos),
                            );
                        }
                        ClientTriggerCommand::ClearWaymark { id } => {
                            let mut network = network.lock();
                            let data = data.lock();

                            update_party_waymark(&mut network, &data, from_actor_id, *id, None);
                        }
                        ClientTriggerCommand::ClearAllWaymarks => {
                            let mut network = network.lock();
                            let data = data.lock();

                            // Clearing all waymarks is equivalent to sending a completely blank preset.
                            update_party_waymarks(
                                &mut network,
                                &data,
                                from_actor_id,
                                WaymarkPreset::default(),
                            );
                        }
                        ClientTriggerCommand::ToggleSign { sign_id, .. } => {
                            let ClientTriggerTarget::Actor(target_actor) = trigger.target else {
                                return;
                            };

                            let mut network = network.lock();
                            let msg = FromServer::TargetSignToggled(
                                *sign_id,
                                from_actor_id,
                                target_actor,
                            );

                            network.send_to_party_or_self(from_actor_id, msg);

                            // If we're in a party, keep track of the actor that was just marked.
                            if let Some(party_id) =
                                get_party_id_from_actor_id(&network, from_actor_id)
                            {
                                let party = network.parties.get_mut(&party_id).unwrap();
                                let sign_id = *sign_id as usize;
                                if sign_id < NUM_TARGET_SIGNS {
                                    party.target_signs[sign_id] = target_actor;
                                } else {
                                    tracing::error!(
                                        "Client tried to assign target sign id {sign_id}, but there are only {NUM_TARGET_SIGNS} currently known. Update the constant if necessary!"
                                    );
                                }
                            }
                        }
                        ClientTriggerCommand::RequestDuel { actor_id } => {
                            let mut network = network.lock();
                            network.send_to_by_actor_id(
                                from_actor_id,
                                FromServer::ActorControlSelf(ActorControlCategory::SetPvPState {
                                    state: 2,
                                }),
                                DestinationNetwork::ZoneClients,
                            );

                            let account_id;
                            {
                                let Some((handle, _)) = network.get_by_actor_mut(from_actor_id)
                                else {
                                    return;
                                };
                                account_id = handle.account_id;
                            }

                            let opponent_content_id;
                            let opponent_object_id;
                            let opponent_name;
                            {
                                let Some((handle, _)) = network.get_by_actor_mut(*actor_id) else {
                                    return;
                                };
                                opponent_content_id = handle.content_id;
                                opponent_object_id = *actor_id;

                                let data = data.lock();
                                let Some(instance) = data.find_actor_instance(*actor_id) else {
                                    return;
                                };

                                let Some(actor) = instance.find_actor(*actor_id) else {
                                    return;
                                };

                                opponent_name = actor.get_common_spawn().name.clone();
                            }

                            let config = get_config();

                            let ipc =
                                ServerZoneIpcSegment::new(ServerZoneIpcData::DuelInformation {
                                    account_id,
                                    opponent_content_id,
                                    opponent_object_id,
                                    world_id: config.world.world_id,
                                    unk1: 7957,
                                    unk2: 1,
                                    opponent_name,
                                });
                            network.send_to_by_actor_id(
                                from_actor_id,
                                FromServer::PacketSegment(ipc, from_actor_id),
                                DestinationNetwork::ZoneClients,
                            );

                            let mut data = data.lock();
                            let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                                return;
                            };

                            // Update our player
                            {
                                let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                                    return;
                                };

                                match actor {
                                    NetworkedActor::Player {
                                        dueling_opponent_id,
                                        ..
                                    } => *dueling_opponent_id = *actor_id,
                                    _ => unreachable!(),
                                };
                            }

                            // Update the opponent
                            {
                                let Some(actor) = instance.find_actor_mut(*actor_id) else {
                                    return;
                                };

                                match actor {
                                    NetworkedActor::Player {
                                        dueling_opponent_id,
                                        ..
                                    } => *dueling_opponent_id = from_actor_id,
                                    _ => unreachable!(),
                                };
                            }
                        }
                        ClientTriggerCommand::RequestDuelResponse { cancel } => {
                            if *cancel {
                                let mut data = data.lock();
                                let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                else {
                                    return;
                                };

                                let other_actor_id;

                                // Update our player
                                {
                                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                                        return;
                                    };

                                    match actor {
                                        NetworkedActor::Player {
                                            dueling_opponent_id,
                                            ..
                                        } => {
                                            other_actor_id = *dueling_opponent_id;
                                            *dueling_opponent_id = ObjectId::default();
                                        }
                                        _ => unreachable!(),
                                    };
                                }

                                // Update the opponent
                                {
                                    let Some(actor) = instance.find_actor_mut(other_actor_id)
                                    else {
                                        return;
                                    };

                                    match actor {
                                        NetworkedActor::Player {
                                            dueling_opponent_id,
                                            ..
                                        } => *dueling_opponent_id = ObjectId::default(),
                                        _ => unreachable!(),
                                    };
                                }
                            } else {
                                // If not cancelling, then we need to send a confirmation to the opponent...
                                let mut network = network.lock();

                                let data = data.lock();
                                let Some(instance) = data.find_actor_instance(from_actor_id) else {
                                    return;
                                };

                                let Some(actor) = instance.find_actor(from_actor_id) else {
                                    return;
                                };

                                let dueling_opponent_id = match actor {
                                    NetworkedActor::Player {
                                        dueling_opponent_id,
                                        ..
                                    } => dueling_opponent_id,
                                    _ => unreachable!(),
                                };

                                let account_id;
                                {
                                    let Some((handle, _)) =
                                        network.get_by_actor_mut(*dueling_opponent_id)
                                    else {
                                        return;
                                    };
                                    account_id = handle.account_id;
                                }

                                let opponent_content_id;
                                let opponent_object_id;
                                let opponent_name;
                                {
                                    let Some((handle, _)) = network.get_by_actor_mut(from_actor_id)
                                    else {
                                        return;
                                    };
                                    opponent_content_id = handle.content_id;
                                    opponent_object_id = from_actor_id;

                                    opponent_name = actor.get_common_spawn().name.clone();
                                }

                                let config = get_config();

                                let ipc =
                                    ServerZoneIpcSegment::new(ServerZoneIpcData::DuelInformation {
                                        account_id,
                                        opponent_content_id,
                                        opponent_object_id,
                                        world_id: config.world.world_id,
                                        unk1: 7957,
                                        unk2: 0,
                                        opponent_name,
                                    });
                                network.send_to_by_actor_id(
                                    *dueling_opponent_id,
                                    FromServer::ActorControlSelf(
                                        ActorControlCategory::SetPvPState { state: 3 },
                                    ),
                                    DestinationNetwork::ZoneClients,
                                );
                                network.send_to_by_actor_id(
                                    *dueling_opponent_id,
                                    FromServer::ActorControlSelf(
                                        ActorControlCategory::SetPvPState { state: 4 },
                                    ),
                                    DestinationNetwork::ZoneClients,
                                );
                                network.send_to_by_actor_id(
                                    *dueling_opponent_id,
                                    FromServer::PacketSegment(ipc, *dueling_opponent_id),
                                    DestinationNetwork::ZoneClients,
                                );
                            }
                        }
                        ClientTriggerCommand::DuelDecision { decline } => {
                            // TODO: what happens if they do decline?
                            if !*decline {
                                let data = data.lock();
                                let Some(instance) = data.find_actor_instance(from_actor_id) else {
                                    return;
                                };

                                let Some(actor) = instance.find_actor(from_actor_id) else {
                                    return;
                                };

                                let dueling_opponent_id = match actor {
                                    NetworkedActor::Player {
                                        dueling_opponent_id,
                                        ..
                                    } => dueling_opponent_id,
                                    _ => unreachable!(),
                                };

                                tracing::info!(
                                    "Duel has begun between {from_actor_id} and {dueling_opponent_id}!"
                                );

                                let mut network = network.lock();
                                // unknown
                                network.send_ac_in_range_inclusive(
                                    &data,
                                    *dueling_opponent_id,
                                    ActorControlCategory::SetPvPState { state: 5 },
                                );
                                network.send_ac_in_range_inclusive(
                                    &data,
                                    from_actor_id,
                                    ActorControlCategory::SetPvPState { state: 5 },
                                );

                                // unknown ver. 2
                                network.send_ac_in_range_inclusive(
                                    &data,
                                    *dueling_opponent_id,
                                    ActorControlCategory::SetPvPState { state: 6 },
                                );
                                network.send_ac_in_range_inclusive(
                                    &data,
                                    from_actor_id,
                                    ActorControlCategory::SetPvPState { state: 6 },
                                );

                                // begin countdown
                                network.send_to_by_actor_id(
                                    *dueling_opponent_id,
                                    FromServer::ActorControlSelf(
                                        ActorControlCategory::StartDuelCountdown {
                                            opponent_id: from_actor_id,
                                        },
                                    ),
                                    DestinationNetwork::ZoneClients,
                                );
                                network.send_to_by_actor_id(
                                    from_actor_id,
                                    FromServer::ActorControlSelf(
                                        ActorControlCategory::StartDuelCountdown {
                                            opponent_id: *dueling_opponent_id,
                                        },
                                    ),
                                    DestinationNetwork::ZoneClients,
                                );

                                // BATTLE
                                network.send_to_by_actor_id(
                                    *dueling_opponent_id,
                                    FromServer::ActorControlSelf(ActorControlCategory::SetBattle {
                                        battle: true,
                                    }),
                                    DestinationNetwork::ZoneClients,
                                );
                                network.send_to_by_actor_id(
                                    from_actor_id,
                                    FromServer::ActorControlSelf(ActorControlCategory::SetBattle {
                                        battle: true,
                                    }),
                                    DestinationNetwork::ZoneClients,
                                );
                            }
                        }
                        ClientTriggerCommand::ResetStrikingDummy { id } => {
                            let mut data = data.lock();
                            let Some(instance) = data.find_actor_instance_mut(*id) else {
                                return;
                            };

                            let Some(actor) = instance.find_actor_mut(*id) else {
                                return;
                            };

                            let NetworkedActor::Npc {
                                state,
                                navmesh_target: current_target,
                                enmity,
                                spawn,
                                ..
                            } = actor
                            else {
                                return;
                            };

                            // Forget everyone who attacked it, otherwise it goes straight back to whoever it hated most.
                            enmity.clear();
                            *state = NpcState::Wander;
                            *current_target = None;
                            spawn.common.target_id = ObjectTypeId::default();

                            // TODO: throw this into a generic de-aggro thing eventually
                            let mut network = network.lock();
                            network.send_ac_in_range(
                                &data,
                                *id,
                                ActorControlCategory::SetBattle { battle: false },
                            );
                        }
                        ClientTriggerCommand::EmoteInterrupted => {
                            let data = data.lock();
                            let mut network = network.lock();
                            network.send_ac_in_range_inclusive(
                                &data,
                                from_actor_id,
                                ActorControlCategory::InterruptEmote,
                            );
                        }
                        ClientTriggerCommand::LoopingEmoteInterrupted => {
                            let mut data = data.lock();
                            let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                                return;
                            };

                            let mut network = network.lock();
                            set_character_mode(
                                instance,
                                &mut network,
                                from_actor_id,
                                CharacterMode::Normal,
                                0,
                                true,
                            );
                        }
                        ClientTriggerCommand::ToggleAutoAttack { on, target, unk3 } => {
                            // Retail answers each with ActorControl 1, to the player alone (6,901 of 6,908 in Bob's
                            // Chronofoil captures since 2026-11-03, 0.06 s after.)
                            network.lock().send_to_by_actor_id(
                                from_actor_id,
                                FromServer::ActorControlSelf(ActorControlCategory::SetAutoAttack {
                                    auto_attack: *on,
                                    unk1: *unk3,
                                }),
                                DestinationNetwork::ZoneClients,
                            );

                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && let Some(actor) = instance.find_actor_mut(from_actor_id)
                            {
                                match actor {
                                    NetworkedActor::Player {
                                        autoattack_target, ..
                                    } => {
                                        if *on {
                                            *autoattack_target = Some(*target);
                                        } else {
                                            *autoattack_target = None;
                                        }
                                    }
                                    _ => unreachable!(),
                                }
                            }
                        }
                        ClientTriggerCommand::StartPreparingFATE { fate_id, .. } => {
                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
                                let mut network = network.lock();
                                start_fate(&mut network, instance, *fate_id);
                            }
                        }
                        ClientTriggerCommand::AcceptRevive { kind } => {
                            let mut data = data.lock();
                            // Accepting a Raise (and one was offered): back up where they lie.
                            if *kind == REVIVE_ACCEPT_RAISE
                                && let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && instance
                                    .find_actor(from_actor_id)
                                    .and_then(|actor| actor.status_effects())
                                    .is_some_and(|effects| {
                                        effects.get(STATUS_REVIVE_OFFER).is_some()
                                    })
                            {
                                revive_in_place(network.clone(), instance, from_id, from_actor_id);
                            } else if let Some(instance) =
                                data.find_actor_instance_mut(from_actor_id)
                            {
                                // Out in the world, home (retail: Bob's Chronofoil capture 4178e9bd, twice from the
                                // Central Shroud to New Gridania, his home point's city.) A duty's rule put him at
                                // a random spot of the zone he fell in (his mark of 2026-12-24.)
                                if instance.is_open_world() {
                                    back_to_full(&network, instance, from_actor_id);
                                    network.lock().send_to(
                                        from_id,
                                        FromServer::ReviveAtHomepoint,
                                        DestinationNetwork::ZoneClients,
                                    );
                                } else {
                                    // Otherwise back to the starting point.
                                    return_to_start(
                                        &network,
                                        &game_data,
                                        instance,
                                        from_actor_id,
                                        PrepareZoning {
                                            territory_type_id: instance.zone.id,
                                            warp_type: WarpType::Resurrection,
                                            vfx_id: 113,
                                            player_visibility: PlayerVisibility::FadeOut,
                                            fade_out_length: 1,
                                            flags: PrepareZoningFlag::UNK2,
                                            ..Default::default()
                                        },
                                    );
                                }
                            }
                        }
                        ClientTriggerCommand::DirectorTrigger {
                            handler_id,
                            trigger,
                        } => {
                            // Keybound Brawler's client asking for its player's lock (`keybound.rs`.)
                            if let kawari::common::DirectorTrigger::Unknown {
                                id,
                                unk1,
                                unk2,
                                unk3,
                            } = trigger
                            {
                                let mut data = data.lock();
                                if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                {
                                    keybound::player_trigger(
                                        &mut network.lock(),
                                        instance,
                                        from_actor_id,
                                        *id,
                                        *unk1,
                                        *unk3,
                                    );
                                    // What the server has no name for is the duty's own script's
                                    // (`onDirectorTrigger`: a quick time event's result.)
                                    if let Some(director) = instance
                                        .directors
                                        .iter_mut()
                                        .find(|director| director.id == *handler_id)
                                    {
                                        director.on_director_trigger(
                                            from_actor_id,
                                            *id,
                                            [*unk1, *unk2, *unk3],
                                        );
                                    }
                                }
                            }
                            handle_director_trigger(
                                network.clone(),
                                game_data.clone(),
                                from_actor_id,
                                *handler_id,
                                trigger,
                            );
                        }
                        ClientTriggerCommand::PetAction { action_id }
                            if *action_id == pet::PET_ACTION_AWAY =>
                        {
                            let mut data = data.lock();
                            if familiar::leaves(&mut data, &network, from_actor_id) {
                                // A familiar's.
                            } else if let Some(instance) =
                                data.find_actor_instance_mut(from_actor_id)
                            {
                                let mut network = network.lock();
                                pet::dismiss(&mut network, instance, from_actor_id);
                            }
                        }
                        ClientTriggerCommand::ReadyForDirectorVars => {
                            send_director_vars(
                                data.clone(),
                                network.clone(),
                                game_data.clone(),
                                from_actor_id,
                            );
                        }
                        // The client has come into a running FATE and asks what it stands at; retail answers
                        // each time (`FateStatus`.) Kawari didn't, and Bob's client showed none of FATE 555's
                        // progress while the server's FateUpdates went from 0 to 40 (his mark of 2026-12-19: "fate
                        // not progressing when killing"; it had asked four times.)
                        ClientTriggerCommand::EnteredRunningFate { fate_id } => {
                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && let Some(fate) = instance.find_fate_by_id_mut(*fate_id)
                            {
                                let status = fate.status();
                                let ipc = ServerZoneIpcSegment::new(fate::status_ipc(
                                    instance, *fate_id, status,
                                ));
                                network.lock().send_to(
                                    from_id,
                                    FromServer::PacketSegment(ipc, from_actor_id),
                                    DestinationNetwork::ZoneClients,
                                );
                            }
                        }
                        // The client asks after a FATE it has been given (`fate::fate_state_answer`.)
                        ClientTriggerCommand::RequestFateState { fate_id } => {
                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id)
                                && let Some(fate) = instance.find_fate_by_id_mut(*fate_id)
                            {
                                let answer = fate::fate_state_answer(fate, from_actor_id);
                                fate::tell_of_fate(&mut network.lock(), from_actor_id, answer);
                            }
                        }
                        // Sent ahead of those; retail sent nothing back.
                        ClientTriggerCommand::RequestFateStates => {}
                        // The player's own side of these is `zone_connection/movement.rs`.
                        ClientTriggerCommand::BeginSwimming => {
                            companion::swimming(
                                &mut data.lock(),
                                &mut network.lock(),
                                from_actor_id,
                            );
                        }
                        ClientTriggerCommand::EndSwimming => {
                            companion::out_of_the_water(&data, &network, &game_data, from_actor_id);
                        }
                        ClientTriggerCommand::PutAwayOrnament
                        | ClientTriggerCommand::PutAwayOrnament2 => {
                            let by = u32::from(
                                trigger.trigger == ClientTriggerCommand::PutAwayOrnament2,
                            );
                            let mut network = network.lock();
                            let mut data = data.lock();
                            if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
                                if let Some(actor) = instance.find_actor_mut(from_actor_id) {
                                    actor.get_common_spawn_mut().ornament_id = 0;
                                }
                                network.send_in_range_inclusive_instance(
                                    from_actor_id,
                                    instance,
                                    FromServer::ActorControl(
                                        from_actor_id,
                                        ActorControlCategory::SetOrnament { id: 0, by },
                                    ),
                                    DestinationNetwork::ZoneClients,
                                );
                            }
                        }
                        // The client asks after each FATE enemy it's shown; retail sent nothing back (84 of them in
                        // capture 76e7c0c8.)
                        ClientTriggerCommand::RequestFateNpc { .. } => {}
                        _ => tracing::warn!("Unknown client trigger {:#?}", trigger),
                    }
                }
                ToServer::Config(_from_id, from_actor_id, config) => {
                    let mut data = data.lock();

                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                        return;
                    };

                    let NetworkedActor::Player { spawn, .. } = actor else {
                        return;
                    };

                    // update their stored state so it's correctly sent on new spawns
                    spawn.common.display_flags = config.display_flag.into();

                    let mut network = network.lock();
                    let msg = FromServer::PacketSegment(
                        ServerZoneIpcSegment::new(ServerZoneIpcData::Config(config.clone())),
                        from_actor_id,
                    );

                    network.send_in_range_inclusive_instance(
                        from_actor_id,
                        instance,
                        msg,
                        DestinationNetwork::ZoneClients,
                    );
                }
                ToServer::Equip(
                    from_actor_id,
                    main_weapon_id,
                    sub_weapon_id,
                    model_ids,
                    second_model_stain_ids,
                ) => {
                    let mut data = data.lock();

                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                        return;
                    };

                    let NetworkedActor::Player { spawn, .. } = actor else {
                        return;
                    };

                    // update their stored state so it's correctly sent on new spawns
                    spawn.common.main_weapon_model = main_weapon_id;
                    spawn.common.sec_weapon_model = sub_weapon_id;
                    spawn.common.models = model_ids;
                    spawn.common.second_model_stain_ids = second_model_stain_ids;

                    // Inform all clients about their new equipped model ids
                    let msg = FromServer::ActorEquip(
                        from_actor_id,
                        main_weapon_id,
                        sub_weapon_id,
                        model_ids,
                        second_model_stain_ids,
                    );

                    let mut network = network.lock();
                    network.send_in_range_inclusive_instance(
                        from_actor_id,
                        instance,
                        msg,
                        DestinationNetwork::ZoneClients,
                    );
                }
                ToServer::Disconnected(from_id, from_actor_id) => {
                    let mut network = network.lock();
                    network.to_remove.push(from_id);

                    // Tell our sibling chat connection that it's time to go too.
                    network.send_to_by_actor_id(
                        from_actor_id,
                        FromServer::ChatDisconnected,
                        DestinationNetwork::ChatClients,
                    );

                    // Remove them from any relevant linkshells.
                    network
                        .linkshells
                        .iter_mut()
                        .for_each(|(_, linkshell)| linkshell.retain(|m| *m != from_actor_id));
                    // Clean up any empty linkshells.
                    network.linkshells.retain(|_, shell| !shell.is_empty());
                }
                ToServer::ActorSummonsMinion(from_actor_id, minion_id) => {
                    let mut network = network.lock();
                    let mut data = data.lock();

                    set_player_minion(&mut data, &mut network, minion_id, from_actor_id);
                }
                ToServer::ActorDespawnsMinion(from_actor_id) => {
                    let mut network = network.lock();
                    let mut data = data.lock();

                    set_player_minion(&mut data, &mut network, 0, from_actor_id);
                }
                ToServer::ChatDisconnected(from_id) => {
                    let mut network = network.lock();
                    network.to_remove_chat.push(from_id);
                }
                ToServer::JoinContent(
                    from_actor_id,
                    content_finder_condition_id,
                    content_settings,
                    duty_support,
                ) => {
                    // For now, just send them to do the zone if they do anything
                    let zone_id;
                    {
                        let mut game_data = game_data.lock();
                        zone_id = game_data.find_zone_for_content(content_finder_condition_id);
                    }

                    let mut actor_ids = Vec::new();

                    // Send all party members to this instanced content
                    let mut network = network.lock();
                    if let Some(party_id) = get_party_id_from_actor_id(&network, from_actor_id) {
                        if let Some(party) = network.parties.get(&party_id) {
                            for member in &party.members {
                                if member.is_valid() && member.is_online() {
                                    actor_ids.push(member.actor_id);
                                }
                            }
                        }
                    } else {
                        actor_ids.push(from_actor_id);
                    }

                    if let Some(zone_id) = zone_id {
                        let mut data = data.lock();

                        for actor_id in &actor_ids {
                            remove_actor_from_instance(&mut data, &mut network, *actor_id);
                        }

                        // then find or create a new instance with the zone id and content finder condition
                        let mut game_data = game_data.lock();
                        let lua = lua.lock();
                        // (Fork: always a new one, `create_instance_for_content`.)
                        let target_instance = data.create_instance_for_content(
                            &mut game_data,
                            &lua,
                            zone_id,
                            content_finder_condition_id,
                            content_settings,
                        );
                        // Alone through the Duty Finder: bots fill the party once they've loaded in; through Duty
                        // Support, the members chosen (party NPCs) and bots for anyone not recorded.
                        if actor_ids.len() == 1 {
                            target_instance.pending_duty_bots.insert(actor_ids[0]);
                            if let Some(members) = duty_support {
                                target_instance
                                    .pending_duty_support
                                    .insert(actor_ids[0], members);
                            }
                        }

                        for actor_id in &actor_ids {
                            target_instance.insert_empty_actor(*actor_id);
                            zone::send_content_prepare_zoning(
                                &mut network,
                                *actor_id,
                                zone_id,
                                true,
                            );

                            change_zone_warp_to_entrance(
                                &mut network,
                                &mut game_data,
                                target_instance,
                                true,
                                *actor_id,
                                &WarpInfo {
                                    warp_type: WarpType::EnterInstanceContent,
                                    player_visibility: PlayerVisibility::Hide,
                                    flags: PrepareZoningFlag::HIDE_TERRITORY_NAME
                                        | PrepareZoningFlag::PRESERVE_COMPANION,
                                    ..Default::default()
                                },
                            );
                        }
                    } else {
                        tracing::warn!("Failed to find zone id for content?!");
                    }
                }
                ToServer::JoinQuestBattle(
                    _from_id,
                    from_actor_id,
                    quest_battle_id,
                    zone_id,
                    echo,
                ) => {
                    let mut data = data.lock();
                    let mut network = network.lock();

                    remove_actor_from_instance(&mut data, &mut network, from_actor_id);

                    let mut game_data = game_data.lock();
                    let lua = lua.lock();
                    let target_instance = data.create_instance_for_quest_battle(
                        zone_id,
                        quest_battle_id,
                        &mut game_data,
                        &lua,
                    );
                    target_instance.insert_empty_actor(from_actor_id);
                    target_instance.quest_battle_echo = echo;
                    zone::send_content_prepare_zoning(&mut network, from_actor_id, zone_id, true);

                    let start = target_instance.quest_battle_start;
                    if start.is_some() {
                        do_change_zone(
                            &mut network,
                            target_instance,
                            true,
                            start.map(|x| x.0),
                            start.map(|x| x.1),
                            from_actor_id,
                            &WarpInfo::default(),
                        );
                    } else {
                        change_zone_warp_to_entrance(
                            &mut network,
                            &mut game_data,
                            target_instance,
                            true,
                            from_actor_id,
                            &WarpInfo::default(),
                        );
                    }
                }
                ToServer::LeaveContent(from_client_id, from_actor_id, mut old_location) => {
                    let mut data = data.lock();
                    // Keybound Brawler's status doesn't leave the duty with its player.
                    if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
                        keybound::status_off(&network, instance, from_actor_id);
                    }
                    let mut network = network.lock();

                    // The bots the Duty Finder added and Duty Support's members stay behind (and go with the
                    // instance), and the party list empties, as retail disbands a Duty Finder party; the bots of the
                    // player's own party go with them (`party_bot::pack_for_travel`) and are listed again there.
                    if let Some(instance) = data.find_actor_instance_mut(from_actor_id) {
                        keybound::player_leaves(&mut network, instance, from_actor_id);
                    }
                    if party_bot::dismiss_duty_members(&mut data, &mut network, from_actor_id) > 0 {
                        network.send_to(
                            from_client_id,
                            FromServer::BotParty(None),
                            DestinationNetwork::ZoneClients,
                        );
                    }

                    // Remove from content
                    remove_actor_from_instance(&mut data, &mut network, from_actor_id);

                    // Find instance of the old zone
                    let instance;
                    {
                        let mut game_data = game_data.lock();
                        let lua = lua.lock();
                        instance = data.ensure_exists(
                            &mut network,
                            &mut game_data,
                            &lua,
                            from_actor_id,
                            old_location.zone_id,
                            &mut old_location.position,
                            &mut old_location.rotation,
                        );
                    }

                    instance.insert_empty_actor(from_actor_id);
                    let left_for = instance.zone.id;
                    zone::send_content_prepare_zoning(&mut network, from_actor_id, left_for, false);

                    let msg = FromServer::ChangeZone(
                        old_location.position,
                        old_location.rotation,
                        instance.lua_zone(),
                        instance.content_handler_id(),
                    );
                    network.send_to(from_client_id, msg, DestinationNetwork::ZoneClients);
                }
                ToServer::UpdateConditions(from_actor_id, new_conditions) => {
                    // update their stored state
                    let mut data = data.lock();

                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                        return;
                    };

                    let NetworkedActor::Player { conditions, .. } = actor else {
                        return;
                    };

                    *conditions = new_conditions;
                }
                ToServer::Kill(from_actor_id) => {
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };
                    kill_actor(network.clone(), instance, from_actor_id)
                }
                ToServer::SetHP(from_actor_id, hp) => {
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                        return;
                    };

                    actor.get_common_spawn_mut().health_points = hp;

                    update_actor_hp_mp(network.clone(), instance, from_actor_id);
                }
                ToServer::SetMP(from_actor_id, mp) => {
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                        return;
                    };

                    actor.get_common_spawn_mut().resource_points = mp;

                    update_actor_hp_mp(network.clone(), instance, from_actor_id);
                }
                ToServer::RestoreResourcePoints(from_actor_id, amount) => {
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };
                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                        return;
                    };
                    let common = actor.get_common_spawn_mut();
                    common.resource_points = common
                        .resource_points
                        .saturating_add(amount)
                        .min(common.max_resource_points);
                    update_actor_hp_mp(network.clone(), instance, from_actor_id);
                }
                ToServer::SpawnQuestBattleNpc(
                    _from_id,
                    from_actor_id,
                    layout_id,
                    quest,
                    trigger,
                ) => {
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    // Only one at a time: searching again while it's still around doesn't bring out another.
                    // (Someone else's, or none to bring out: their connection hears it isn't theirs, or the range it was
                    // brought out by would answer them no more, `LuaPlayer::quest_bnpcs_out`.)
                    let not_theirs = FromServer::QuestEnemyGone(layout_id);
                    if let Some((there, _)) = instance.find_npc(layout_id) {
                        if instance
                            .find_actor(there)
                            .is_none_or(|actor| actor.get_common_spawn().owner_id != from_actor_id)
                        {
                            network.lock().send_to_by_actor_id(
                                from_actor_id,
                                not_theirs,
                                DestinationNetwork::ZoneClients,
                            );
                        }
                        return;
                    }

                    let Some(mut npc) = instance.zone.get_battle_npc(layout_id) else {
                        network.lock().send_to_by_actor_id(
                            from_actor_id,
                            not_theirs,
                            DestinationNetwork::ZoneClients,
                        );
                        tracing::warn!(
                            "A quest tried to spawn battle NPC {layout_id}, but it isn't in this zone's drop-ins!"
                        );
                        return;
                    };
                    // As retail's (Bob's Chronofoil capture b23b91ef, Trial by Earth's): what brought it out, the
                    // quest, and the player as its owner, target and claimant (the client script's
                    // IsBattleNpcTriggerOwner reads these.)
                    let player = ObjectTypeId {
                        object_id: from_actor_id,
                        ..Default::default()
                    };
                    npc.event_npc_instance_id = trigger;
                    npc.common.handler_id = quest;
                    npc.common.owner_id = from_actor_id;
                    npc.common.target_id = player;
                    npc.common.combat_tagger_id = player;

                    let npc_id = ObjectId(fastrand::u32(..));
                    {
                        let config = get_config();
                        let mut game_data = game_data.lock();
                        instance.insert_npc(npc_id, npc, &config, &mut game_data);
                    }
                    // Quest enemies don't come back as regular monsters once defeated.
                    instance.quest_spawned_npcs.insert(npc_id);

                    // It comes out already after the player who brought it out, or after the escort walking with
                    // them (retail's ambushers all went for the escort first, `server/escort.rs`.)
                    let after = escort::of(instance, from_actor_id).unwrap_or(from_actor_id);
                    if let Some(NetworkedActor::Npc { enmity, spawn, .. }) =
                        instance.find_actor_mut(npc_id)
                    {
                        enmity.insert(after, 1);
                        spawn.common.target_id.object_id = after;
                    }
                }
                ToServer::SpawnQuestEscort(
                    _from_id,
                    from_actor_id,
                    layout_id,
                    quest,
                    trigger,
                    lines,
                ) => {
                    let mut network = network.lock();
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };
                    // One at a time (the last one's body, still fading, doesn't count.)
                    if escort::of(instance, from_actor_id).is_some() {
                        return;
                    }
                    let Some(mut npc) = instance.zone.get_battle_npc(layout_id) else {
                        tracing::warn!(
                            "A quest tried to bring out escort {layout_id}, but it isn't in this zone's drop-ins!"
                        );
                        // Its scripts think it's out: it isn't.
                        network.send_to_by_actor_id(
                            from_actor_id,
                            FromServer::QuestEscortGone(layout_id),
                            DestinationNetwork::ZoneClients,
                        );
                        return;
                    };
                    // As a quest's enemy (above), but nobody's target: retail's came with its quest and owner alone.
                    npc.event_npc_instance_id = trigger;
                    npc.common.handler_id = quest;
                    npc.common.owner_id = from_actor_id;

                    let npc_id = ObjectId(fastrand::u32(..));
                    {
                        let config = get_config();
                        let mut game_data = game_data.lock();
                        instance.insert_npc(npc_id, npc, &config, &mut game_data);
                    }
                    instance.quest_spawned_npcs.insert(npc_id);
                    instance.held_npcs.insert(npc_id);
                    instance.escorts.insert(
                        npc_id,
                        escort::Escort::new(
                            from_actor_id,
                            layout_id,
                            lines,
                            std::time::Instant::now(),
                        ),
                    );
                }
                ToServer::DismissQuestEscort(from_actor_id) => {
                    let mut network = network.lock();
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };
                    escort::dismiss(&mut network, instance, from_actor_id, Instant::now());
                }
                ToServer::SpawnRetainer(
                    from_actor_id,
                    retainer_id,
                    spawn,
                    bell_id,
                    player_position,
                ) => {
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };
                    let mut spawn = spawn;
                    // By the bell, a quarter turn round it from the player and facing them, as on retail
                    // (`retainer::spot_by_bell`); at a bell the zone's layout doesn't have, in front of the player.
                    match instance.zone.bell_position(bell_id) {
                        Some(bell) => {
                            let position = crate::retainer::spot_by_bell(bell, player_position);
                            spawn.common.position = position;
                            spawn.common.rotation =
                                crate::retainer::facing(position, player_position);
                        }
                        None => tracing::info!(
                            "Bell {bell_id} isn't in zone {}'s layout: the retainer stands in front of the player",
                            instance.zone.id
                        ),
                    }
                    spawn.common.layout_id = crate::retainer::spawn_layout_id(instance.zone.id);
                    // Everyone nearby sees them, as on retail; the usual spawning takes care of that.
                    let config = get_config();
                    let mut game_data = game_data.lock();
                    instance.insert_npc(retainer_id, *spawn, &config, &mut game_data);
                }
                ToServer::DespawnRetainer(from_actor_id, retainer_id) => {
                    let mut network = network.lock();
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };
                    if instance.find_actor(retainer_id).is_some() {
                        network.remove_actor(instance, retainer_id);
                    }
                }
                ToServer::SetNewStatValues(from_actor_id, level, class_job, new_parameters) => {
                    // Update internal data model
                    {
                        let mut data = data.lock();
                        let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                            return;
                        };

                        let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                            return;
                        };

                        // Job gauges don't carry over between classes, and retail empties them on a level sync too.
                        if (actor.get_common_spawn().classjob_id != class_job
                            || actor.get_common_spawn().level != level)
                            && let NetworkedActor::Player { job_gauge, .. } = actor
                        {
                            job_gauge.reset();
                        }

                        let common = actor.get_common_spawn_mut();
                        common.level = level;
                        common.max_health_points = new_parameters.hp;
                        common.max_resource_points =
                            crate::common::max_resource_points(class_job, &new_parameters);
                        // Syncing down cuts HP and MP to the new maximum (retail kept them as they were when the sync
                        // ended, rather than filling them up.)
                        common.health_points = common.health_points.min(common.max_health_points);
                        common.resource_points =
                            common.resource_points.min(common.max_resource_points);
                        actor.get_common_spawn_mut().classjob_id = class_job;

                        if let NetworkedActor::Player { parameters, .. } = actor {
                            *parameters = new_parameters.clone();
                        }

                        // The only way the game can reliably set these stats is via StatusEffectList (REALLY)
                        send_effects_list(network.clone(), instance, from_actor_id);
                    }
                }
                ToServer::QuestEventAction(from_client_id, from_actor_id, cast_time, id) => {
                    // Finish the cast when the client's progress bar does, unless moving, an enemy's attack or
                    // paralysis interrupts it first (see interrupt_event_action.)
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };
                    instance.insert_task(
                        from_client_id,
                        from_actor_id,
                        Duration::from_secs(cast_time as u64),
                        QueuedTaskData::QuestEventAction { id },
                    );
                }
                ToServer::Fish(from_client_id, from_actor_id) => {
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    instance.insert_task(
                        from_client_id,
                        from_actor_id,
                        Duration::from_secs(2),
                        QueuedTaskData::FishBite,
                    );
                }
                ToServer::ReloadScripts => {
                    let mut lua = lua.lock();
                    if let Err(err) = lua.init(game_data.clone(), database.clone()) {
                        tracing::warn!("Failed to load Init.lua: {:?}", err);
                    }
                }
                // A chocobo porter's ride (`zone_connection/chocobo_taxi.rs`): the Mount to everyone around, as retail's.
                ToServer::ChocoboTaxiMount(from_actor_id, mount) => {
                    let mut network = network.lock();
                    let mut data = data.lock();
                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };
                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                        return;
                    };
                    let common = actor.get_common_spawn_mut();
                    common.current_mount = mount;
                    common.mode = if mount != 0 {
                        CharacterMode::Mounted
                    } else {
                        CharacterMode::Normal
                    };
                    if mount != 0 {
                        let segment = action::mount_segment(mount as u32, Some([0; 14]));
                        network.send_in_range_inclusive_instance(
                            from_actor_id,
                            instance,
                            FromServer::PacketSegment(segment, from_actor_id),
                            DestinationNetwork::ZoneClients,
                        );
                    }
                }
                ToServer::Dismounted(from_actor_id, party_id) => {
                    let mut network = network.lock();
                    let mut data = data.lock();

                    let mut ids_to_dismount = Vec::new();
                    ids_to_dismount.push(from_actor_id);

                    if let Some(party_id) = party_id
                        && let Some(party) = network.parties.get_mut(&party_id)
                    {
                        for member in &mut party.members {
                            // If the dismounting player is this member's driver, this member needs to be dismounted too.
                            if member.pillion_driver_id == from_actor_id {
                                ids_to_dismount.push(member.actor_id);
                            }
                            // If this member is dismounting manually while riding pillion, there is no longer a driver for them.
                            if member.actor_id == from_actor_id
                                && member.pillion_driver_id != ObjectId::default()
                            {
                                member.pillion_driver_id = ObjectId::default();
                            }
                        }
                    }

                    for id in ids_to_dismount {
                        let Some(instance) = data.find_actor_instance_mut(id) else {
                            continue;
                        };
                        // (Those who come later don't see them riding.)
                        if let Some(actor) = instance.find_actor_mut(id) {
                            actor.get_common_spawn_mut().current_mount = 0;
                        }

                        let msg = FromServer::ActorDismounted(id);
                        network.send_in_range_inclusive_instance(
                            id,
                            instance,
                            msg,
                            DestinationNetwork::ZoneClients,
                        );
                    }
                }
                ToServer::CutsceneState(from_actor_id, watching) => {
                    party::tell_cutscene_state(&mut network.lock(), from_actor_id, watching);
                }
                ToServer::SetOnlineStatus(from_actor_id, online_status) => {
                    let mut network = network.lock();
                    let data = data.lock();
                    // Their own came from their connection (`ZoneConnection::send_own_status_icon`.)
                    network.send_ac_in_range(
                        &data,
                        from_actor_id,
                        ActorControlCategory::SetStatusIcon {
                            icon: online_status,
                        },
                    );
                }
                ToServer::SetCharacterMode(from_actor_id, mode, arg) => {
                    // ACS is sent by the ZoneConnection
                    let mut data = data.lock();
                    let mut network = network.lock();

                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    set_character_mode(instance, &mut network, from_actor_id, mode, arg, false);
                }
                ToServer::DutyNewcomer(actor_id) => {
                    let mut data = data.lock();
                    if let Some(instance) = data.find_actor_instance_mut(actor_id) {
                        instance.newcomers.insert(actor_id);
                    }
                }
                ToServer::BroadcastActorControl(from_actor_id, actor_control) => {
                    let mut network = network.lock();
                    let data = data.lock();
                    network.send_ac_in_range(&data, from_actor_id, actor_control);
                }
                ToServer::RemoveCooldowns(actor_id) => {
                    let mut data = data.lock();

                    let Some(instance) = data.find_actor_instance_mut(actor_id) else {
                        return;
                    };

                    let Some(actor) = instance.find_actor_mut(actor_id) else {
                        return;
                    };

                    let NetworkedActor::Player {
                        remove_cooldowns, ..
                    } = actor
                    else {
                        return;
                    };

                    *remove_cooldowns = true;
                }
                ToServer::Jump(from_id, name) => {
                    let mut data = data.lock();
                    let mut network = network.lock();
                    let mut game_data = game_data.lock();
                    let lua = lua.lock();

                    let to_actor_id = data.find_actor_by_name(&name);

                    change_zone_to_player(
                        &mut network,
                        &mut data,
                        &mut game_data,
                        &lua,
                        from_id,
                        to_actor_id,
                    );
                }
                ToServer::Call(from_actor_id, name) => {
                    let mut data = data.lock();
                    let mut network = network.lock();
                    let mut game_data = game_data.lock();
                    let lua = lua.lock();

                    let actor_id = data.find_actor_by_name(&name);
                    change_zone_to_player(
                        &mut network,
                        &mut data,
                        &mut game_data,
                        &lua,
                        from_actor_id,
                        actor_id,
                    );
                }
                ToServer::EquipGlasses(from_actor_id, slot, id) => {
                    let mut data = data.lock();

                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                        return;
                    };

                    let NetworkedActor::Player { spawn, .. } = actor else {
                        return;
                    };

                    // update their stored state so it's correctly sent on new spawns
                    spawn.common.glasses_ids[slot as usize] = id as u16;

                    let mut network = network.lock();
                    network.send_ac_in_range_inclusive_instance(
                        instance,
                        from_actor_id,
                        ActorControlCategory::SetGlasses { index: slot, id },
                    );
                }
                ToServer::ReloadFestivals => {
                    // TODO: This would override festivals in special zones that use this for content (like Ocean fishing) currently
                    // TODO: what about the latter 4 festivals?
                    let mut network = network.lock();
                    let (ids, phases) = game_events::festivals(get_config().world.active_festivals);
                    send_festivals(&mut network, ids, phases);
                }
                ToServer::SpawnBattleNpc(bnpc_base_id) => {
                    // Currently spawns it on the first player we find
                    let mut data = data.lock();
                    let mut game_data = game_data.lock();
                    let network = network.lock();
                    if let Some(first_client) = network.clients.values().collect::<Vec<_>>().first()
                    {
                        spawn_custom_bnpc(
                            &mut data,
                            &mut game_data,
                            first_client.0.actor_id,
                            bnpc_base_id,
                            405,
                        );
                    }
                }
                ToServer::SetHomepoint(from_actor_id, new_homepoint) => {
                    let mut data = data.lock();

                    let Some(instance) = data.find_actor_instance_mut(from_actor_id) else {
                        return;
                    };

                    let Some(actor) = instance.find_actor_mut(from_actor_id) else {
                        return;
                    };

                    let NetworkedActor::Player { homepoint, .. } = actor else {
                        return;
                    };

                    *homepoint = new_homepoint;
                }
                _ => {
                    tracing::error!("Received a ToServer message we don't handle yet: {msg:#?}");
                }
            }
        }

        // Remove any clients that errored out
        {
            let mut network = network.lock();

            network.to_remove.append(&mut to_remove);

            for remove_id in std::mem::take(&mut network.to_remove) {
                tracing::info!(
                    "Removing {remove_id:?} from the world server, its connection is gone"
                );

                // remove any actors they had
                let mut actor_id = None;
                for (id, (handle, _)) in &mut network.clients {
                    if *id == remove_id {
                        actor_id = Some(handle.actor_id);
                    }
                }

                if let Some(actor_id) = actor_id {
                    let mut data = data.lock();
                    // remove them from the instance
                    if let Some(current_instance) = data.find_actor_instance_mut(actor_id) {
                        network.remove_actor(current_instance, actor_id);
                    }
                }

                network.clients.remove(&remove_id);
            }

            for remove_id in std::mem::take(&mut network.to_remove_chat) {
                network.chat_clients.remove(&remove_id);
            }
        }

        // Commit parties back to database as necessary
        {
            let mut network = network.lock();

            // This may seem weird, but currently only the database connection exists on the ZoneConnection side. So we hijack the first client to do our dirty work.
            if network.commit_parties && !network.clients.is_empty() {
                let parties = network.parties.clone();
                let client_id = network.clients.keys().copied().collect::<Vec<ClientId>>()[0];
                network.send_to(
                    client_id,
                    FromServer::CommitParties(parties),
                    DestinationNetwork::ZoneClients,
                );
                network.commit_parties = false;
            }
        }
    };
    while let Some(msg) = recv.recv().await {
        crate::contain::step("a message", || handle_message(msg));
    }
    Ok(())
}

/// Tells everyone online the festivals that are on (SetFestival: the first four, each with its phase in its upper
/// half, as retail packs them.)
fn send_festivals(network: &mut NetworkState, ids: [u16; 8], phases: [u16; 8]) {
    let clients: Vec<ClientId> = network.clients.keys().copied().collect();
    for id in clients {
        network.send_to(
            id,
            FromServer::ActorControlSelf(ActorControlCategory::SetFestival {
                festival1: game_events::packed(ids[0], phases[0]),
                festival2: game_events::packed(ids[1], phases[1]),
                festival3: game_events::packed(ids[2], phases[2]),
                festival4: game_events::packed(ids[3], phases[3]),
            }),
            DestinationNetwork::ZoneClients,
        );
    }
}

/// The party's NPCs whose incapacitating status (`modifiers::is_incapacitated`) came or went since the last tick, kept
/// in `Instance::incapacitated_party`: each with whether it now holds them.
pub(crate) fn party_incapacitation_changes(instance: &mut Instance) -> Vec<(ObjectId, bool)> {
    let mut changes = Vec::new();
    let members: Vec<ObjectId> = instance.party_bots.keys().copied().collect();
    for id in members {
        let held = instance
            .find_actor(id)
            .and_then(|actor| actor.status_effects())
            .is_some_and(modifiers::is_incapacitated);
        if held != instance.incapacitated_party.contains(&id) {
            if held {
                instance.incapacitated_party.insert(id);
            } else {
                instance.incapacitated_party.remove(&id);
            }
            changes.push((id, held));
        }
    }
    instance
        .incapacitated_party
        .retain(|id| instance.party_bots.contains_key(id));
    changes
}

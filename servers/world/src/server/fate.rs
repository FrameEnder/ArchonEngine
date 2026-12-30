use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use kawari::{
    common::{FateRule, FateState, HandlerId, HandlerType, ObjectId, Position, timestamp_secs},
    config::get_config,
    ipc::zone::{
        ActorControlCategory, ActorControlSelf, DisplayFlag, ServerZoneIpcData,
        ServerZoneIpcSegment, SpawnNpc,
    },
};
use mlua::{Function, LuaSerdeExt, UserData, UserDataMethods, Value};
use parking_lot::Mutex;

use crate::{
    ClientId, FromServer, GameData, fate_schedule,
    lua::{KawariLua, KawariLuaState},
    server::{
        actor::NetworkedActor,
        fate_cast::{self, Comes, OwnSide, Since},
        instance::Instance,
        network::{DestinationNetwork, NetworkState},
        task::QueuedTaskData,
    },
};

#[derive(Debug, Clone, Default)]
pub struct FateInstance {
    /// Index into the Fate Excel sheet.
    pub fate_id: u32,
    /// When this FATE was started.
    pub start_timestamp: u32,
    /// The current state of the FATE.
    pub fate_state: FateState,
    pub data: FateData,
    /// The start NPC for this FATE, if applicable.
    pub motivation_npc: Option<(ObjectId, Position)>,
    /// Current progress of this FATE.
    pub progress: u32,
    /// A FATE that is one enemy to defeat (`fate:spawn_boss`): its layout ID. The FATE's progress is the share of
    /// its health taken (`boss_progress`), told every `BOSS_PROGRESS_EVERY`.
    pub boss: Option<u32>,
    /// The boss has been seen on the field (gone after that, it was defeated.)
    pub boss_seen: bool,
    /// What those fighting the boss were last told the FATE stands at (`boss_news`.)
    pub boss_told: Option<u8>,
    /// When the boss's progress is next told.
    pub next_boss_progress: Option<Instant>,
    /// A FATE of enemies to defeat (`fate:defeat_enemies`).
    pub horde: Option<FateHorde>,
    /// The players told they are taking part (`FateTakingPart`, with their first kill in it.)
    pub told_taking_part: Vec<ObjectId>,
    /// Its own side (`fate:own_side`, `fate_cast`.)
    pub own_side: Vec<OwnSide>,
    /// How many were left of what it is to keep whole when that was last looked at (`fate_cast::left_whole`.)
    pub left_whole: Option<u8>,
    /// Since when it runs (its state 4.)
    pub runs_since: Option<Instant>,
    /// The highest level it can be fought at (the Fate sheet's ClassJobLevelMax; 0: none.) See `beyond`.
    pub max_level: u8,
}

/// Whether a player of this level (their synced one, once synced) is above a FATE's (`FateInstance::max_level`), and
/// so has no part in it until they sync: its enemies leave them be, and they can't act on its enemies. Retail, Bob's
/// capture 76e7c0c8: at level 53 he stood 5 to 8 yalms from four of FATE 555's enemies (level 43, the FATE's
/// maximum 50) for 6.4 s untouched; synced to 50, two were on him 1.1 and 2.1 s later, unprovoked. (That alone the
/// rule for any enemy ten levels under a player would explain too, `AGGRO_LEVEL_GAP`; that a FATE's leave anyone
/// over its level be is how the game is known to work, and what Bob's mark of 2026-12-20 asks for: at 51 the
/// zombies were on him for 12 s before he had synced.)
pub fn beyond(level: u8, max_level: u8) -> bool {
    max_level != 0 && level > max_level
}

/// `beyond` for one of the instance's FATEs by its row (an NPC's `fate_id`; 0 or a FATE not here: not beyond.)
pub fn beyond_fate(fates: &[FateInstance], fate_id: u32, level: u8) -> bool {
    fate_id != 0
        && fates
            .iter()
            .any(|fate| fate.fate_id == fate_id && beyond(level, fate.max_level))
}

/// A FATE of enemies to defeat (`fate:defeat_enemies(total, standing, scatter)`): some stand at once, each of its own
/// layout ID, and as one is defeated another of its layout comes for it, until `total` have come in all; the FATE is
/// completed when all of them have been defeated.
///
/// FATE 555 (Southern Thanalan) in Bob's Chronofoil capture 76e7c0c8 (2026-12-19), once failed and once completed:
/// five stood at once (two of layout 4492735, two of 4492739, one of 4492745), 3.1 s after the FATE began; each one
/// defeated was followed 5.1 to 5.5 s after its Defeated by another of the same layout, somewhere within nine yalms
/// of the others of that layout, until fifteen had come (ten followers) both times; after that the dead weren't
/// followed. The FATE's progress went 6, 13, 20 ... 93, 100: the share of the fifteen defeated, rounded down.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FateHorde {
    /// How many come in all.
    pub total: u32,
    /// The layout IDs of those that stand at once (one for each; a layout named twice has two standing.)
    pub standing: Vec<u32>,
    /// How far from its layout's spot one may come, across the ground.
    pub scatter: f32,
    /// How many have come (or are on their way.)
    pub brought_out: u32,
    /// How many have been defeated.
    pub defeated: u32,
    /// Its 100 has been told.
    pub told_done: bool,
    /// Which BNpcBase each of `standing` is, for layouts that bring out several kinds; empty when none does.
    pub bases: Vec<u32>,
    /// How they come (`fate:defeat_enemies`' options.)
    pub comes: Comes,
}

impl FateInstance {
    /// What `FateStatus` says of it: its progress, and how many enemies it is to defeat (a horde's total, 1 for a
    /// boss FATE, 0 for any other.)
    pub fn status(&self) -> (u8, u8) {
        // (Its script's enemies before the first tick has taken them up: a client there as it begins asks at once.)
        let to_come = self.data.tasks.iter().find_map(|task| match task {
            LuaFateTask::DefeatEnemies { total, .. } => Some(*total),
            LuaFateTask::SpawnBoss { .. } => Some(1),
            _ => None,
        });
        let enemies = match (&self.horde, self.boss) {
            (Some(horde), _) => horde.total,
            (None, Some(_)) => 1,
            (None, None) => to_come.unwrap_or(0),
        }
        .min(u8::MAX as u32) as u8;
        let progress = match &self.horde {
            Some(horde) => horde.progress(),
            None => self.progress,
        };
        (progress.min(100) as u8, enemies)
    }
}

impl FateHorde {
    /// The FATE's progress: the share defeated, in whole percent, rounded down.
    pub fn progress(&self) -> u32 {
        if self.total == 0 {
            return 0;
        }
        (self.defeated.min(self.total) as u64 * 100 / self.total as u64) as u32
    }

    /// One of them was defeated. How many come for it (`Comes::with`; none once `total` have come.)
    pub fn defeat(&mut self) -> u32 {
        self.defeated += 1;
        let coming = self
            .comes
            .with(self.defeated)
            .min(self.total.saturating_sub(self.brought_out));
        self.brought_out += coming;
        coming
    }

    /// The BNpcBase of one of `standing`, by its place (0: its layout has but one.)
    fn base(&self, index: usize) -> u32 {
        self.bases.get(index).copied().unwrap_or(0)
    }

    /// All of them have been defeated.
    pub fn done(&self) -> bool {
        self.defeated >= self.total
    }
}

/// A horde's first enemies come this long after the FATE begins (its state 4 at 939.93 s, their SpawnNpc at 943.04.)
pub const HORDE_COMES_AFTER: Duration = Duration::from_millis(3100);
/// One comes for a defeated one this long after its Defeated (20 of them: 5.09 to 5.49 s, most 5.1 to 5.3.)
pub const HORDE_REPLACED_AFTER: Duration = Duration::from_millis(5200);
/// After the last one's Defeated: the FATE's state 5 0.08 s later, 7 and 10 1.15 s later (and 0 `FATE_GONE_AFTER`
/// after that.) The same moments as a boss FATE's, which are counted from its boss's fall, 2.0 s before its Defeated.
pub const HORDE_ENDING_AFTER: Duration = Duration::from_millis(100);
pub const HORDE_ENDED_AFTER: Duration = Duration::from_millis(1100);
/// A FATE that ran out of time: its state 6, 8 and 10 at once (eleven FATEs in the capture), 0 1.2 s later and its
/// enemies gone 1.5 s after it failed (FATE 555: failed at 552.95 s, 0 at 554.24, its last enemy deleted at 554.46.
/// The other ten's 0 came 1.1 to 30 s after; nobody was at them.)
pub const FAILED_GONE_AFTER: Duration = Duration::from_millis(1200);
/// Those of a completed FATE's own side with nowhere to go, and what it was to keep whole, are gone this long after its 10
/// (1.1 s for FATE 466's four and 1.1 and 1.2 for 227's guards.)
pub const OWN_SIDE_LEAVES_AFTER: Duration = Duration::from_millis(1100);
/// One whose start NPC nobody talked to in `fate_schedule::WAITS_FOR_ITS_START` has its 0 this long after its 10.
pub const UNBEGUN_GONE_AFTER: Duration = Duration::from_millis(100);
pub const FAILED_ENEMIES_LEAVE_AFTER: Duration = Duration::from_millis(1500);

/// A boss FATE's FateUpdate comes every 1.33 s while it runs, changed or not (FATE 586 in Bob's Chronofoil capture
/// 651981e7 of 2026-11-16: 229 of them over the 306 s its enemy lived, 1.3 to 1.4 s apart.)
pub const BOSS_PROGRESS_EVERY: Duration = Duration::from_millis(1330);
/// After the boss falls: the FATE's state goes to 5 with its Defeated (2.0 s after the death, 0.1 s more), to 7 and
/// 10 a second later, and to 0 6.5 s after that (the same capture; FATE 588's two ends there had the same four.)
pub const BOSS_ENDING_AFTER: Duration = Duration::from_millis(2100);
pub const BOSS_ENDED_AFTER: Duration = Duration::from_millis(3100);
pub const FATE_GONE_AFTER: Duration = Duration::from_millis(6500);

/// A boss FATE's progress: the share of the boss's health taken, in whole percent, rounded down (retail's FateUpdates
/// against its enemy's health at the time: 210 of 229 exactly, the other 19 one above, a hit's result a moment
/// ahead of the health seen.) 100 only when it has none left.
pub fn boss_progress(health: u32, max_health: u32) -> u32 {
    if health == 0 || max_health == 0 {
        return 100;
    }
    let taken = max_health.saturating_sub(health) as u64;
    ((taken * 100 / max_health as u64) as u32).min(99)
}

impl FateInstance {
    pub fn new(fate_id: u32, lua: KawariLua, game_data: &mut GameData) -> Option<Self> {
        let fate_rule = game_data.get_fate_rule(fate_id).unwrap_or_default();
        let fate_state = match fate_rule {
            FateRule::Invalid => return None,
            FateRule::Gathering => FateState::Preparing,
            // Its NPCs take their places first.
            _ if fate_schedule::prologue(fate_id, 0.0).is_some() => FateState::Preparing,
            _ => FateState::Running,
        };

        // Setup Lua state
        let script_name;
        {
            let state = lua.0.app_data_ref::<KawariLuaState>().unwrap();
            script_name = state.fate_scripts.get(&fate_id).cloned();
        }

        let mut data = FateData::default();

        if let Some(script) = &script_name {
            let file = std::fs::read(script).unwrap();

            if let Err(err) = lua.0.load(file).set_name("@".to_string() + script).exec() {
                tracing::warn!(
                    "Syntax error in {}: {:?} the FATE won't be scripted!",
                    script,
                    err
                );
            } else {
                data.lua = lua;

                // Call into the onSetup function before returning, as we need the flag to be initialized before any players change zones.
                data.setup();
            }
        } else {
            tracing::warn!("FATE {fate_id} isn't scripted yet!");
        }

        Some(Self {
            fate_id,
            fate_state,
            data,
            max_level: game_data.get_fate_max_level(fate_id).unwrap_or(0),
            ..Default::default()
        })
    }

    /// Returns the packet that updates the start timestamp and time limit for this FATE.
    pub fn create_unk_fate_packet(&self) -> ServerZoneIpcSegment {
        ServerZoneIpcSegment::new(ServerZoneIpcData::UnkFate {
            fate_id: self.fate_id,
            unk1: 0,
            start_timestamp: self.start_timestamp,
            unk3: 0,
            time_limit: fate_schedule::time_limit(self.fate_id).as_secs() as u32,
            unk5: 0,
        })
    }

    /// Returns the ActorControl that updates the state for this FATE.
    pub fn create_fate_init_ac(&self) -> ActorControlCategory {
        ActorControlCategory::FateInit {
            fate_id: self.fate_id,
            fate_state: self.fate_state,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LuaFateTask {
    SpawnBattleNpc {
        id: u32,
    },
    SpawnMotivationNpc {
        id: u32,
    },
    SetProgress {
        progress: u32,
    },
    /// The FATE's one enemy (`fate:spawn_boss`): spawned as `SpawnBattleNpc`, and the FATE follows its health.
    SpawnBoss {
        id: u32,
    },
    /// Enemies to defeat (`fate:defeat_enemies`, `FateHorde`.)
    DefeatEnemies {
        total: u32,
        standing: Vec<u32>,
        bases: Vec<u32>,
        scatter: f32,
        comes: Comes,
    },
    /// NPCs on the FATE's own side (`fate:own_side`, `fate_cast`.)
    OwnSide(OwnSide),
}

impl LuaFateTask {
    /// Not before the FATE runs (its state 4), when it gets ready first (`fate_schedule::prologue`.)
    fn waits_for_the_fate(&self) -> bool {
        match self {
            LuaFateTask::SpawnBoss { .. } | LuaFateTask::DefeatEnemies { .. } => true,
            LuaFateTask::OwnSide(side) => side.since == Since::Begins,
            _ => false,
        }
    }
}

// TODO: Maybe collapse into FateData?
#[derive(Default, Debug)]
pub struct LuaFate {
    pub tasks: Vec<LuaFateTask>,
}

impl UserData for LuaFate {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut("spawn_bnpc", |_, this, id: u32| {
            this.tasks.push(LuaFateTask::SpawnBattleNpc { id });
            Ok(())
        });
        methods.add_method_mut("spawn_motivation_npc", |_, this, id: u32| {
            this.tasks.push(LuaFateTask::SpawnMotivationNpc { id });
            Ok(())
        });
        // The FATE's one enemy, by its layout ID: the FATE's progress is the health it has lost, and it's over when
        // the enemy falls.
        methods.add_method_mut("spawn_boss", |_, this, id: u32| {
            this.tasks.push(LuaFateTask::SpawnBoss { id });
            Ok(())
        });
        // Enemies to defeat: `total` in all, those of `standing` first (layout IDs, one for each that stands at once; or
        // `{layout, BNpcBase}` for a layout that brings out several kinds), each within `scatter` yalms of its
        // layout's spot. Each defeated one is followed by another of its layout until `total` have come, or as the
        // options have it (`fate_cast::Comes`: how many with each, when, their way, whom they go for.) The FATE's
        // progress is the share defeated; it's completed when all are.
        methods.add_method_mut(
            "defeat_enemies",
            |lua,
             this,
             (total, standing, scatter, comes): (
                u32,
                Vec<Value>,
                Option<f32>,
                Option<Value>,
            )| {
                let mut layouts = Vec::new();
                let mut bases = Vec::new();
                for kind in standing {
                    let (layout, base) = match kind {
                        Value::Table(kind) => (kind.get(1)?, kind.get(2)?),
                        layout => (lua.from_value(layout)?, 0),
                    };
                    layouts.push(layout);
                    bases.push(base);
                }
                this.tasks.push(LuaFateTask::DefeatEnemies {
                    total,
                    standing: layouts,
                    bases,
                    scatter: scatter.unwrap_or(0.0),
                    comes: comes
                        .map(|comes| lua.from_value(comes))
                        .transpose()?
                        .unwrap_or_default(),
                });
                Ok(())
            },
        );
        // NPCs on the FATE's own side, by layout ID, one of each, with their part in it (`fate_cast::OwnSide`: when they
        // come, where they go, what they say, whether they fight, stand by or are to be kept whole.)
        methods.add_method_mut(
            "own_side",
            |lua, this, (layouts, part): (Vec<u32>, Option<Value>)| {
                let mut side: OwnSide = part
                    .map(|part| lua.from_value(part))
                    .transpose()?
                    .unwrap_or_default();
                side.layouts = layouts;
                this.tasks.push(LuaFateTask::OwnSide(side));
                Ok(())
            },
        );
        methods.add_method_mut("set_progress", |_, this, progress: u32| {
            this.tasks.push(LuaFateTask::SetProgress { progress });
            Ok(())
        });
    }
}

#[derive(Debug, Default, Clone)]
pub struct FateData {
    /// Lua state for this FATE.
    pub lua: KawariLua,
    pub tasks: Vec<LuaFateTask>,
}

impl FateData {
    pub fn setup(&mut self) {
        let mut run_script = || {
            let mut lua_director = self.create_lua_fate();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_director)?;

                let func: Function = self.lua.0.globals().get("onSetup")?;

                func.call::<()>(data)?;

                Ok(())
            });
            self.apply_lua_fate(lua_director);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onSetup: {err:?}");
        }
    }

    fn create_lua_fate(&self) -> LuaFate {
        LuaFate { tasks: Vec::new() }
    }

    fn apply_lua_fate(&mut self, lua: LuaFate) {
        self.tasks.extend_from_slice(&lua.tasks);
    }

    pub fn on_actor_death(&mut self) {
        // Not every FATE script cares who dies.
        if self
            .lua
            .0
            .globals()
            .get::<Function>("onActorDeath")
            .is_err()
        {
            return;
        }

        let mut run_script = || {
            let mut lua_fate = self.create_lua_fate();
            let err = self.lua.0.scope(|scope| {
                let data = scope.create_userdata_ref_mut(&mut lua_fate)?;

                let func: Function = self.lua.0.globals().get("onActorDeath")?;

                func.call::<()>(data)?;

                Ok(())
            });
            self.apply_lua_fate(lua_fate);
            err
        };
        if let Err(err) = run_script() {
            tracing::warn!("Syntax error during onActorDeath: {err:?}");
        }
    }
}

/// Perform any queued FATE tasks
pub fn fate_tick(
    network: Arc<Mutex<NetworkState>>,
    instance: &mut Instance,
    game_data: Arc<Mutex<GameData>>,
) {
    let mut fates = instance.fates.clone();
    let mut fates_that_updated = Vec::new();
    for fate in &mut fates {
        // Its enemies wait until it runs; those of its own side come as it appears, or have their time from then.
        let runs = fate.fate_state == FateState::Running;
        let tasks: Vec<LuaFateTask> = fate
            .data
            .tasks
            .iter()
            .filter(|task| runs || !task.waits_for_the_fate())
            .cloned()
            .collect();
        let fate_id = fate.fate_id;

        for task in &tasks {
            if let LuaFateTask::SpawnBoss { id } = task {
                fate.boss = Some(*id);
            }
            match task {
                LuaFateTask::SpawnBattleNpc { id } | LuaFateTask::SpawnBoss { id } => {
                    if let Some(mut npc) = instance.zone.get_battle_npc(*id) {
                        npc.common.fate_id = fate_id as u16;
                        npc.common.handler_id = HandlerId::new(HandlerType::Fate, 65535);
                        let config = get_config();
                        let mut game_data = game_data.lock();
                        instance.insert_npc(
                            Instance::generate_actor_id(),
                            npc,
                            &config,
                            &mut game_data,
                        );
                    } else {
                        tracing::warn!(
                            "Failed to find bnpc {id} for SpawnBattleNpc, it won't spawn!"
                        );
                    }
                }
                LuaFateTask::SpawnMotivationNpc { id } => {
                    if let Some(mut npc) = instance.zone.get_battle_npc(*id) {
                        npc.common.fate_id = fate_id as u16;
                        npc.common.handler_id = HandlerId::new(HandlerType::Fate, 65535);
                        npc.common.display_flags = DisplayFlag::FATE_START_NPC;
                        let config = get_config();
                        let mut game_data = game_data.lock();
                        instance.insert_npc(
                            Instance::generate_actor_id(),
                            npc,
                            &config,
                            &mut game_data,
                        );
                    } else {
                        tracing::warn!(
                            "Failed to find bnpc {id} for SpawnBattleNpc, it won't spawn!"
                        );
                    }

                    if let Some((object_id, position)) = instance.find_npc(*id) {
                        // TODO: consolidate this code with the one in Instance
                        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(
                            ActorControlSelf {
                                category: ActorControlCategory::SetupMotivationNpc {
                                    fate_id,
                                    motivation_npc: object_id,
                                    unk1: 2175,
                                    x: position.0.x,
                                    y: position.0.y,
                                    z: position.0.z,
                                },
                            },
                        ));

                        let mut network = network.lock();
                        network.send_to_instance(
                            ObjectId::default(),
                            instance,
                            FromServer::PacketSegment(ipc, ObjectId::default()),
                            DestinationNetwork::ZoneClients,
                        );

                        // Set the motivation NPC for new players spawning in
                        fate.motivation_npc = Some((object_id, position));
                    } else {
                        tracing::warn!(
                            "Failed to find bnpc {id} for SetMotivationNpc, it won't work!"
                        );
                    }
                }
                LuaFateTask::SetProgress { progress } => {
                    fate.progress = *progress;
                    fates_that_updated.push((fate_id, *progress));
                }
                LuaFateTask::DefeatEnemies {
                    total,
                    standing,
                    bases,
                    scatter,
                    comes,
                } => {
                    let horde = FateHorde {
                        total: *total,
                        standing: standing.clone(),
                        bases: bases.clone(),
                        scatter: *scatter,
                        comes: comes.clone(),
                        brought_out: (standing.len() as u32).min(*total),
                        ..Default::default()
                    };
                    for (index, layout_id) in standing.iter().take(*total as usize).enumerate() {
                        instance.insert_task(
                            ClientId::default(),
                            ObjectId::default(),
                            Duration::from_secs_f32(comes.first.max(0.0)),
                            QueuedTaskData::FateBringOut {
                                fate_id,
                                layout_id: *layout_id,
                                base_id: horde.base(index),
                            },
                        );
                    }
                    fate.horde = Some(horde);
                }
                LuaFateTask::OwnSide(side) => {
                    let group = fate.own_side.len();
                    for index in 0..side.layouts.len() {
                        instance.insert_task(
                            ClientId::default(),
                            ObjectId::default(),
                            Duration::from_secs_f32(side.comes.max(0.0)),
                            QueuedTaskData::FateOwnSideComes {
                                fate_id,
                                group,
                                index,
                            },
                        );
                    }
                    fate.own_side.push(side.clone());
                }
            }
        }
    }

    for (fate, new_fate) in instance.fates.iter_mut().zip(fates) {
        let runs = fate.fate_state == FateState::Running;
        fate.data
            .tasks
            .retain(|task| !runs && task.waits_for_the_fate());
        fate.own_side = new_fate.own_side;
        fate.motivation_npc = new_fate.motivation_npc;
        fate.progress = new_fate.progress;
        fate.boss = new_fate.boss;
        if fate.horde.is_none() {
            fate.horde = new_fate.horde;
        }
    }
    for (fate_id, status) in boss_news(instance) {
        let mut network = network.lock();
        for player in participants(instance, fate_id) {
            send_status(&mut network, player, status_ipc(instance, fate_id, status));
        }
    }
    fates_that_updated.extend(boss_tick(instance, Instant::now()));
    fates_that_updated.extend(horde_tick(instance, Instant::now()));

    send_fate_updates(&mut network.lock(), instance, fates_that_updated);
}

/// Boss FATEs whose boss has lost another percent of its health since those fighting it were last told, with what they
/// stand at: retail sent a `FateStatus` with every one, as the hit was taken, besides everyone's FateUpdate every
/// 1.33 s (FATE 586 in Bob's capture 651981e7, FATE 493 in his 7ec954a9 of 2026-12-30.)
pub fn boss_news(instance: &mut Instance) -> Vec<(u32, (u8, u8))> {
    let mut news = Vec::new();
    for index in 0..instance.fates.len() {
        let fate = &instance.fates[index];
        let Some(layout) = fate.boss else {
            continue;
        };
        if fate.fate_state != FateState::Running || fate.boss_told == Some(100) {
            continue;
        }
        let health = instance
            .find_npc(layout)
            .and_then(|(id, _)| instance.find_actor(id))
            .map(|actor| {
                let common = actor.get_common_spawn();
                (common.health_points, common.max_health_points)
            });
        let progress = match health {
            Some((health, max_health)) => boss_progress(health, max_health) as u8,
            None if fate.boss_seen => 100,
            None => continue,
        };
        let fate = &mut instance.fates[index];
        // (None is told of the 0 it begins at.)
        if fate.boss_told.unwrap_or(0) != progress {
            news.push((fate.fate_id, (progress, 1)));
        }
        fate.boss_told = Some(progress);
    }
    news
}

/// Boss FATEs (`fate:spawn_boss`): each one's progress from its boss's health, when it's time to tell it again or
/// the boss has fallen. Returns the FATEs to tell, with their progress.
pub fn boss_tick(instance: &mut Instance, now: Instant) -> Vec<(u32, u32)> {
    let mut updates = Vec::new();
    for index in 0..instance.fates.len() {
        let fate = &instance.fates[index];
        let Some(layout) = fate.boss else {
            continue;
        };
        if fate.fate_state != FateState::Running || fate.progress >= 100 {
            continue;
        }
        let health = instance
            .find_npc(layout)
            .and_then(|(id, _)| instance.find_actor(id))
            .map(|actor| {
                let common = actor.get_common_spawn();
                (common.health_points, common.max_health_points)
            });
        let fate = &mut instance.fates[index];
        let fallen = match health {
            Some((health, _)) => {
                fate.boss_seen = true;
                health == 0
            }
            None => fate.boss_seen,
        };
        if !fallen && fate.next_boss_progress.is_some_and(|at| now < at) {
            continue;
        }
        fate.next_boss_progress = Some(now + BOSS_PROGRESS_EVERY);
        fate.progress = match health {
            _ if fallen => 100,
            Some((health, max_health)) => boss_progress(health, max_health),
            None => 0,
        };
        updates.push((fate.fate_id, fate.progress));
    }
    updates
}

/// Horde FATEs (`fate:defeat_enemies`): each one's progress, told every `BOSS_PROGRESS_EVERY` as a boss FATE's is,
/// changed or not (FATE 555's 552 FateUpdates in Bob's capture 76e7c0c8 were 1.3 to 1.4 s apart from its start to
/// its end; the last, 100, came 0.5 s after its state 5, and none after it or after it failed.) Returns the FATEs to
/// tell, with their progress.
pub fn horde_tick(instance: &mut Instance, now: Instant) -> Vec<(u32, u32)> {
    let mut updates = Vec::new();
    for fate in &mut instance.fates {
        let Some(horde) = &mut fate.horde else {
            continue;
        };
        if fate.fate_state != FateState::Running || horde.told_done {
            continue;
        }
        if fate.next_boss_progress.is_some_and(|at| now < at) {
            continue;
        }
        fate.next_boss_progress = Some(now + BOSS_PROGRESS_EVERY);
        fate.progress = horde.progress();
        horde.told_done = horde.done();
        updates.push((fate.fate_id, fate.progress));
    }
    updates
}

/// One of a horde FATE's enemies has been defeated (its Defeated has gone out: retail's count went up with it, not
/// with the enemy's fall 2.0 s before.) Another of its layout comes for it while there are more to come; with the
/// last of them the FATE ends as retail's did.
///
/// Returns what the FATE stands at now (`FateInstance::status`) if the kill counted, for `tell_horde_defeat`.
pub fn horde_defeat(
    instance: &mut Instance,
    fate_id: u32,
    layout_id: u32,
    base_id: u32,
) -> Option<(u8, u8)> {
    let fate = instance.find_fate_by_id_mut(fate_id)?;
    if fate.fate_state != FateState::Running {
        return None;
    }
    let horde = fate.horde.as_mut()?;
    if horde.done() {
        return None;
    }
    let coming = horde.defeat();
    let done = horde.done();
    let after = horde.comes.delay(fastrand::f32());
    // One comes for the one that fell; several are of any of its kinds.
    let kinds: Vec<(u32, u32)> = (0..coming)
        .map(|_| {
            if coming == 1 || horde.standing.is_empty() {
                return (layout_id, base_id);
            }
            let index = fastrand::usize(..horde.standing.len());
            (horde.standing[index], horde.base(index))
        })
        .collect();
    fate.progress = horde.progress();
    let status = fate.status();
    for (layout_id, base_id) in kinds {
        instance.insert_task(
            ClientId::default(),
            ObjectId::default(),
            after,
            QueuedTaskData::FateBringOut {
                fate_id,
                layout_id,
                base_id,
            },
        );
    }
    if done {
        instance.insert_task(
            ClientId::default(),
            ObjectId::default(),
            HORDE_ENDING_AFTER,
            QueuedTaskData::FateState {
                fate_id,
                state: FateState::Ending,
            },
        );
        instance.insert_task(
            ClientId::default(),
            ObjectId::default(),
            HORDE_ENDED_AFTER,
            QueuedTaskData::EndFate { fate_id },
        );
        // (With a side of its own, once they are gone: `fate_cast::tick`.)
        if !fate_cast::has_own_side(instance, fate_id) {
            instance.insert_task(
                ClientId::default(),
                ObjectId::default(),
                HORDE_ENDED_AFTER + FATE_GONE_AFTER,
                QueuedTaskData::FateState {
                    fate_id,
                    state: FateState::Unk0,
                },
            );
        }
    }
    Some(status)
}

/// Whom a counted kill is told to, and how: each of the FATE's participants still here gets `FateStatus` with what
/// it stands at now, and before it `FateTakingPart` if this is the first they are told (`told` is the FATE's
/// `told_taking_part`.) Retail sent both in the instant of the kill's Defeated: 29 kills in Bob's capture 76e7c0c8,
/// a FateStatus with each (`2b02 06 0f` ... `2b02 64 0f`), FateTakingPart with the first of each run.
pub fn horde_news(
    fate_id: u32,
    status: ServerZoneIpcData,
    participants: &[ObjectId],
    told: &mut Vec<ObjectId>,
) -> Vec<(ObjectId, ServerZoneIpcData)> {
    let mut news = Vec::new();
    for player in participants {
        if !told.contains(player) {
            told.push(*player);
            news.push((
                *player,
                ServerZoneIpcData::FateTakingPart {
                    fate_id: fate_id as u16,
                },
            ));
        }
        news.push((*player, status.clone()));
    }
    news
}

/// The players still here who have fought a FATE's enemies.
fn participants(instance: &Instance, fate_id: u32) -> Vec<ObjectId> {
    instance
        .fate_participants
        .get(&fate_id)
        .into_iter()
        .flatten()
        .copied()
        .filter(|player| instance.find_actor(*player).is_some())
        .collect()
}

/// What a FATE stands at (`FateInstance::status`), with what is left of what it is to keep whole.
pub fn status_ipc(instance: &Instance, fate_id: u32, status: (u8, u8)) -> ServerZoneIpcData {
    ServerZoneIpcData::FateStatus {
        fate_id: fate_id as u16,
        progress: status.0,
        enemies: status.1,
        left_whole: fate_cast::left_whole(instance, fate_id).unwrap_or(0),
        own: fate_schedule::own_byte(fate_id),
    }
}

/// Tells one player what a FATE stands at.
fn send_status(network: &mut NetworkState, player: ObjectId, status: ServerZoneIpcData) {
    network.send_to_by_actor_id(
        player,
        FromServer::PacketSegment(ServerZoneIpcSegment::new(status), player),
        DestinationNetwork::ZoneClients,
    );
}

/// Tells those fighting in a FATE what it stands at.
pub fn tell_status(network: &mut NetworkState, instance: &Instance, fate_id: u32) {
    let Some(status) = instance
        .fates
        .iter()
        .find(|fate| fate.fate_id == fate_id)
        .map(FateInstance::status)
    else {
        return;
    };
    for player in participants(instance, fate_id) {
        send_status(network, player, status_ipc(instance, fate_id, status));
    }
}

/// As a FATE's end begins (its state 5), those who fought in it and weren't told yet that they take part are: for a boss
/// FATE that came with the boss's Defeated, after its last FateStatus (FATE 586, the one end in the captures.)
pub fn tell_taking_part(network: &mut NetworkState, instance: &mut Instance, fate_id: u32) {
    let participants = participants(instance, fate_id);
    let Some(fate) = instance.find_fate_by_id_mut(fate_id) else {
        return;
    };
    for player in participants {
        if fate.told_taking_part.contains(&player) {
            continue;
        }
        fate.told_taking_part.push(player);
        network.send_to_by_actor_id(
            player,
            FromServer::PacketSegment(
                ServerZoneIpcSegment::new(ServerZoneIpcData::FateTakingPart {
                    fate_id: fate_id as u16,
                }),
                player,
            ),
            DestinationNetwork::ZoneClients,
        );
    }
}

/// Tells a counted kill (`horde_news`) to the FATE's participants in the instance.
pub fn tell_horde_defeat(
    network: &mut NetworkState,
    instance: &mut Instance,
    fate_id: u32,
    status: (u8, u8),
) {
    let participants = participants(instance, fate_id);
    let status = status_ipc(instance, fate_id, status);
    let Some(fate) = instance.find_fate_by_id_mut(fate_id) else {
        return;
    };
    for (player, data) in horde_news(fate_id, status, &participants, &mut fate.told_taking_part) {
        network.send_to_by_actor_id(
            player,
            FromServer::PacketSegment(ServerZoneIpcSegment::new(data), player),
            DestinationNetwork::ZoneClients,
        );
    }
}

/// Where one of a horde's enemies comes: somewhere within `scatter` of its layout's spot across the ground (evenly
/// over the disc), on the floor there. `roll` gives two numbers from 0 to 1.
pub fn scattered(
    spot: Position,
    scatter: f32,
    roll: (f32, f32),
    collision: Option<&crate::collision::Collision>,
) -> Position {
    if scatter <= 0.0 {
        return spot;
    }
    let distance = scatter * roll.0.clamp(0.0, 1.0).sqrt();
    let angle = roll.1 * std::f32::consts::TAU;
    let mut at = spot.0;
    at.x += distance * angle.cos();
    at.z += distance * angle.sin();
    Position(match collision {
        Some(collision) => collision.settle(at),
        None => at,
    })
}

/// Brings out one of a horde FATE's enemies (`QueuedTaskData::FateBringOut`), if the FATE still runs.
pub fn bring_out(
    instance: &mut Instance,
    game_data: &mut GameData,
    fate_id: u32,
    layout_id: u32,
    base_id: u32,
) {
    let Some(fate) = instance.find_fate_by_id_mut(fate_id) else {
        return;
    };
    if fate.fate_state != FateState::Running {
        return;
    }
    let (scatter, comes) = fate
        .horde
        .as_ref()
        .map(|horde| (horde.scatter, horde.comes.clone()))
        .unwrap_or_default();
    let Some(npc) = instance.zone.get_battle_npc_of(layout_id, base_id) else {
        tracing::warn!("Failed to find bnpc {layout_id} for FATE {fate_id}, it won't spawn!");
        return;
    };
    let mut npc = of_the_fate(npc, fate_id);
    let taken: Vec<glam::Vec3A> = instance
        .actors
        .values()
        .map(|actor| actor.position().0)
        .collect();
    npc.common.position = match comes.spot(&taken, |of| fastrand::usize(..of)) {
        Some(spot) => Position(spot),
        None => scattered(
            npc.common.position,
            scatter,
            (fastrand::f32(), fastrand::f32()),
            instance.collision.as_deref(),
        ),
    };
    let config = get_config();
    let actor_id = Instance::generate_actor_id();
    instance.insert_npc(actor_id, npc, &config, game_data);
    fate_cast::enemy_comes(instance, actor_id, fate_id, &comes, Instant::now());
}

/// A battle NPC as one of a FATE's.
pub fn of_the_fate(mut npc: SpawnNpc, fate_id: u32) -> SpawnNpc {
    npc.common.fate_id = fate_id as u16;
    npc.common.handler_id = HandlerId::new(HandlerType::Fate, 65535);
    npc
}

/// Tells everyone in the instance these FATEs' progress, and queues the end of those at 100.
pub fn send_fate_updates(
    network: &mut NetworkState,
    instance: &mut Instance,
    fates_that_updated: Vec<(u32, u32)>,
) {
    for (fate_id, progress) in fates_that_updated {
        network.send_to_instance(
            ObjectId::default(),
            instance,
            FromServer::ActorControlSelf(ActorControlCategory::FateUpdate {
                fate_id,
                progress,
                param: 0,
            }),
            DestinationNetwork::ZoneClients,
        );

        if progress == 100 {
            // A boss FATE ends as retail's did: state 5 with the boss's Defeated, 7 and 10 a second later.
            let is_boss = instance
                .fates
                .iter()
                .any(|fate| fate.fate_id == fate_id && fate.boss.is_some());
            // A horde FATE's end was queued with its last enemy's Defeated (`horde_defeat`.)
            if instance
                .fates
                .iter()
                .any(|fate| fate.fate_id == fate_id && fate.horde.is_some())
            {
                continue;
            }
            if is_boss {
                instance.insert_task(
                    ClientId::default(),
                    ObjectId::default(),
                    BOSS_ENDING_AFTER,
                    QueuedTaskData::FateState {
                        fate_id,
                        state: FateState::Ending,
                    },
                );
                instance.insert_task(
                    ClientId::default(),
                    ObjectId::default(),
                    BOSS_ENDED_AFTER,
                    QueuedTaskData::EndFate { fate_id },
                );
                instance.insert_task(
                    ClientId::default(),
                    ObjectId::default(),
                    BOSS_ENDED_AFTER + FATE_GONE_AFTER,
                    QueuedTaskData::FateState {
                        fate_id,
                        state: FateState::Unk0,
                    },
                );
                continue;
            }
            // TODO: Introduce the slight delay seen in retail (higher for turn-in FATEs)
            instance.insert_task(
                ClientId::default(),
                ObjectId::default(),
                Duration::ZERO,
                QueuedTaskData::EndFate { fate_id },
            );
        }
    }
}

/// How the client is told of FATEs, as retail tells it (Bob's capture 76e7c0c8, four zone-ins with 2 to 7 FATEs each
/// and FATEs appearing while he was there):
///
/// * coming into a zone, it gets only each FATE's `CreateFateContext` (`fate_listed`); it then asks after each
///   (ClientTrigger 816, then an 810 per FATE) and is answered (`fate_state_answer`);
/// * a FATE that appears is announced (`fate_appears`), and the client asks after that one too.
///
/// Kawari sent everything at once and answered nothing; the client asked all the same (five 810s unanswered as
/// Bob came into Southern Thanalan on `d4f07d2`.)
fn motivation_npc_setup(fate: &FateInstance) -> Option<FromServer> {
    fate.motivation_npc.map(|(object_id, position)| {
        FromServer::ActorControlSelf(ActorControlCategory::SetupMotivationNpc {
            fate_id: fate.fate_id,
            motivation_npc: object_id,
            unk1: 2175,
            x: position.0.x,
            y: position.0.y,
            z: position.0.z,
        })
    })
}

/// A FATE of the zone a player has come into: its context alone (retail: ActorControlSelf 2356 `[fate]` with the
/// ZoneInit, one per FATE.)
pub fn fate_listed(fate: &FateInstance) -> Vec<FromServer> {
    vec![FromServer::ActorControlSelf(
        ActorControlCategory::CreateFateContext {
            fate_id: fate.fate_id,
            is_bonus: 0,
        },
    )]
}

/// The answer to the client asking after a FATE (ClientTrigger 810, `RequestFateState`), 0.05 to 0.1 s later on
/// retail: its times if it runs (the 24-byte `UnkFate`), its state (ActorControlSelf 2353 `[fate, state]`), its
/// start NPC if it has one (2359), and 2370 `[fate]`.
pub fn fate_state_answer(fate: &FateInstance, viewer: ObjectId) -> Vec<FromServer> {
    let mut answer = Vec::new();
    if fate.fate_state == FateState::Running {
        answer.push(FromServer::PacketSegment(
            fate.create_unk_fate_packet(),
            viewer,
        ));
    }
    answer.push(FromServer::ActorControlSelf(fate.create_fate_init_ac()));
    answer.extend(motivation_npc_setup(fate));
    answer.push(FromServer::ActorControlSelf(
        ActorControlCategory::FateUpdateTargetableStatus {
            fate_id: fate.fate_id,
        },
    ));
    answer
}

/// A FATE appearing while the player is in the zone, as retail announced those in the capture: ActorControl (not
/// Self) 2353 `[fate, 1]`, its times if it runs, its context (2356), ActorControl 2353 with its state, and its
/// start NPC if it has one, all within 0.1 s. The client then asks after it (`fate_state_answer`.)
pub fn fate_appears(fate: &FateInstance, viewer: ObjectId) -> Vec<FromServer> {
    let mut news = vec![FromServer::ActorControl(
        viewer,
        ActorControlCategory::FateInit {
            fate_id: fate.fate_id,
            fate_state: FateState::Unk1,
        },
    )];
    if fate.fate_state == FateState::Running {
        news.push(FromServer::PacketSegment(
            fate.create_unk_fate_packet(),
            viewer,
        ));
    }
    news.extend(fate_listed(fate));
    news.push(FromServer::ActorControl(viewer, fate.create_fate_init_ac()));
    news.extend(motivation_npc_setup(fate));
    news
}

/// A FATE's change of state to everyone in the instance, as retail tells it: ActorControl 2353 `[fate, state]`, not
/// ActorControlSelf (which it keeps for the answer to the client's asking): 5 and 7, or 6 and 8, then 10 and 0 at
/// FATE 555's two ends, as 1 and 4 where it appeared.
pub fn tell_fate_state(
    network: &mut NetworkState,
    instance: &Instance,
    fate_id: u32,
    fate_state: FateState,
) {
    for (player, actor) in &instance.actors {
        if matches!(actor, NetworkedActor::Player { .. }) {
            network.send_to_by_actor_id(
                *player,
                FromServer::ActorControl(
                    *player,
                    ActorControlCategory::FateInit {
                        fate_id,
                        fate_state,
                    },
                ),
                DestinationNetwork::ZoneClients,
            );
        }
    }
}

/// Sends a player one of the lists above.
pub fn tell_of_fate(network: &mut NetworkState, to: ObjectId, messages: Vec<FromServer>) {
    for message in messages {
        network.send_to_by_actor_id(to, message, DestinationNetwork::ZoneClients);
    }
}

/// `fate_listed` to a player coming into the zone.
pub fn inform_fate_spawn(network: &mut NetworkState, from_actor_id: ObjectId, fate: &FateInstance) {
    tell_of_fate(network, from_actor_id, fate_listed(fate));
}

/// `fate_appears` to every player in the instance.
pub fn inform_fate_spawn_globally(
    instance: &mut Instance,
    network: &mut NetworkState,
    fate: &FateInstance,
) {
    for actor in instance
        .actors
        .iter()
        .filter(|x| matches!(x.1, NetworkedActor::Player { .. }))
        .map(|x| *x.0)
    {
        tell_of_fate(network, actor, fate_appears(fate, actor));
    }
}

pub fn internally_start_fate(instance: &mut Instance, fate_id: u32) {
    {
        let Some(fate) = instance.find_fate_by_id_mut(fate_id) else {
            return;
        };

        fate.fate_state = FateState::Running;
        fate.start_timestamp = timestamp_secs();
        fate.runs_since = Some(Instant::now());
    }

    ends_after(instance, fate_id, fate_schedule::time_limit(fate_id));
}

/// When a FATE ends if nothing ends it before: its time limit once it runs, `fate_schedule::WAITS_FOR_ITS_START` while
/// it waits for someone to talk to its start NPC. Whatever end was waiting for it is dropped.
pub fn ends_after(instance: &mut Instance, fate_id: u32, after: Duration) {
    instance.queued_tasks.retain(
        |task| !matches!(task.data, QueuedTaskData::EndFate { fate_id: other } if other == fate_id),
    );
    instance.insert_task(
        ClientId::default(),
        ObjectId::default(),
        after,
        QueuedTaskData::EndFate { fate_id },
    );
}

/// A FATE that has just come: it runs, or gets ready first (`fate_schedule::prologue`), or waits for someone to talk to
/// its start NPC.
pub fn gets_going(instance: &mut Instance, fate_id: u32) {
    let Some(fate) = instance.find_fate_by_id_mut(fate_id) else {
        return;
    };
    if fate.fate_state == FateState::Running {
        internally_start_fate(instance, fate_id);
    } else if let Some(ready) = fate_schedule::prologue(fate_id, fastrand::f32()) {
        instance.insert_task(
            ClientId::default(),
            ObjectId::default(),
            ready,
            QueuedTaskData::BeginFate { fate_id },
        );
    } else {
        ends_after(instance, fate_id, fate_schedule::WAITS_FOR_ITS_START);
    }
}

/// A FATE that was getting ready runs (`QueuedTaskData::BeginFate`): its times, then its state 4 to everyone (retail's
/// ActorControl 2353, 0.05 to 0.1 s after them.)
pub fn begin_fate(network: &mut NetworkState, instance: &mut Instance, fate_id: u32) {
    if !instance
        .find_fate_by_id_mut(fate_id)
        .is_some_and(|fate| fate.fate_state == FateState::Preparing)
    {
        return;
    }
    internally_start_fate(instance, fate_id);
    let Some(times) = instance
        .find_fate_by_id_mut(fate_id)
        .map(|fate| fate.create_unk_fate_packet())
    else {
        return;
    };
    network.send_to_instance(
        ObjectId::default(),
        instance,
        FromServer::PacketSegment(times, ObjectId::default()),
        DestinationNetwork::ZoneClients,
    );
    tell_fate_state(network, instance, fate_id, FateState::Running);
    fate_cast::begins(network, instance, fate_id, Instant::now());
}

/// Move a FATE from Preparing to Running.
pub fn start_fate(network: &mut NetworkState, instance: &mut Instance, fate_id: u32) {
    internally_start_fate(instance, fate_id);
    fate_cast::begins(network, instance, fate_id, Instant::now());

    let fate_init_ac;
    let fate_unk_packet;
    let motivation_npc;
    {
        let Some(fate) = instance.find_fate_by_id_mut(fate_id) else {
            return;
        };

        fate_init_ac = fate.create_fate_init_ac();
        fate_unk_packet = fate.create_unk_fate_packet();
        motivation_npc = fate.motivation_npc.map(|x| x.0);
    }

    network.send_to_instance(
        ObjectId::default(),
        instance,
        FromServer::ActorControlSelf(fate_init_ac),
        DestinationNetwork::ZoneClients,
    );

    network.send_to_instance(
        ObjectId::default(),
        instance,
        FromServer::PacketSegment(fate_unk_packet, Default::default()),
        DestinationNetwork::ZoneClients,
    );

    if let Some(motivation_npc) = motivation_npc {
        network.send_to_instance(
            ObjectId::default(),
            instance,
            FromServer::ActorControlSelf(ActorControlCategory::SetCollectionPointNpc {
                fate_id,
                motivation_npc,
            }),
            DestinationNetwork::ZoneClients,
        );
    }
}

/// Move a FATE to Ended.
pub fn ended_fate(fate: &mut FateInstance) {
    fate.fate_state = FateState::Ended;
}

/// Move a FATE to Unk10.
pub fn unk10_fate(fate: &mut FateInstance) {
    fate.fate_state = FateState::Unk10;
}

/// A place of one of the zone's groups of FATEs (`fate_schedule`) is empty: another FATE of the group comes in a while.
pub fn next_fate_comes(instance: &mut Instance, group: usize) {
    instance.insert_task(
        ClientId::default(),
        ObjectId::default(),
        fate_schedule::until_next((fastrand::f32(), fastrand::f32())),
        QueuedTaskData::NextFate { group },
    );
}

/// A FATE has ended: its place is empty (none, for one a GM began that is in no group here.)
pub fn leaves_its_place(instance: &mut Instance, fate_id: u32) {
    let Some(index) = instance
        .fate_groups
        .iter()
        .position(|group| group.fates.contains(&fate_id))
    else {
        return;
    };
    instance.fate_groups[index].last = Some(fate_id);
    next_fate_comes(instance, index);
}

/// The next FATE of a group whose place is still empty (`QueuedTaskData::NextFate`; a GM may have begun one of it
/// meanwhile, whose end brings the next.)
pub fn next_of_group(instance: &Instance, group: usize) -> Option<u32> {
    let there: Vec<u32> = instance.fates.iter().map(|fate| fate.fate_id).collect();
    let group = instance.fate_groups.get(group)?;
    if !group.has_place(&there) {
        return None;
    }
    group.next(&there, |of| fastrand::usize(..of))
}

/// Spawns the specified FATE.
pub fn spawn_fate(
    network: &mut NetworkState,
    game_data: &mut GameData,
    lua: &KawariLua,
    instance: &mut Instance,
    fate_id: u32,
) {
    let Some(new_instance) = FateInstance::new(fate_id, lua.clone(), game_data) else {
        return;
    };
    instance.fates.push(new_instance);
    // One that runs from the first has its times before anyone is told of it (retail's first packets of a FATE
    // carried its start; Kawari's first had none, then a second with it.)
    gets_going(instance, fate_id);
    let fate = instance.fates.last().unwrap().clone();
    inform_fate_spawn_globally(instance, network, &fate);
}

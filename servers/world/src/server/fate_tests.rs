//! FATEs run from start to end in a test world, from their own scripts, drop-ins and timelines: who comes when, where they
//! go, whom they take on, and what is told (Bob's Chronofoil captures d38c4cc8 of 2026-12-30 and e0ec7ded of 2026-12-27;
//! Bob, 2026-12-30: "just add the ability".) Blows are the test's own (so many a second each way): what an action does is
//! the action pipeline's, tested elsewhere.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use kawari::{
    common::FateState,
    common::ObjectId,
    ipc::zone::{ActorControlCategory, ServerZoneIpcData},
};
use parking_lot::Mutex;

use crate::{
    FromServer, GameData,
    lua::KawariLua,
    server::{
        actor::{NetworkedActor, NpcState, NpcTarget, kill_actor},
        fate::{self, FateData, FateInstance, LuaFateTask},
        fate_cast,
        npc_behavior::npc_behavior,
        task::QueuedTaskData,
        test_world::TestWorld,
    },
};

const PLAYER: u32 = 0x1002_FBEF;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A drop-in's battle NPC, as far as a FATE goes.
#[derive(Clone)]
struct Kind {
    base: u32,
    hp: u32,
    hostile: bool,
    display: u32,
    at: [f32; 3],
}

fn kinds(dropin: &str, fate_id: u32) -> HashMap<(u32, u32), Kind> {
    let text = std::fs::read_to_string(root().join("resources/dropins").join(dropin)).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut kinds = HashMap::new();
    for layer in json["layers"].as_array().unwrap() {
        if layer["name"] != format!("FATE_{fate_id:05}") {
            continue;
        }
        for object in layer["objects"].as_array().unwrap() {
            let data = &object["data"];
            let number = |value: &serde_json::Value| value.as_u64().unwrap_or(0) as u32;
            let axis = |axis: &str| object["position"][axis].as_f64().unwrap() as f32;
            assert_eq!(data["nonpop"], true);
            kinds.insert(
                (number(&object["layout_id"]), number(&data["base_id"])),
                Kind {
                    base: number(&data["base_id"]),
                    hp: number(&data["hp"]),
                    hostile: data["hostile"] == true,
                    display: number(&data["display_flags"]),
                    at: [axis("x"), axis("y"), axis("z")],
                },
            );
        }
    }
    kinds
}

/// What a kind does in a second to whom it fights, for the test.
type Blows = fn(u32) -> u32;

struct Sim {
    world: TestWorld,
    game_data: Arc<Mutex<GameData>>,
    kinds: HashMap<(u32, u32), Kind>,
    fate_id: u32,
    tasks: Vec<LuaFateTask>,
    /// Seconds since the FATE appeared, and the real moment that was.
    clock: f32,
    start: Instant,
    due: Vec<(f32, QueuedTaskData)>,
    next_id: u32,
    blows: Blows,
    /// What happened: when, what, whose base.
    log: Vec<(f32, String, u32)>,
    states: Vec<(f32, u8)>,
    ended: Option<bool>,
    /// NpcYells: when, whose, which.
    yells: Vec<(f32, ObjectId, u32)>,
}

impl Sim {
    fn new(script: &str, dropin: &str, fate_id: u32, hears_from: [f32; 3], blows: Blows) -> Self {
        let lua = KawariLua::new();
        let code = std::fs::read(root().join("resources/scripts/fates").join(script)).unwrap();
        lua.0.load(code).exec().unwrap();
        let mut data = FateData {
            lua,
            ..Default::default()
        };
        data.setup();
        assert!(!data.tasks.is_empty(), "{script} sets nothing up");
        let mut world = TestWorld::new();
        // (Near enough to be told of everything, too high a level for any of them to notice.)
        let player = world.player(PLAYER, hears_from);
        if let Some(player) = world.instance.find_actor_mut(player) {
            player.get_common_spawn_mut().level = 99;
        }
        // (Walks straight without a navmesh.)
        world.instance.content_finder_condition_id = 1;
        world.instance.fates.push(FateInstance {
            fate_id,
            fate_state: FateState::Preparing,
            ..Default::default()
        });
        Self {
            world,
            game_data: Arc::new(Mutex::new(GameData::default())),
            kinds: kinds(dropin, fate_id),
            fate_id,
            tasks: data.tasks,
            clock: 0.0,
            start: Instant::now(),
            due: Vec::new(),
            next_id: 0x4006_0000,
            blows,
            log: Vec::new(),
            states: Vec::new(),
            ended: None,
            yells: Vec::new(),
        }
    }

    fn now(&self) -> Instant {
        self.start + Duration::from_secs_f32(self.clock)
    }

    /// The script's tasks as `fate_tick` takes them up.
    fn take_up(&mut self) {
        self.world.instance.fates[0].data.tasks = self.tasks.clone();
        fate::fate_tick(
            self.world.network.clone(),
            &mut self.world.instance,
            self.game_data.clone(),
        );
        self.tasks = self.world.instance.fates[0].data.tasks.clone();
    }

    fn spawn(&mut self, layout: u32, base: u32) -> ObjectId {
        let kind = self
            .kinds
            .iter()
            .find(|((of, kind), _)| *of == layout && (base == 0 || *kind == base))
            .unwrap_or_else(|| panic!("no {layout} of {base} in the drop-in"))
            .1
            .clone();
        self.next_id += 1;
        let id = self.world.enemy(self.next_id, kind.at, kind.hp);
        let timeline = std::fs::read_dir(root().join("resources/timelines"))
            .unwrap()
            .flatten()
            .find(|file| {
                file.file_name()
                    .to_str()
                    .unwrap()
                    .ends_with(&format!("_{}.json", kind.base))
            })
            .map(|file| serde_json::from_str(&std::fs::read_to_string(file.path()).unwrap()));
        if let Some(NetworkedActor::Npc {
            spawn,
            timeline: of,
            ..
        }) = self.world.instance.find_actor_mut(id)
        {
            if let Some(timeline) = timeline {
                let mut timeline: kawari::common::Timeline = timeline.unwrap();
                // Its blows are the test's.
                timeline.rotation = None;
                timeline.autoattack_action_id = 0;
                *of = timeline;
            }
            spawn.common.base_id = kind.base;
            spawn.common.layout_id = layout;
            spawn.common.fate_id = self.fate_id as u16;
            // (The battalion is its BNpcBase's: 0 for the players' side, 4 for monsters.)
            let own = [1152, 1192, 1668, 1672, 2104, 2165].contains(&kind.base);
            spawn.common.battalion = if own { 0 } else { 4 };
            spawn.common.display_flags =
                kawari::ipc::zone::DisplayFlag::from_bits_truncate(kind.display);
            if kind.hostile {
                spawn
                    .character_data_flags
                    .insert(kawari::ipc::zone::CharacterDataFlag::HOSTILE);
            }
        }
        self.log.push((self.clock, "comes".into(), kind.base));
        id
    }

    fn step(&mut self) {
        self.clock += 0.5;
        let now = self.now();
        // What was queued since: due as long after this as it was after its queueing.
        for task in std::mem::take(&mut self.world.instance.queued_tasks) {
            let after = task.point.saturating_duration_since(Instant::now());
            self.due.push((self.clock + after.as_secs_f32(), task.data));
        }
        let mut due: Vec<(f32, QueuedTaskData)> = Vec::new();
        self.due.retain(|(at, data)| {
            let is_due = *at <= self.clock;
            if is_due {
                due.push((*at, data.clone()));
            }
            !is_due
        });
        due.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, task) in due {
            self.does(task, now);
        }

        fate_cast::tick(
            &self.world.network,
            &self.game_data,
            &mut self.world.instance,
            now,
        );
        npc_behavior(
            self.world.network.clone(),
            self.game_data.clone(),
            &mut self.world.instance,
            &mut HashMap::new(),
        );
        self.fight();
        for message in self.world.sent(ObjectId(PLAYER)) {
            match message {
                FromServer::ActorControl(_, ActorControlCategory::FateInit { fate_state, .. }) => {
                    self.states.push((self.clock, fate_state as u8));
                }
                FromServer::PacketSegment(segment, _) => {
                    if let ServerZoneIpcData::NpcYell {
                        object_id,
                        npc_yell_id,
                        ..
                    } = segment.data
                    {
                        self.yells
                            .push((self.clock, object_id.object_id, npc_yell_id));
                    }
                }
                _ => {}
            }
        }
    }

    fn does(&mut self, task: QueuedTaskData, now: Instant) {
        let fate_id = self.fate_id;
        match task {
            QueuedTaskData::FateBringOut {
                layout_id, base_id, ..
            } => {
                let comes = self.world.instance.fates[0]
                    .horde
                    .as_ref()
                    .unwrap()
                    .comes
                    .clone();
                let id = self.spawn(layout_id, base_id);
                if let Some(spot) = comes.spot(&[], |of| fastrand::usize(..of))
                    && let Some(actor) = self.world.instance.find_actor_mut(id)
                {
                    actor.get_common_spawn_mut().position.0 = spot;
                }
                fate_cast::enemy_comes(&mut self.world.instance, id, fate_id, &comes, now);
            }
            QueuedTaskData::FateOwnSideComes { group, index, .. } => {
                let fate = &self.world.instance.fates[0];
                let (side, runs) = (fate.own_side[group].clone(), fate.runs_since);
                let id = self.spawn(side.layouts[index], 0);
                fate_cast::takes_part(
                    &mut self.world.instance,
                    id,
                    fate_id,
                    group,
                    index,
                    &side,
                    runs,
                    now,
                );
            }
            QueuedTaskData::FateOwnSideFalls { layout_id, .. } => {
                fate_cast::own_side_falls(&mut self.world.instance, fate_id, layout_id);
            }
            QueuedTaskData::FateDefeat {
                layout_id, base_id, ..
            } => {
                fate::horde_defeat(&mut self.world.instance, fate_id, layout_id, base_id);
            }
            QueuedTaskData::FateState { state, .. } => {
                self.states.push((self.clock, state as u8));
            }
            // As the server ends one: what `EndFate` does with a side of its own.
            QueuedTaskData::EndFate { .. } if self.ended.is_none() => {
                self.ended = Some(self.world.instance.fates[0].progress >= 100);
                self.world.instance.fates.clear();
                self.log.push((self.clock, "ends".into(), 0));
                fate_cast::ends(&mut self.world.instance, fate_id, now);
                self.world.instance.fates_clearing.insert(fate_id);
                self.due.push((
                    self.clock + fate::OWN_SIDE_LEAVES_AFTER.as_secs_f32(),
                    QueuedTaskData::FateEnemiesLeave { fate_id },
                ));
            }
            QueuedTaskData::FateEnemiesLeave { .. } => {
                crate::server::remove_fate_enemies(
                    &self.world.network,
                    &mut self.world.instance,
                    fate_id,
                );
            }
            QueuedTaskData::DeadFadeOut { actor_id, .. } => {
                self.world
                    .network
                    .lock()
                    .remove_actor(&mut self.world.instance, actor_id);
            }
            _ => {}
        }
    }

    /// Those within reach of whom they fight hurt them.
    fn fight(&mut self) {
        let mut blows = Vec::new();
        for (id, actor) in &self.world.instance.actors {
            let NetworkedActor::Npc {
                state,
                spawn,
                navmesh_target: Some(NpcTarget::Actor(target)),
                ..
            } = actor
            else {
                continue;
            };
            if *state != NpcState::Hate {
                continue;
            }
            if let Some(other) = self.world.instance.find_actor(*target)
                && spawn.common.position.0.distance(other.position().0) <= 5.0
            {
                blows.push((*id, *target, (self.blows)(spawn.common.base_id) / 2));
            }
        }
        for (from, to, hurt) in blows {
            let Some(NetworkedActor::Npc { spawn, enmity, .. }) =
                self.world.instance.find_actor_mut(to)
            else {
                continue;
            };
            if spawn.common.health_points == 0 {
                continue;
            }
            *enmity.entry(from).or_insert(0) += hurt.max(1);
            spawn.common.health_points = spawn.common.health_points.saturating_sub(hurt);
            if spawn.common.health_points == 0 {
                let base = spawn.common.base_id;
                self.log.push((self.clock, "falls".into(), base));
                kill_actor(self.world.network.clone(), &mut self.world.instance, to);
            }
        }
    }

    /// It runs, after `ready` seconds of getting ready.
    fn begins(&mut self, ready: f32) {
        self.take_up();
        while self.clock < ready {
            self.step();
        }
        let now = self.now();
        fate::begin_fate(
            &mut self.world.network.lock(),
            &mut self.world.instance,
            self.fate_id,
        );
        // (By the test's clock.)
        self.world.instance.fates[0].runs_since = Some(now);
        self.take_up();
    }

    fn of(&self, what: &str, bases: &[u32]) -> Vec<f32> {
        self.log
            .iter()
            .filter(|(_, of, base)| of == what && bases.contains(base))
            .map(|(at, ..)| *at)
            .collect()
    }

    fn fighting(&self, bases: &[u32]) -> usize {
        self.world
            .instance
            .actors
            .values()
            .filter(|actor| {
                matches!(actor, NetworkedActor::Npc { state, spawn, .. }
                    if *state == NpcState::Hate && bases.contains(&spawn.common.base_id))
            })
            .count()
    }

    /// Who is there still, for a failure's message.
    fn who(&self) -> String {
        self.world
            .instance
            .actors
            .iter()
            .filter_map(|(id, actor)| match actor {
                NetworkedActor::Npc {
                    state,
                    spawn,
                    navmesh_target,
                    enmity,
                    ..
                } => Some(format!(
                    "{} {state:?} at {} {navmesh_target:?} {enmity:?} {:?}\n",
                    spawn.common.base_id,
                    spawn.common.position.0,
                    self.world.instance.fate_cast.get(id)
                )),
                _ => None,
            })
            .collect()
    }

    fn here(&self) -> usize {
        self.world
            .instance
            .actors
            .values()
            .filter(|actor| matches!(actor, NetworkedActor::Npc { .. }))
            .count()
    }
}

/// FATE 487: the guards run in, twelve enemies come three at a time from 75 yalms off, nobody can reach them on their way,
/// each takes on a guard at its end and all four guards turn on it; with the twelfth it's completed, the guards run off
/// and its state 0 comes with the last of them gone.
#[test]
fn guards_and_enemies_who_come_from_afar_fight_it_out() {
    const ENEMIES: [u32; 3] = [721, 722, 723];
    let mut sim = Sim::new(
        "004/Fate_00487.lua",
        "roc_r1f1_planmap.json",
        487,
        [-100.0, 215.0, 450.0],
        |base| {
            if base == 1668 { 60 } else { 90 }
        },
    );
    sim.begins(6.5);
    assert_eq!(sim.of("comes", &[1672]).len(), 1);
    for _ in 0..4 {
        sim.step();
    }
    assert_eq!(sim.of("comes", &[1668]).len(), 4);
    assert_eq!(sim.of("comes", &ENEMIES).len(), 3);
    // On their way nobody can reach them.
    assert_eq!(sim.world.instance.untargetable_npcs.len(), 4); // (and the guards' leader)
    let began = sim.clock;
    while sim.fighting(&ENEMIES) == 0 {
        sim.step();
        assert!(sim.clock < 60.0, "they never got there");
    }
    // Retail: 12.9 to 18.5 s after they came (two seconds before this.)
    let took = sim.clock - began + 2.0;
    assert!((12.0..=19.0).contains(&took), "{took}");
    sim.step();
    sim.step();
    assert_eq!(sim.fighting(&[1668]), 4);
    while sim.ended.is_none() {
        sim.step();
        assert!(sim.clock < 900.0, "{:?}", sim.log);
        // Never more than three at once.
        let up = sim.of("comes", &ENEMIES).len() - sim.of("falls", &ENEMIES).len();
        assert!(up <= 3, "{up}");
    }
    assert_eq!(sim.ended, Some(true));
    assert_eq!(sim.of("comes", &ENEMIES).len(), 12);
    assert_eq!(sim.of("falls", &ENEMIES).len(), 12);
    let ended = sim.clock;
    while sim.here() > 0 {
        sim.step();
        assert!(
            sim.clock < ended + 60.0,
            "someone never left: {}",
            sim.who()
        );
    }
    sim.step();
    let gone = sim.states.last().unwrap();
    assert_eq!(gone.1, 0);
    // Retail: 19.1 s after its 10.
    assert!(
        (10.0..=30.0).contains(&(gone.0 - ended)),
        "{}",
        gone.0 - ended
    );
}

/// FATE 466: fifteen enemies go for four objects, three and then one more; two guards come to help. Left to themselves
/// long enough the objects fall, and with the last the FATE fails.
#[test]
fn what_a_fate_is_to_keep_whole() {
    let run = |blows: Blows| {
        let mut sim = Sim::new(
            "004/Fate_00466.lua",
            "roc_r1f1_planmap.json",
            466,
            [230.0, 225.0, 310.0],
            blows,
        );
        sim.begins(27.0);
        // There from the first, out of everyone's reach until it began.
        assert_eq!(sim.of("comes", &[2104, 2165]).len(), 5);
        assert_eq!(fate_cast::left_whole(&sim.world.instance, 466), Some(4));
        assert_eq!(sim.world.instance.untargetable_npcs.len(), 1); // (the caller)
        while sim.ended.is_none() {
            sim.step();
            assert!(sim.clock < 900.0, "{:?}", sim.log);
        }
        sim
    };
    // The guards strong enough: all fifteen come and fall.
    let kept = run(|base| match base {
        1668 => 120,
        398 => 10,
        _ => 0,
    });
    assert_eq!(kept.ended, Some(true));
    let (came, fell) = (kept.of("comes", &[398]), kept.of("falls", &[398]));
    assert_eq!((came.len(), fell.len()), (15, 15));
    // The caller's four lines (his last 6.1 s after it began), the guards' as they set off, and their shouts: never two
    // of one within twelve seconds.
    let said = |line: u32| kept.yells.iter().filter(|(.., of)| *of == line).count();
    assert_eq!([1346, 1347, 1348, 1349, 1350].map(said), [1, 1, 1, 1, 2]);
    let shouts: Vec<_> = kept
        .yells
        .iter()
        .filter(|(.., line)| (26..=33).contains(line))
        .collect();
    assert!(!shouts.is_empty());
    for (at, who, _) in &shouts {
        assert!(
            !shouts
                .iter()
                .any(|(other, of, _)| of == who && other > at && other - at < 12.0)
        );
    }
    // Three at first; the next with the third defeated, not before (2.0 s after its fall its Defeated.)
    assert!(came[2] < fell[0] && came[3] > fell[2] + 1.5 && came[5] == came[3]);
    assert!(came[6] > fell[3] + 1.5);
    assert_eq!(kept.of("comes", &[1668]).len(), 2);

    // Too weak: the last object gone, it fails.
    let lost = run(|base| match base {
        1668 => 1,
        398 => 60,
        _ => 0,
    });
    assert_eq!(lost.ended, Some(false));
    assert_eq!(lost.of("falls", &[2104]).len(), 4);
}

/// FATE 227: enemies in threes, whenever the first of three falls; a guard who falls is followed by another.
#[test]
fn a_guard_who_falls_is_followed() {
    let mut sim = Sim::new(
        "002/Fate_00227.lua",
        "sea_s1f1_planmap.json",
        227,
        [75.0, 46.0, 140.0],
        |base| {
            if base == 1152 { 6 } else { 9 }
        },
    );
    sim.begins(9.3);
    while sim.ended.is_none() {
        sim.step();
        assert!(sim.clock < 900.0, "{:?}", sim.log);
    }
    assert_eq!(sim.ended, Some(true));
    let (came, fell) = (sim.of("comes", &[338]), sim.of("falls", &[338]));
    assert_eq!((came.len(), fell.len()), (15, 15));
    assert!(came[3] > fell[0] && came[5] == came[3]);
    let (guards, lost) = (sim.of("comes", &[1152]), sim.of("falls", &[1152]));
    assert!(!lost.is_empty(), "none fell: the test's blows are too weak");
    assert!(guards.len() >= 3 + lost.len() - 1);
}

//! Every scripted quest, quest battle and duty, played through the server's own functions and Lua objects.
//!
//! questkit's simulators play retail's runs to the scripts through stand-ins that take anything; what the server does
//! with the same calls was only seen in game (from 2026-12-09 to 2026-12-23 a duty's script was told of its keys and
//! doors by an ID it doesn't know, and every simulated run passed.) `questkit contract` writes down every hook the
//! simulators called, and here each is called again as the server calls it: any Lua error (a method that isn't there,
//! an argument of another kind) or a hook that does nothing where it did something in the simulator fails.
//! See docs/src/fork/testing.md.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Command, Stdio},
    sync::Arc,
};

use glam::Vec3A;
use kawari::common::{ObjectId, Position};
use mlua::{Lua, MultiValue, Value};
use parking_lot::Mutex;
use serde_json::Value as Json;

use crate::{
    GameData,
    lua::{EffectsBuilder, KawariLua, LuaPlayer, LuaTask},
    server::{
        actor::NetworkedActor,
        director::{ActorInfo, CLOCK_FOR_TESTS, DirectorData, LuaDirectorTask},
        instance::LAST_ACTOR_FOR_TESTS,
        test_world::TestWorld,
    },
    zone_connection::PersistentQuest,
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A state as the server gives every script: its constants and builders, then Global.lua (which `KawariLua::new` only
/// loads outside tests.)
fn new_lua() -> KawariLua {
    let lua = KawariLua::new();
    lua.0.globals().set("WORLD_ID", 1).unwrap();
    lua.0.globals().set("WORLD_NAME", "").unwrap();
    run_file(&lua.0, "resources/scripts/Global.lua").unwrap();
    lua
}

fn run_file(lua: &Lua, path: &str) -> mlua::Result<()> {
    let code = std::fs::read(root().join(path)).map_err(mlua::Error::external)?;
    lua.load(code).set_name(format!("@{path}")).exec()
}

/// The lines of `questkit contract <kind>`, one by one. `None` where there's no Python with lupa to run it, unless
/// `CONTRACT_REQUIRED` says there has to be (CI.)
fn lines(kind: &str) -> Option<impl Iterator<Item = Json>> {
    let required = std::env::var_os("CONTRACT_REQUIRED").is_some();
    let has_lupa = Command::new("python3")
        .args(["-c", "import lupa.lua54"])
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if !has_lupa {
        assert!(!required, "questkit contract needs python3 with lupa");
        eprintln!("skipped: questkit contract needs python3 with lupa (pip install lupa)");
        return None;
    }
    let mut child = Command::new("python3")
        .args(["tools/questkit", "contract", kind])
        // (`CONTRACT_ONLY="27 830"`: only those duties, battles or quests.)
        .args(
            std::env::var("CONTRACT_ONLY")
                .unwrap_or_default()
                .split_whitespace(),
        )
        // (`CONTRACT_ONE_EACH`: of the duties, one run of each script. Every push's; all of them take five minutes.)
        .args(
            std::env::var("CONTRACT_ONE_EACH")
                .ok()
                .filter(|on| !on.is_empty())
                .map(|_| "--one-each"),
        )
        .current_dir(root())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::with_capacity(1 << 20, child.stdout.take().unwrap()).lines();
    Some(std::iter::from_fn(move || match output.next() {
        Some(line) => Some(serde_json::from_str(&line.unwrap()).unwrap()),
        None => {
            assert!(child.wait().unwrap().success(), "questkit contract failed");
            None
        }
    }))
}

fn lua_value(lua: &Lua, value: &Json) -> Value {
    match value {
        Json::Bool(value) => Value::Boolean(*value),
        Json::Number(number) => match number.as_i64() {
            Some(whole) => Value::Integer(whole),
            None => Value::Number(number.as_f64().unwrap()),
        },
        Json::String(text) => Value::String(lua.create_string(text).unwrap()),
        Json::Object(_) => {
            let table = lua.create_table().unwrap();
            for (key, entry) in pairs(value) {
                table
                    .set(lua_value(lua, key), lua_value(lua, entry))
                    .unwrap();
            }
            Value::Table(table)
        }
        _ => Value::Nil,
    }
}

/// A table's entries (`{"t": [[key, value], ...]}`.)
fn pairs(table: &Json) -> impl Iterator<Item = (&Json, &Json)> {
    table["t"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| (&entry[0], &entry[1]))
}

fn number(value: &Json) -> f64 {
    value.as_f64().unwrap_or_default()
}

fn id(value: &Json) -> u32 {
    number(value) as i64 as u32
}

fn list(value: &Json) -> Vec<i32> {
    pairs(value)
        .map(|(_, entry)| number(entry) as i32)
        .collect()
}

/// `onUpdate`'s fourth argument, as the server has it before it makes the script's tables.
fn actor_info(info: &Json) -> HashMap<String, ActorInfo> {
    pairs(info)
        .map(|(key, entry)| {
            let fields: HashMap<&str, &Json> = pairs(entry)
                .filter_map(|(name, value)| Some((name.as_str()?, value)))
                .collect();
            let get = |name: &str| fields.get(name).map_or(0.0, |value| number(value));
            let target = fields.get("target");
            let key = match key {
                Json::String(name) => name.clone(),
                other => id(other).to_string(),
            };
            (
                key,
                ActorInfo {
                    hp: get("hp") as u32,
                    max_hp: get("max_hp") as u32,
                    position: Vec3A::new(get("x") as f32, get("y") as f32, get("z") as f32),
                    rotation: get("rotation") as f32,
                    target_layout: target
                        .and_then(|target| target.as_f64())
                        .map(|layout| layout as u32),
                    target_is_player: target.is_some_and(|target| *target == "player"),
                    has_target: target.is_some(),
                    actor_id: get("id") as u32,
                    target_id: get("target_id") as u32,
                    second_id: get("second_id") as u32,
                    base_id: get("base_id") as u32,
                    class_job: get("class_job") as u8,
                    casting: false,
                    held: false,
                    gauge: Vec::new(),
                },
            )
        })
        .collect()
}

/// `math.random` gives what it gave the simulator's script in the same hook, then its own.
const GIVEN_ROLLS: &str = r#"
ROLLS = {}
local own = math.random
math.random = function(...)
    if #ROLLS > 0 then return table.remove(ROLLS, 1) end
    return own(...)
end
"#;

fn give_rolls(lua: &Lua, line: &Json) {
    let rolls = lua.create_table().unwrap();
    for roll in line["rolls"].as_array().unwrap() {
        rolls.push(lua_value(lua, roll)).unwrap();
    }
    lua.globals().set("ROLLS", rolls).unwrap();
}

/// Every hook of a script's keeps what it fails with in `SCRIPT_ERRORS`.
const KEEP_ERRORS: &str = r#"
SCRIPT_ERRORS = {}
local hooks = {}
for name, own in pairs(_G) do
    if type(own) == "function" and type(name) == "string" and name:match("^on[A-Z]") then hooks[name] = own end
end
for name, own in pairs(hooks) do
    _G[name] = function(...)
        local results = table.pack(pcall(own, ...))
        if not results[1] then
            SCRIPT_ERRORS[#SCRIPT_ERRORS + 1] = tostring(results[2])
            error(results[2], 0)
        end
        return table.unpack(results, 2, results.n)
    end
end
"#;

/// A duty or a quest battle, its script in the instance's director as the server puts it there.
struct Content {
    world: TestWorld,
}

impl Content {
    fn new(script: &str, kind: &str) -> Self {
        let mut world = TestWorld::new();
        let lua = new_lua();
        // Scripts time things by `os.time` too: the run's clock, as the simulator's.
        lua.0
            .globals()
            .set(
                "NOW",
                lua.0
                    .create_function(|_, ()| Ok(CLOCK_FOR_TESTS.get().unwrap_or_default()))
                    .unwrap(),
            )
            .unwrap();
        lua.0
            .load(
                "os.time = function() return math.floor(NOW() + 100000) end \
                 os.clock = function() return NOW() + 100000 end",
            )
            .exec()
            .unwrap();
        let library = match kind {
            "battle" => "Battle",
            _ => "Dungeon",
        };
        run_file(
            &lua.0,
            &format!("resources/scripts/content/lib/{library}.lua"),
        )
        .unwrap();
        run_file(&lua.0, script).unwrap();
        // The server logs a script's error and goes on; here it's kept.
        lua.0.load(KEEP_ERRORS).exec().unwrap();
        lua.0.load(GIVEN_ROLLS).exec().unwrap();
        world.instance.directors.push(DirectorData {
            lua,
            ..Default::default()
        });
        Self { world }
    }

    /// The script's errors since last asked.
    fn errors(&mut self) -> Vec<String> {
        let globals = self.director().lua.0.globals();
        let errors = globals.get("SCRIPT_ERRORS").unwrap();
        let empty = self.director().lua.0.create_table().unwrap();
        globals.set("SCRIPT_ERRORS", empty).unwrap();
        errors
    }

    fn director(&mut self) -> &mut DirectorData {
        &mut self.world.instance.directors[0]
    }

    /// An event object of the duty's, on an actor of its own as every one in the world is.
    fn object(&mut self, base_id: u32) -> ObjectId {
        if let Some(there) = self.world.instance.find_object_by_eobj_id(base_id) {
            return there;
        }
        let actor_id = ObjectId(0x5000_0000 + self.world.instance.actors.len() as u32);
        let object = kawari::ipc::zone::SpawnObject {
            base_id,
            ..Default::default()
        };
        self.world.instance.actors.insert(
            actor_id,
            NetworkedActor::Object {
                object,
                layer_name: String::new(),
            },
        );
        actor_id
    }

    /// One hook, through the function the server calls it with.
    fn hook(&mut self, name: &str, args: &Json) -> Result<(), String> {
        let arg = |n: usize| args.get(n).unwrap_or(&Json::Null);
        match name {
            "onSetup" => self.director().setup(),
            "onCommence" => self.director().commence(),
            "onUpdate" => {
                let health = pairs(arg(1))
                    .map(|(layout, percent)| (id(layout), number(percent) as u32))
                    .collect();
                let player = arg(2).as_f64().map(|percent| percent as u32);
                let info = actor_info(arg(3));
                self.director().update(&health, player, &info);
            }
            "onTimer" => {
                let now = number(arg(1));
                self.director().timer(now);
            }
            "onActorDeath" => {
                let at: HashMap<&str, f64> = pairs(arg(2))
                    .filter_map(|(key, value)| Some((key.as_str()?, number(value))))
                    .collect();
                let axis = |name: &str| at.get(name).copied().unwrap_or_default() as f32;
                let position = Position(Vec3A::new(axis("x"), axis("y"), axis("z")));
                let actor = ObjectId(if arg(3).is_null() { 0 } else { id(arg(3)) });
                self.director().on_actor_death(id(arg(1)), position, actor);
            }
            "onHealthFloor" => self
                .director()
                .on_health_floor(id(arg(1)), ObjectId(id(arg(2)))),
            "onPlayerDeath" => self.director().on_player_death(),
            "onPartyWipe" | "onDutyRecommence" => self.director().call_hook(name),
            "onSceneFinished" => self.director().scene_finished(id(arg(1)) as u16),
            "onGimmickAccessor" => {
                self.object(id(arg(2)));
                self.director()
                    .gimmick_accessor(ObjectId(id(arg(1))), id(arg(2)), &list(arg(3)));
            }
            "onGimmickRect" => self.director().on_gimmick_rect(id(arg(1))),
            // The bar is on the object's actor: the server is told that one.
            "onEventActionCast" => {
                let object = self.object(id(arg(2)));
                self.world
                    .instance
                    .event_action_ended(ObjectId(id(arg(1))), object);
            }
            "onObjectTalk" => {
                self.director()
                    .object_talk(ObjectId(id(arg(1))), ObjectId(id(arg(2))), id(arg(3)));
            }
            "onActorCast" => {
                let target = arg(4).as_f64().map(|x| {
                    let at = Vec3A::new(x as f32, number(arg(5)) as f32, number(arg(6)) as f32);
                    (Position(at), ObjectId(id(arg(7))))
                });
                self.director()
                    .on_actor_cast(id(arg(1)), id(arg(2)), ObjectId(id(arg(3))), target);
            }
            "onActionLanded" => {
                let players = id(arg(3));
                self.director().on_action_landed(
                    id(arg(1)),
                    id(arg(2)),
                    players,
                    ObjectId(id(arg(4))),
                );
            }
            "onActionLandedOnNpcs" => {
                let npcs: Vec<u32> = pairs(arg(3)).map(|(_, npc)| id(npc)).collect();
                self.director().on_action_landed_on_npcs(
                    id(arg(1)),
                    id(arg(2)),
                    &npcs,
                    ObjectId(id(arg(4))),
                );
            }
            "onActionEvaded" => self.director().on_action_evaded(
                id(arg(1)),
                id(arg(2)),
                ObjectId(id(arg(3))),
                ObjectId(id(arg(4))),
            ),
            "onPlayerAction" => self
                .director()
                .on_player_action(ObjectId(id(arg(1))), id(arg(2))),
            "onWalkInFinished" => self
                .director()
                .on_walk_in_finished(ObjectId(id(arg(1))), id(arg(2))),
            "onDirectorTrigger" => self.director().on_director_trigger(
                ObjectId(id(arg(1))),
                id(arg(2)),
                [id(arg(3)), id(arg(4)), id(arg(5))],
            ),
            "onActorGuarded" => self
                .director()
                .on_actor_guarded(id(arg(1)), ObjectId(id(arg(2)))),
            "onContentNpc" => self.director().content_npc(
                ObjectId(id(arg(1))),
                id(arg(2)),
                ObjectId(id(arg(3))),
                &list(arg(4)),
            ),
            other => {
                return Err(format!(
                    "{other} isn't one the server's told of here: add it"
                ));
            }
        }
        Ok(())
    }
}

/// Plays every line of a kind of content; what went wrong, by script.
fn play_content(kind: &str) -> Option<BTreeMap<String, String>> {
    let mut problems = BTreeMap::new();
    let mut content: Option<(String, Content)> = None;
    let mut hooks = 0;
    for line in lines(kind)? {
        if let Some(script) = line["script"].as_str() {
            CLOCK_FOR_TESTS.set(None);
            // What a script spawns has the ID the simulator's had (`Stage::next_actor`), for the runs' lists of them.
            LAST_ACTOR_FOR_TESTS.set(Some(900_000));
            content = Some((
                script.to_string(),
                Content::new(script, line["kind"].as_str().unwrap()),
            ));
            continue;
        }
        let (script, content) = content.as_mut().unwrap();
        let name = line["hook"].as_str().unwrap();
        CLOCK_FOR_TESTS.set(Some(number(&line["at"])));
        content.director().tasks.clear();
        give_rolls(&content.director().lua.0, &line);
        if let Err(problem) = content.hook(name, &line["args"]) {
            problems.insert(format!("{script} {name}"), problem);
        }
        hooks += 1;
        for error in content.errors() {
            problems.entry(format!("{script} {name}")).or_insert(error);
        }
        // A script's rolls and what it's answered can part from the simulator's, an update at a time; what someone
        // did (used, opened, felled, finished) has to come to as much here as it did there.
        let did = content
            .director()
            .tasks
            .iter()
            .filter(|task| !matches!(task, LuaDirectorTask::SendVariables {}))
            .count();
        if (did as f64) < number(&line["did"]) && !matches!(name, "onUpdate" | "onTimer") {
            problems
                .entry(format!("{script} {name}"))
                .or_insert(format!(
                    "did {did} things at {}, {} in the simulator: {}",
                    line["at"], line["did"], line["args"]
                ));
        }
    }
    CLOCK_FOR_TESTS.set(None);
    LAST_ACTOR_FOR_TESTS.set(None);
    assert!(hooks > 0, "questkit contract {kind} called nothing");
    Some(problems)
}

fn report(problems: Option<BTreeMap<String, String>>) {
    let Some(problems) = problems else { return };
    let text: Vec<String> = problems
        .iter()
        .map(|(what, problem)| format!("{what}: {problem}"))
        .collect();
    assert!(
        text.is_empty(),
        "{} problems:\n{}",
        text.len(),
        text.join("\n")
    );
}

#[test]
fn every_duty_s_script_runs_on_the_server() {
    report(play_content("duties"));
}

#[test]
fn every_quest_battle_s_script_runs_on_the_server() {
    report(play_content("battles"));
}

/// A quest script's state for one event, as `LuaEventHandler::new` makes it.
fn quest_state(line: &Json) -> mlua::Result<KawariLua> {
    let lua = new_lua();
    let globals = lua.0.globals();
    let given = line["globals"].as_object().unwrap();
    for (name, value) in given {
        if name != "EVENT_ID" && name != "BASE_ID" {
            globals.set(name.as_str(), lua_value(&lua.0, value))?;
        }
    }
    run_file(&lua.0, line["script"].as_str().unwrap())?;
    for name in ["EVENT_ID", "BASE_ID"] {
        if let Some(value) = given.get(name) {
            globals.set(name, lua_value(&lua.0, value))?;
        }
    }
    let quest: u32 = line["run"].as_str().unwrap().parse().unwrap();
    use mlua::LuaSerdeExt;
    if let Some(entries) = crate::quest_side_talks::entries(quest) {
        globals.set("QUEST_SIDE_TALKS", lua.0.to_value(entries)?)?;
        run_file(&lua.0, "resources/scripts/events/quest/SideTalk.lua")?;
    }
    if let Some(entries) = crate::quest_travel::entries(quest) {
        globals.set("QUEST_TRAVEL", lua.0.to_value(entries)?)?;
        run_file(&lua.0, "resources/scripts/events/quest/Travel.lua")?;
    }
    // (No game here: a script that asks it something is answered as by one with nothing in it.)
    static GAME: std::sync::OnceLock<Arc<Mutex<GameData>>> = std::sync::OnceLock::new();
    globals.set("GAME_DATA", GAME.get_or_init(Default::default).clone())?;
    lua.0.load(GIVEN_ROLLS).exec()?;
    Ok(lua)
}

#[test]
fn every_quest_s_script_runs_on_the_server() {
    let Some(lines) = lines("quests") else { return };
    let mut problems = BTreeMap::new();
    let mut state: Option<(String, KawariLua)> = None;
    let mut seen = HashSet::new();
    for line in lines {
        if let Some(script) = line["script"].as_str() {
            seen.insert(script.to_string());
            state = match quest_state(&line) {
                Ok(lua) => Some((script.to_string(), lua)),
                Err(error) => {
                    problems.insert(script.to_string(), error.to_string());
                    None
                }
            };
            continue;
        }
        let Some((script, lua)) = &state else {
            continue;
        };
        let name = line["hook"].as_str().unwrap();
        let told = &line["state"];
        let mut player = LuaPlayer {
            is_player: true,
            scene_error_code: id(&told["error"]) as u8,
            ..Default::default()
        };
        for (quest, entry) in told["quests"].as_object().unwrap() {
            let mut variables = [0; 6];
            for (n, value) in entry[1].as_array().unwrap().iter().enumerate() {
                variables[n] = id(value) as u8;
            }
            player.player_data.quest.active.0.push(PersistentQuest {
                id: quest.parse().unwrap(),
                sequence: id(&entry[0]) as u8,
                variables,
                accept_class_job: 0,
            });
        }
        if let Some(escort) = told["escort"].as_array() {
            let ambushes = escort[1].as_array().unwrap();
            player.quest_escort = Some((id(&escort[0]), ambushes.iter().map(id).collect()));
            player.quest_escort_at = Some(Position::default());
        }
        give_rolls(&lua.0, &line);
        let result = lua.0.scope(|scope| {
            let object = scope.create_userdata_ref_mut(&mut player)?;
            let mut args = MultiValue::new();
            for arg in line["args"].as_array().unwrap() {
                args.push_back(if *arg == "@" {
                    Value::UserData(object.clone())
                } else if let Some((_, layout)) =
                    pairs(arg).find(|(key, _)| key.as_str() == Some("object_id"))
                {
                    // Whoever it was done to: an ObjectTypeId, as the server gives it.
                    Value::UserData(lua.0.create_userdata(kawari::common::ObjectTypeId {
                        object_id: ObjectId(id(layout)),
                        object_type: kawari::common::ObjectTypeKind::EObjOrNpc,
                    })?)
                } else {
                    lua_value(&lua.0, arg)
                });
            }
            let hook: mlua::Function = lua.0.globals().get(name)?;
            hook.call::<()>(args)
        });
        let what = format!("{script} {name}");
        if let Err(error) = result {
            problems.entry(what).or_insert(error.to_string());
            continue;
        }
        let scenes: Vec<u32> = player
            .queued_tasks
            .iter()
            .filter_map(|task| match task {
                LuaTask::PlayScene { scene, .. } => Some(*scene as u32),
                _ => None,
            })
            .collect();
        let there: Vec<u32> = line["scenes"].as_array().unwrap().iter().map(id).collect();
        if scenes == there && player.queued_tasks.is_empty() == (number(&line["did"]) <= 0.0) {
            continue;
        }
        // One that goes by what the player wears or carries took the way of one with nothing on: the rest of the event
        // is the other's.
        let asks = std::fs::read_to_string(root().join(script)).unwrap();
        if !asks.contains("player.inventory") {
            problems.entry(what).or_insert(format!(
                "played scenes {scenes:?} and did {} things, {there:?} and {} in the simulator: {} {}",
                player.queued_tasks.len(),
                line["did"],
                line["args"],
                line["state"]
            ));
        }
        state = None;
    }
    assert!(!seen.is_empty(), "questkit contract quests called nothing");
    report(Some(problems));
}

/// Every script under `folder` with its path in the repository.
fn scripts(folder: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut folders = vec![
        format!("resources/scripts/{folder}")
            .trim_end_matches('/')
            .to_string(),
    ];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(root().join(&folder)).unwrap().flatten() {
            let path = format!("{folder}/{}", entry.file_name().to_str().unwrap());
            if entry.path().is_dir() {
                folders.push(path);
            } else if path.ends_with(".lua") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// Every constant a script takes from the server exists: `WARP_TYPE_`, `CONDITION_` and the rest are named by the
/// server's own enums, which an upstream merge renames (`WarpType::Unk5` became `Revive` on 2026-12-16), and a name that's
/// gone is nil in Lua, not an error.
#[test]
fn every_constant_a_script_names_exists() {
    let lua = new_lua();
    let mut constants = HashSet::new();
    for pair in lua.0.globals().pairs::<String, Value>() {
        constants.insert(pair.unwrap().0);
    }
    let families = [
        "SERVER_NOTICE_",
        "GM_RANK_",
        "EVENT_TYPE_",
        "HANDLER_TYPE_",
        "CURRENCY_",
        "CRYSTAL_",
        "DAMAGE_TYPE_",
        "CONDITION_",
        "TERRITORY_INTENDED_USE_",
        "WARP_TYPE_",
        "PLAYER_VISIBILITY_",
        "PREPARE_ZONING_FLAG_",
    ];
    let mut missing = Vec::new();
    for script in scripts("") {
        let text = std::fs::read_to_string(root().join(&script)).unwrap();
        let code: String = text
            .lines()
            .map(|line| line.split("--").next().unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n");
        for word in code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            // (Not one the script names itself.)
            if families.iter().any(|family| word.starts_with(family))
                && !constants.contains(word)
                && !code.contains(&format!("{word} ="))
            {
                missing.push(format!("{script}: {word}"));
            }
        }
    }
    missing.sort();
    missing.dedup();
    assert!(
        missing.is_empty(),
        "the server has no:\n{}",
        missing.join("\n")
    );
}

/// Every action, item and gathering script runs for a player and for an NPC, and gives back its effects.
#[test]
fn every_action_s_script_runs_on_the_server() {
    let mut problems = BTreeMap::new();
    let mut ran = 0;
    for folder in ["actions", "items", "gathering"] {
        for script in scripts(folder) {
            // (The list of gathering's actions, which `Init.lua` runs.)
            if script.ends_with("/Actions.lua") {
                continue;
            }
            let stem = script.rsplit('/').next().unwrap().trim_end_matches(".lua");
            let action: u32 = stem
                .rsplit('_')
                .next()
                .and_then(|number| number.parse().ok())
                .unwrap_or_default();
            for (is_player, combo) in [(true, false), (true, true), (false, false)] {
                let lua = new_lua();
                lua.0
                    .globals()
                    .set("GAME_DATA", Arc::new(Mutex::new(GameData::default())))
                    .unwrap();
                let mut player = LuaPlayer {
                    is_player,
                    current_level: 50,
                    hp: 1000,
                    max_hp: 1000,
                    mp: 10000,
                    max_mp: 10000,
                    ..Default::default()
                };
                let result = run_file(&lua.0, &script).and_then(|()| {
                    let Ok(run) = lua.0.globals().get::<mlua::Function>("doAction") else {
                        return Ok(());
                    };
                    ran += 1;
                    lua.0.scope(|scope| {
                        let player = scope.create_userdata_ref_mut(&mut player)?;
                        if folder == "items" {
                            run.call::<EffectsBuilder>((player, action))?;
                        } else {
                            run.call::<EffectsBuilder>((player, combo, action))?;
                        }
                        Ok(())
                    })
                });
                if let Err(error) = result {
                    problems.entry(script.clone()).or_insert(error.to_string());
                }
            }
        }
    }
    assert!(ran > 1000, "only {ran} ran");
    report(Some(problems));
}

/// Every FATE's script sets up and hears of a death.
#[test]
fn every_fate_s_script_runs_on_the_server() {
    for script in scripts("fates") {
        let lua = new_lua();
        run_file(&lua.0, &script).unwrap();
        lua.0.load(KEEP_ERRORS).exec().unwrap();
        let mut fate = crate::server::fate::FateData {
            lua,
            ..Default::default()
        };
        fate.setup();
        // (An option it doesn't know fails the call, and with it the rest of `onSetup`.)
        assert!(!fate.tasks.is_empty(), "{script} sets nothing up");
        fate.on_actor_death();
        let errors: Vec<String> = fate.lua.0.globals().get("SCRIPT_ERRORS").unwrap();
        assert!(errors.is_empty(), "{script}: {errors:?}");
    }
}

/// Bob, 2026-12-28, on a Samurai at 50 in Master Musosai's quest battle: "something doesn't feel right about these
/// samurai actions … you should have comparison with retail". What each of its actions does by level: potencies, the
/// share of them the damage shows as its combo's and its side's, Kenki, Sen, Meditation and the buffs' strength. The
/// numbers at 50 are his Chronofoil captures' of 2026-12-27 (5f05f877, df31880a and 60bb0f75), the others the game's own
/// tooltips'.
#[test]
fn the_samurai_as_retail_s_by_level() {
    use crate::StatusEffects;
    use crate::lua::{GaugeField, GaugeOp};
    use crate::server::TargetSide;
    use kawari::ipc::zone::TargetEffectKind;

    const MEIKYO: u16 = 1233;
    let run = |script: &str, level: u8, combo: bool, side: TargetSide, statuses: &[(u16, u16)]| {
        let lua = new_lua();
        lua.0
            .globals()
            .set("GAME_DATA", Arc::new(Mutex::new(GameData::default())))
            .unwrap();
        // Damage as its potency.
        lua.0
            .load("function physicalDamage(player, potency) return potency end")
            .exec()
            .unwrap();
        let mut status_effects = StatusEffects::default();
        for (status, param) in statuses {
            status_effects.add(*status, *param, 20.0, ObjectId(1));
        }
        let mut player = LuaPlayer {
            is_player: true,
            current_level: level,
            target_side: Some(side),
            status_effects,
            ..Default::default()
        };
        run_file(&lua.0, &format!("resources/scripts/actions/{script}.lua")).unwrap();
        let run: mlua::Function = lua.0.globals().get("doAction").unwrap();
        lua.0
            .scope(|scope| {
                let player = scope.create_userdata_ref_mut(&mut player)?;
                run.call::<EffectsBuilder>((player, combo))
            })
            .unwrap()
    };
    let damage = |effects: &EffectsBuilder| {
        effects
            .effects
            .iter()
            .find_map(|effect| match effect.0 {
                TargetEffectKind::Damage {
                    amount,
                    bonus_percent,
                    ..
                } => Some((amount, bonus_percent)),
                _ => None,
            })
            .unwrap()
    };
    let buff = |effects: &EffectsBuilder| {
        effects.effects.iter().find_map(|effect| match effect.0 {
            TargetEffectKind::GainEffectSelf {
                effect_id,
                unk1,
                duration,
                ..
            } => Some((effect_id, unk1 as i8, duration)),
            _ => None,
        })
    };
    let kenki = |effects: &EffectsBuilder| {
        effects
            .gauge_ops
            .iter()
            .map(|op| match op {
                GaugeOp::Add(GaugeField::Kenki, amount) => *amount,
                _ => 0,
            })
            .sum::<i16>()
    };
    use TargetSide::{Flank, Front, Rear};
    let none: &[(u16, u16)] = &[];

    // At 50, as retail's: potency and the bonus byte.
    for (script, combo, side, wanted) in [
        ("074/Hakaze_07477", false, Front, (180, 0)),
        ("074/Jinpu_07478", true, Front, (260, 61)),
        ("074/Shifu_07479", true, Front, (260, 61)),
        ("074/Yukikaze_07480", true, Front, (280, 64)),
        ("074/Gekko_07481", true, Front, (310, 67)),
        ("074/Gekko_07481", true, Rear, (360, 72)),
        ("074/Gekko_07481", true, Flank, (310, 67)),
        ("074/Kasha_07482", true, Front, (310, 67)),
        ("074/Kasha_07482", true, Flank, (360, 72)),
        ("074/Mangetsu_07484", true, Front, (120, 16)),
        ("074/Jinpu_07478", false, Front, (100, 0)),
        ("074/MidareSetsugekka_07487", false, Front, (620, 0)),
        ("074/Higanbana_07489", false, Front, (200, 0)),
        // (Other jobs' the captures have at their levels, by the same byte.)
        ("000/SnapPunch_00056", false, Flank, (290, 20)),
        ("000/SnapPunch_00056", false, Front, (230, 0)),
        ("000/Demolish_00066", false, Rear, (340, 17)),
        ("022/AeolianEdge_02255", true, Rear, (340, 70)),
        ("022/AeolianEdge_02255", true, Front, (280, 64)),
        ("000/ChaosThrust_00088", true, Rear, (260, 61)),
        ("000/ChaosThrust_00088", true, Front, (220, 54)),
        ("000/ChaosThrust_00088", false, Rear, (140, 28)),
    ] {
        let effects = run(script, 50, combo, side, none);
        assert_eq!(damage(&effects), wanted, "{script} {combo} {side:?}");
        assert_eq!(kenki(&effects), 0, "{script}: no Kenki below 52");
        assert!(
            !effects
                .gauge_ops
                .iter()
                .any(|op| matches!(op, GaugeOp::Add(GaugeField::Meditation, _))),
            "{script}: no Meditation below 80"
        );
    }
    // True North counts from anywhere.
    let anywhere = run("074/Kasha_07482", 50, true, Front, &[(1250, 0)]);
    assert_eq!(damage(&anywhere), (360, 72));
    // And so does every side of one that has none.
    let no_sides = run("074/Kasha_07482", 50, true, TargetSide::Any, none);
    assert_eq!(damage(&no_sides), (360, 72));
    // The damage over time's 45, 50 from 94.
    for (level, potency) in [(50, 45), (94, 50)] {
        let higanbana = run("074/Higanbana_07489", level, false, Front, none);
        assert_eq!(higanbana.periodic[0].amount, potency);
    }
    // Fugetsu 10 % and Fuka -10, 13 from 78.
    for (level, strength) in [(50, 10), (77, 10), (78, 13)] {
        let jinpu = run("074/Jinpu_07478", level, true, Front, none);
        assert_eq!(buff(&jinpu), Some((1298, strength, 40.0)));
        let shifu = run("074/Shifu_07479", level, true, Front, none);
        assert_eq!(buff(&shifu), Some((1299, -strength, 40.0)));
    }
    assert_eq!(buff(&run("074/Jinpu_07478", 50, false, Front, none)), None);
    // Meikyo Shisui: the step whole without its combo, Gekko with Fugetsu, one of its three spent; an Iaijutsu spends none.
    let meikyo = &[(MEIKYO, 3)];
    let gekko = run("074/Gekko_07481", 50, false, Front, meikyo);
    assert_eq!(damage(&gekko), (310, 67));
    assert_eq!(buff(&gekko), Some((1298, 10, 40.0)));
    assert_eq!(gekko.consumed_stacks, [MEIKYO]);
    let hakaze = run("074/Hakaze_07477", 50, false, Front, meikyo);
    assert_eq!(hakaze.consumed_stacks, [MEIKYO]);
    let midare = run("074/MidareSetsugekka_07487", 50, false, Front, meikyo);
    assert!(midare.consumed_stacks.is_empty());
    // Kenki by level.
    for (script, by_level) in [
        ("074/Hakaze_07477", [(52, 0), (61, 0), (62, 5)]),
        ("074/Jinpu_07478", [(52, 0), (61, 0), (62, 5)]),
        ("074/Gekko_07481", [(51, 0), (52, 5), (62, 10)]),
        ("074/Yukikaze_07480", [(51, 0), (52, 10), (62, 15)]),
        ("074/Enpi_07486", [(51, 0), (52, 5), (62, 10)]),
    ] {
        for (level, wanted) in by_level {
            let effects = run(script, level, true, Front, none);
            assert_eq!(kenki(&effects), wanted, "{script} at {level}");
        }
    }
    // Each Iaijutsu's Tsubame-gaeshi has its own status, the other's gone; a Meditation stack from 80.
    let goken = run("074/TenkaGoken_07488", 80, false, Front, &[(4216, 0)]);
    assert_eq!(buff(&goken), Some((3852, 0, 30.0)));
    assert_eq!(goken.consumed_effects, [4216]);
    assert!(
        goken
            .gauge_ops
            .contains(&GaugeOp::Add(GaugeField::Meditation, 1))
    );
}

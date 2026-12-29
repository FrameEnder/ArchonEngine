use std::sync::Arc;

use async_trait::async_trait;
use kawari::{
    common::{HandlerId, HandlerType, ObjectTypeId},
    config::get_config,
    ipc::zone::Condition,
};
use mlua::{Function, Lua};
use parking_lot::Mutex;

use crate::{
    Event, EventHandler, GameData, WorldDatabase, ZoneConnection,
    lua::{KawariLua, LuaPlayer},
};

/// For events implemented in Lua scripts.
#[derive(Debug)]
pub struct LuaEventHandler {
    pub file_name: String,
    lua: KawariLua,
}

impl LuaEventHandler {
    pub fn new(
        id: HandlerId,
        base_id: Option<u32>,
        path: &str,
        game_data: Arc<Mutex<GameData>>,
        args2: Option<u32>,
        database: Arc<Mutex<WorldDatabase>>,
    ) -> Option<Self> {
        let mut lua = KawariLua::new();

        // inject parameters as necessary
        {
            let mut game_data = game_data.lock();
            Self::inject_lua_parameters(id, &mut lua.0, &mut game_data);
        }

        let file_name = get_config().filesystem.locate_script_file(path);

        let result = std::fs::read(&file_name);
        if let Err(err) = result {
            tracing::warn!("Failed to load {}: {:?}", file_name, err);
            return None;
        }
        let file = result.unwrap();

        if let Err(err) = lua
            .0
            .load(file)
            .set_name("@".to_string() + &file_name)
            .exec()
        {
            tracing::warn!("Syntax error in {}: {:?}", file_name, err);
            return None;
        }

        lua.0.globals().set("EVENT_ID", id.0).unwrap();
        if let Some(base_id) = base_id {
            lua.0.globals().set("BASE_ID", base_id).unwrap();
        }
        if let Some(args2) = args2 {
            lua.0.globals().set("ARGS2", args2).unwrap();
        }
        // Whom the quest ends with and the level it asks, for one who comes back below it.
        let end = (id.handler_type() == HandlerType::Quest)
            .then(|| game_data.lock().quest_end(id.0))
            .flatten();
        lua.0.globals().set("GAME_DATA", game_data).unwrap();
        lua.0.globals().set("DATABASE", database).unwrap();

        // What this quest's NPCs say when talked to outside its steps, played when its own script is silent
        // (`quest_side_talks.rs`, `events/quest/SideTalk.lua` after the quest's own script.)
        if id.handler_type() == HandlerType::Quest
            && let Some(entries) = crate::quest_side_talks::entries(id.0 & 0xFFFF)
        {
            Self::load_layer(
                &lua.0,
                "QUEST_SIDE_TALKS",
                entries,
                "events/quest/SideTalk.lua",
                &file_name,
            );
        }

        // The NPCs this quest offers rides with, answered in every sequence the client offers them
        // (`quest_travel.rs`, `events/quest/Travel.lua` after the quest's own script and its side talks.)
        if id.handler_type() == HandlerType::Quest
            && let Some(entries) = crate::quest_travel::entries(id.0 & 0xFFFF)
        {
            Self::load_layer(
                &lua.0,
                "QUEST_TRAVEL",
                entries,
                "events/quest/Travel.lua",
                &file_name,
            );
        }

        if let Some((ends_with, level)) = end {
            Self::load_layer(
                &lua.0,
                "QUEST_END",
                &serde_json::json!({ "actor": ends_with, "level": level }),
                "events/quest/EndLevel.lua",
                &file_name,
            );
        }

        Some(Self { file_name, lua })
    }

    /// Sets `global` to a quest's entries and runs `layer` (`events/quest/Travel.lua`, `SideTalk.lua`), which wraps
    /// the quest script's onTalk, onYield and onReturn to answer what the entries are of.
    fn load_layer(lua: &Lua, global: &str, entries: &serde_json::Value, layer: &str, script: &str) {
        use mlua::LuaSerdeExt;
        let path = get_config().filesystem.locate_script_file(layer);
        let result = lua.to_value(entries).and_then(|table| {
            lua.globals().set(global, table)?;
            let code = std::fs::read(&path).map_err(mlua::Error::external)?;
            lua.load(code).set_name("@".to_string() + &path).exec()
        });
        if let Err(err) = result {
            tracing::warn!("Couldn't load {layer} for {script}: {err:?}");
        }
    }

    /// Injects any applicable Lua parameters from Excel, such as from `Opening`.
    fn inject_lua_parameters(id: HandlerId, lua: &mut Lua, game_data: &mut GameData) {
        let variables = match id.handler_type() {
            HandlerType::Opening => {
                let opening_id = id.0;
                game_data.get_opening_variables(opening_id)
            }
            HandlerType::Quest => {
                let quest_id = id.0;
                game_data.get_quest_variables(quest_id)
            }
            HandlerType::CustomTalk => {
                let ct_id = id.0;
                game_data.get_custom_talk_variables(ct_id)
            }
            // ExitRange Lua script uses AetheryteSystemDefine variables
            HandlerType::Aetheryte | HandlerType::ExitRange => game_data.get_aetheryte_variables(),
            _ => Vec::new(),
        };

        tracing::info!("Variables available in event {id}:");
        for (name, value) in &variables {
            lua.globals().set(&**name, *value).unwrap();
            tracing::info!("- {name}: {value}");
        }
    }
}

impl LuaEventHandler {
    /// Tells a quest script that a battle NPC was defeated, if it cares (by defining `onBNpcKill`.) It gets the
    /// NPC's BNpcBase ID, which is what a quest's ENEMY parameters are (an anole is base 142 but name 120.)
    pub fn on_battle_npc_killed(&self, player: &mut LuaPlayer, base_id: u32, layout_id: u32) {
        let Ok(func) = self.lua.0.globals().get::<Function>("onBNpcKill") else {
            return;
        };

        let result = self.lua.0.scope(|scope| {
            let player = scope.create_userdata_ref_mut(player)?;
            func.call::<()>((base_id, layout_id, player))?;
            Ok(())
        });
        if let Err(err) = result {
            tracing::warn!(
                "Error while calling onBNpcKill in {}: {:?}",
                self.file_name,
                err
            );
        }
    }
}

impl LuaEventHandler {
    /// Tells a quest script a FATE was completed with the player among those who fought in it, if it cares (by
    /// defining `onFateCompleted`). It gets the Fate row, what a quest's FATE parameters are.
    pub fn on_fate_completed(&self, player: &mut LuaPlayer, fate_id: u32) {
        let Ok(func) = self.lua.0.globals().get::<Function>("onFateCompleted") else {
            return;
        };

        let result = self.lua.0.scope(|scope| {
            let player = scope.create_userdata_ref_mut(player)?;
            func.call::<()>((fate_id, player))?;
            Ok(())
        });
        if let Err(err) = result {
            tracing::warn!(
                "Error while calling onFateCompleted in {}: {:?}",
                self.file_name,
                err
            );
        }
    }

    /// Tells a quest script the player is leaving a duty they cleared, if it cares (by defining `onDutyCleared`). It
    /// gets the InstanceContent ID, what a quest's INSTANCEDUNGEON parameters are (Sastasha is 4.)
    pub fn on_duty_cleared(&self, player: &mut LuaPlayer, content_id: u16) {
        let Ok(func) = self.lua.0.globals().get::<Function>("onDutyCleared") else {
            return;
        };

        let result = self.lua.0.scope(|scope| {
            let player = scope.create_userdata_ref_mut(player)?;
            func.call::<()>((content_id, player))?;
            Ok(())
        });
        if let Err(err) = result {
            tracing::warn!(
                "Error while calling onDutyCleared in {}: {:?}",
                self.file_name,
                err
            );
        }
    }
}

#[async_trait]
impl EventHandler for LuaEventHandler {
    async fn on_enter_territory(&self, _event: &Event, player: &mut LuaPlayer) {
        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player_data = scope.create_userdata_ref_mut(player)?;

                let func: Function = self.lua.0.globals().get("onEnterTerritory")?;

                func.call::<()>(player_data)?;

                Ok(())
            })
        };
        if let Err(err) = run_script() {
            tracing::warn!(
                "Syntax error while calling onEnterTerritory in {}: {:?}",
                self.file_name,
                err
            );
        }
    }

    async fn on_enter_trigger(&self, _event: &Event, player: &mut LuaPlayer, arg: u32) {
        // A range walked into again while the enemies it brought out still stand: retail ends the event at once,
        // no scene and nothing brought out or counted again (Bob's Chronofoil captures afa76146 and 2eedad55 of
        // 2026-12-16, quest 53: four of four, EventStart and EventFinish in the same frame.) The script isn't asked.
        if player
            .quest_bnpcs_out
            .iter()
            .any(|(_, range)| *range == arg)
        {
            player.finish_event(Vec::new());
            return;
        }
        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;

                let func: Function = self.lua.0.globals().get("onEnterTrigger")?;

                func.call::<()>((player, arg))?;

                Ok(())
            })
        };

        if let Err(err) = run_script() {
            tracing::warn!(
                "Syntax error while calling onEnterTrigger in {}: {:?}",
                self.file_name,
                err
            );
        }
    }

    async fn on_event_action_cast(&self, _event: &Event, player: &mut LuaPlayer) {
        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;

                let func: Function = self.lua.0.globals().get("onEventActionCast")?;

                func.call::<()>(player)?;

                Ok(())
            })
        };

        if let Err(err) = run_script() {
            tracing::warn!(
                "Syntax error while calling onEventActionCast in {}: {:?}",
                self.file_name,
                err
            );
        }
    }

    async fn on_event_action_interrupted(&self, _event: &Event, player: &mut LuaPlayer) {
        // Optional: a script without it has nothing to play (the server ends the event either way.)
        if !matches!(
            self.lua
                .0
                .globals()
                .get::<mlua::Value>("onEventActionInterrupted"),
            Ok(mlua::Value::Function(_))
        ) {
            return;
        }

        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;

                let func: Function = self.lua.0.globals().get("onEventActionInterrupted")?;

                func.call::<()>(player)?;

                Ok(())
            })
        };

        if let Err(err) = run_script() {
            tracing::warn!(
                "Syntax error while calling onEventActionInterrupted in {}: {:?}",
                self.file_name,
                err
            );
        }
    }

    async fn on_talk(
        &self,
        _event: &Event,
        target_id: ObjectTypeId,
        player: &mut LuaPlayer,
        _connection: &mut ZoneConnection,
    ) {
        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;

                let func: Function = self.lua.0.globals().get("onTalk")?;

                func.call::<()>((target_id, player))?;

                Ok(())
            })
        };
        if let Err(err) = run_script() {
            tracing::warn!(
                "Syntax error while calling onTalk in {}: {:?}",
                self.file_name,
                err
            );
        }
    }

    async fn on_event_item(
        &self,
        _event: &Event,
        item_id: u32,
        target_id: ObjectTypeId,
        worked: bool,
        player: &mut LuaPlayer,
    ) {
        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;
                let func: Function = self.lua.0.globals().get("onEventItem")?;
                func.call::<()>((item_id, target_id, player, worked))?;
                Ok(())
            })
        };
        if let Err(err) = run_script() {
            tracing::warn!(
                "Error while calling onEventItem in {} (does it have one?): {:?}",
                self.file_name,
                err
            );
            // Don't leave the player stuck in the event.
            player.finish_event(Vec::default());
        }
    }

    async fn on_emote(
        &self,
        _event: &Event,
        emote: u32,
        target_id: ObjectTypeId,
        player: &mut LuaPlayer,
    ) {
        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;
                let func: Function = self.lua.0.globals().get("onEmote")?;
                func.call::<()>((emote, target_id, player))?;
                Ok(())
            })
        };
        if let Err(err) = run_script() {
            tracing::warn!(
                "Error while calling onEmote in {} (does it have one?): {:?}",
                self.file_name,
                err
            );
            // Don't leave the player stuck in the event.
            player.finish_event(Vec::default());
        }
    }

    fn takes_action(&self, action: u32, player: &mut LuaPlayer) -> bool {
        let Ok(func) = self.lua.0.globals().get::<Function>("isActionTarget") else {
            return true;
        };
        let asked = self.lua.0.scope(|scope| {
            let player = scope.create_userdata_ref_mut(player)?;
            func.call::<bool>((action, player))
        });
        asked.unwrap_or_else(|err| {
            tracing::warn!(
                "Error while calling isActionTarget in {}: {err:?}",
                self.file_name
            );
            false
        })
    }

    async fn on_action_result(
        &self,
        _event: &Event,
        action: u32,
        target_id: ObjectTypeId,
        player: &mut LuaPlayer,
    ) {
        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;
                let func: Function = self.lua.0.globals().get("onActionResult")?;
                func.call::<()>((action, target_id, player))?;
                Ok(())
            })
        };
        if let Err(err) = run_script() {
            tracing::warn!(
                "Error while calling onActionResult in {} (does it have one?): {:?}",
                self.file_name,
                err
            );
            // Don't leave the player stuck in the event.
            player.finish_event(Vec::default());
        }
    }

    async fn on_yield(
        &self,
        _event: &Event,
        _connection: &mut ZoneConnection,
        scene: u16,
        yield_id: u8,
        results: &[i32],
        player: &mut LuaPlayer,
    ) {
        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;

                let func: Function = self.lua.0.globals().get("onYield")?;

                func.call::<()>((scene, yield_id, results, player))?;

                Ok(())
            })
        };
        if let Err(err) = run_script() {
            tracing::warn!(
                "Syntax error while calling onYield in {}: {:?}",
                self.file_name,
                err
            );
        }
    }

    async fn on_return(
        &self,
        _event: &Event,
        _connection: &mut ZoneConnection,
        scene: u16,
        results: &[i32],
        player: &mut LuaPlayer,
    ) {
        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;

                let func: Function = self.lua.0.globals().get("onReturn")?;

                func.call::<()>((scene, results, player))?;

                Ok(())
            })
        };
        if let Err(err) = run_script() {
            tracing::warn!(
                "Syntax error while calling onReturn in {}: {:?}",
                self.file_name,
                err
            );
        }
    }

    async fn on_nested_event_finished(
        &self,
        event: &Event,
        connection: &mut ZoneConnection,
        nested_event_id: HandlerId,
        results: &[i32],
        player: &mut LuaPlayer,
    ) {
        // A script without upstream's `onNestedEventFinished` is told as the fork's are: `onReturn` with scene 255
        // (`SCENE_RETURNED_FROM_NEST`.)
        if !matches!(
            self.lua
                .0
                .globals()
                .get::<mlua::Value>("onNestedEventFinished"),
            Ok(mlua::Value::Function(_))
        ) {
            self.on_return(event, connection, 255, &[], player).await;
            return;
        }

        let mut run_script = || {
            self.lua.0.scope(|scope| {
                let player = scope.create_userdata_ref_mut(player)?;

                let func: Function = self.lua.0.globals().get("onNestedEventFinished")?;

                func.call::<()>((nested_event_id.handler_type(), results, player))?;

                Ok(())
            })
        };
        if let Err(err) = run_script() {
            tracing::warn!(
                "Syntax error while calling onNestedEventFinished in {}: {:?}",
                self.file_name,
                err
            );
        }
    }

    fn condition(&self) -> Condition {
        self.lua
            .0
            .globals()
            .get("CONDITION")
            .unwrap_or(Condition::OccupiedInQuestEvent)
    }

    fn disable_event_pos_rollback(&self) -> bool {
        self.lua
            .0
            .globals()
            .get("DISABLE_EVENT_POS_ROLLBACK")
            .unwrap_or(false)
    }

    fn continues_after_nested(&self) -> bool {
        self.lua
            .0
            .globals()
            .get("CONTINUES_AFTER_NESTED")
            .unwrap_or(false)
    }
}

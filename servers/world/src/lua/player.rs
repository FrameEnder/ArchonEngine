use std::sync::Arc;

use mlua::{LuaSerdeExt, UserData, UserDataFields, UserDataMethods, Value};
use parking_lot::Mutex;
use physis::{layer::WardDivision, savedata::chardat::CustomizeData};

use crate::{
    GameData, PlayerData, RemakeMode, StatusEffects, ToServer,
    common::adjust_quest_id,
    common::{TerritoryTypeLocation, WarpInfo, WarpTarget},
    inventory::{CrystalKind, CurrencyKind},
    lua::WarpBuilder,
    zone_connection::BaseParameters,
};
use kawari::{
    common::{Position, WarpType},
    ipc::zone::{
        ActorControlCategory, ActorControlSelf, ActorSetPos, EventLogMessage, EventType,
        GrandCompany, OnlineStatus, SceneFlags, ServerNoticeFlags, ServerNoticeMessage,
        ServerZoneIpcData, ServerZoneIpcSegment, WalkInEvent,
    },
    packet::PacketSegment,
};

use super::{LuaTask, LuaZone, QueueSegments, create_ipc_self};

#[derive(Default)]
pub struct LuaPlayer {
    pub player_data: PlayerData,
    pub queued_tasks: Vec<LuaTask>,
    pub zone_data: LuaZone,
    pub status_effects: StatusEffects,
    // TODO: move this into PlayerData
    pub base_parameters: BaseParameters,
    pub current_level: u8,
    /// The error code of the scene that just returned (EventReturnHandler): 0 normally, 50 when the player declined
    /// a yes/no that reports its answer that way (e.g. The Gridanian Envoy's gangplanks; Sapphire, retail captures.)
    pub scene_error_code: u8,
    /// The quest escort this player has out (`spawn_quest_escort`): its layout ID, and the ambushes it has walked
    /// into since it came (`escort_ambush`). Kept by the connection between events; `None` once it falls or is gone.
    pub quest_escort: Option<(u32, Vec<u32>)>,
    /// The effect one of this player's quests has on them (`start_quest_effect`.) Kept by the connection between events.
    pub quest_effect: Option<QuestEffect>,
    /// The enemies this player's quests brought out as they walked into a range and that still stand: each one's
    /// layout ID and the range's. Kept by the connection between events. Retail plays nothing when a range is walked
    /// into again while what it brought out is still there (`events/lua.rs`, `on_enter_trigger`.) Those a kill
    /// brings out (a second wave) are their range's too.
    pub quest_bnpcs_out: Vec<(u32, u32)>,
    /// Where that escort was last heard to be (`FromServer::QuestEscortAt`); `None` until the server has said.
    pub quest_escort_at: Option<Position>,
    /// Whether this is a player (action scripts also run for NPCs, through the same object.)
    pub is_player: bool,
    /// Their HP and MP now and at most, for action and item scripts (potions heal a share of the maximum.)
    pub hp: u32,
    pub max_hp: u32,
    pub mp: u16,
    pub max_mp: u16,
    /// Which side of its target it's on, for action scripts (`player:positional("rear")`), if it's aimed at another.
    pub target_side: Option<crate::server::TargetSide>,
    /// Whether anyone's after it (retail's InCombat), for action scripts (`player.in_combat`.)
    pub in_combat: bool,
    /// Its target's level, for item scripts (a potion that only works up to one.)
    pub target_level: u8,
    /// The item being used is used up with its effect (`player:use_up_item()`, items/Items.lua.)
    pub uses_up_item: bool,
    /// Its class or job (ClassJob row), for action scripts (`player.classjob`.)
    pub classjob: u8,
    /// Its job gauge's counters by name (`JobGauge::named`), for action scripts (`player:gauge("beast")`.)
    pub gauge: Vec<(&'static str, i32)>,
    /// Its target's statuses, how much of its health it has left (1 for all of it), and whether it's casting something that
    /// can be cut short, for action scripts (`player:target_has(181)`, `player.target_health`, `player.target_casting`.)
    pub target_statuses: Vec<u16>,
    pub target_health: f32,
    pub target_casting: bool,
}

/// What a quest has done to the player till it says otherwise (the client's `IsQuestEffect`), such as Sleigh Bells Ring's
/// sleigh: the quest's event ID, and the mount it's on, if it's a ride, which ends with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestEffect {
    pub quest: u32,
    pub mount: Option<u16>,
}

impl QueueSegments for LuaPlayer {
    fn queue_segment(&mut self, segment: PacketSegment<ServerZoneIpcSegment>) {
        self.queued_tasks.push(LuaTask::SendSegment { segment });
    }
}

impl LuaPlayer {
    fn send_message(&mut self, message: &str, param: u8) {
        // This is a completely arbitrary string, so we have to make sure it's the proper size.
        let mut message = message.to_string();
        message.truncate(775);

        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ServerNoticeMessage(
            ServerNoticeMessage {
                message,
                flags: ServerNoticeFlags::from_bits(param).unwrap_or_default(),
            },
        ));

        create_ipc_self(self, ipc, self.player_data.character.actor_id);
    }

    fn give_status_effect(&mut self, effect_id: u16, effect_param: u16, duration: f32) {
        self.queued_tasks.push(LuaTask::GainStatusEffect {
            effect_id,
            effect_param,
            duration,
        });
    }

    pub fn play_scene(&mut self, scene: u16, scene_flags: SceneFlags, params: Vec<u32>) {
        self.queued_tasks.push(LuaTask::PlayScene {
            scene,
            scene_flags,
            params,
        });
    }

    fn set_position(&mut self, position: Position, rotation: f32) {
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::ActorSetPos(ActorSetPos {
            rotation,
            position,
            ..Default::default()
        }));

        create_ipc_self(self, ipc, self.player_data.character.actor_id);
    }

    fn set_festival(&mut self, festival1: u32, festival2: u32, festival3: u32, festival4: u32) {
        let ipc =
            ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                category: ActorControlCategory::SetFestival {
                    festival1,
                    festival2,
                    festival3,
                    festival4,
                },
            }));

        create_ipc_self(self, ipc, self.player_data.character.actor_id);
    }

    fn unlock(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::Unlock { id });
    }

    fn unlock_all(&mut self) {
        self.queued_tasks.push(LuaTask::UnlockAll {});
    }

    fn set_speed(&mut self, speed: u16) {
        let ipc =
            ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                category: ActorControlCategory::Flee { speed },
            }));

        create_ipc_self(self, ipc, self.player_data.character.actor_id);
    }

    fn toggle_wireframe(&mut self) {
        let ipc =
            ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                category: ActorControlCategory::ToggleWireframeRendering(),
            }));

        create_ipc_self(self, ipc, self.player_data.character.actor_id);
    }

    fn unlock_aetheryte(&mut self, unlocked: u32, id: u32) {
        self.queued_tasks.push(LuaTask::UnlockAetheryte {
            id,
            on: unlocked == 1,
        });
    }

    fn set_remake_mode(&mut self, mode: RemakeMode) {
        self.queued_tasks.push(LuaTask::SetRemakeMode(mode));
    }

    fn begin_log_out(&mut self) {
        self.queued_tasks.push(LuaTask::BeginLogOut);
    }

    pub fn finish_event(&mut self, nested_args: Vec<i32>) {
        self.queued_tasks.push(LuaTask::FinishEvent { nested_args });
    }

    /// Whether the event's script has so far done nothing but end it (or nothing at all). The end is taken back
    /// when so, for something to be played in its place: a quest NPC's line when the quest's script has none for
    /// them (`events/quest/SideTalk.lua`).
    pub fn event_unanswered(&mut self) -> bool {
        let unanswered = self
            .queued_tasks
            .iter()
            .all(|task| matches!(task, LuaTask::FinishEvent { .. }));
        if unanswered {
            self.queued_tasks.clear();
        }
        unanswered
    }

    /// Opens the gathering window of the node being talked to.
    pub fn open_gathering_window(&mut self) {
        self.queued_tasks.push(LuaTask::OpenGatheringWindow);
    }

    fn unlock_classjob(&mut self, classjob_id: u8) {
        self.queued_tasks
            .push(LuaTask::UnlockClassJob { classjob_id });
    }

    /// `teleport`: the Teleport spell (retail's warp type 4, which ends the teleport animation), rather than an
    /// aethernet or housing move.
    fn warp_aetheryte(&mut self, aetheryte_id: u32, teleport: bool) {
        self.queued_tasks.push(LuaTask::WarpAetheryte {
            aetheryte_id,
            teleport,
        });
    }

    fn toggle_invisiblity(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleInvisibility {
            invisible: !self.player_data.gm_invisible,
        });
    }

    fn nested_event_packet(&mut self, handler_id: u32, start: bool) {
        self.queued_tasks
            .push(LuaTask::NestedEventPacket { handler_id, start });
    }

    fn set_level(&mut self, level: u16) {
        self.queued_tasks.push(LuaTask::SetLevel { level });
    }

    fn event_notice(&mut self, handler_id: u32, notice_id: u8, args: Vec<u32>) {
        self.queued_tasks.push(LuaTask::EventNotice {
            handler_id,
            notice_id,
            args,
        });
    }

    fn event_log_message(&mut self, handler_id: u32, message_type: u32, params: Vec<u32>) {
        self.queued_tasks.push(LuaTask::EventLogMessage {
            handler_id,
            message_type,
            params,
        });
    }

    fn spawn_quest_battle_npc(&mut self, layout_id: u32) {
        self.queued_tasks
            .push(LuaTask::SpawnQuestBattleNpc { layout_id });
    }

    fn change_weather(&mut self, id: u8) {
        self.queued_tasks
            .push(LuaTask::ToServer(ToServer::ChangeWeather(
                self.player_data.character.actor_id,
                id,
            )));
    }

    pub fn modify_currency(&mut self, id: CurrencyKind, amount: i32, send_client_update: bool) {
        self.queued_tasks.push(LuaTask::ModifyCurrency {
            id,
            amount,
            send_client_update,
        });
    }

    pub fn modify_crystal(&mut self, id: CrystalKind, amount: i32, send_client_update: bool) {
        self.queued_tasks.push(LuaTask::ModifyCrystal {
            id,
            amount,
            send_client_update,
        });
    }

    fn gm_set_orchestrion(&mut self, value: bool, id: u32) {
        self.queued_tasks
            .push(LuaTask::GmSetOrchestrion { value, id });
    }

    fn toggle_orchestrion(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::ToggleOrchestrion { id });
    }

    pub fn add_item(&mut self, id: u32, quantity: i32, send_client_update: bool) {
        self.queued_tasks.push(LuaTask::AddItem {
            id,
            quantity,
            send_client_update,
        });
    }

    fn unlock_content(&mut self, id: u16) {
        self.queued_tasks.push(LuaTask::UnlockContent { id });
    }

    fn unlock_all_content(&mut self) {
        self.queued_tasks.push(LuaTask::UnlockAllContent {});
    }

    fn walk_in_event(&mut self, path_id: u32, speed: u16, pop_range_id: u32) {
        if let Some((position, rotation)) = self.zone_data.cached_pop_ranges.get(&pop_range_id) {
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::WalkInEvent(WalkInEvent {
                path_id,
                rotation: *rotation,
                speed,
                position: *position,
                ..Default::default()
            }));
            create_ipc_self(self, ipc, self.player_data.character.actor_id);
        } else {
            tracing::warn!("Failed to find pop range {pop_range_id} for walk_in_event {path_id}!");
        }
    }

    fn add_exp(&mut self, amount: i32) {
        self.queued_tasks.push(LuaTask::AddExp { amount });
    }

    pub(crate) fn start_event(&mut self, event_id: u32, event_type: EventType, event_arg: u32) {
        self.queued_tasks.push(LuaTask::StartEvent {
            event_id,
            event_type,
            event_arg,
        });
    }

    fn set_inn_wakeup(&mut self, watched: bool) {
        self.queued_tasks.push(LuaTask::SetInnWakeup { watched });
    }

    fn toggle_mount(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::ToggleMount { id });
    }

    fn toggle_glasses_style(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::ToggleGlassesStyle { id });
    }

    fn toggle_glasses_style_all(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleGlassesStyleAll {});
    }

    fn toggle_ornament(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::ToggleOrnament { id });
    }

    fn toggle_ornament_all(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleOrnamentAll {});
    }

    fn unlock_buddy_equip(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::UnlockBuddyEquip { id });
    }

    /// An arcade machine's payout, once the event's finish has gone out (`events/gold_saucer.rs`.)
    pub fn queue_mgp_win(&mut self, machine: u32, mgp: u32) {
        if mgp > 0 {
            self.queued_tasks.push(LuaTask::PayArcade { machine, mgp });
        }
    }

    fn give_companion_barding(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::GiveCompanionBarding { id });
    }

    fn unlock_buddy_equip_all(&mut self) {
        self.queued_tasks.push(LuaTask::UnlockBuddyEquipAll {});
    }

    fn toggle_chocobo_taxi_stand(&mut self, id: u32) {
        self.queued_tasks
            .push(LuaTask::ToggleChocoboTaxiStand { id });
    }

    fn toggle_chocobo_taxi_stand_all(&mut self) {
        self.queued_tasks
            .push(LuaTask::ToggleChocoboTaxiStandAll {});
    }

    /// Whether the player has registered at ChocoboTaxiStand `id` (its event's low 16 bits.)
    fn has_chocobo_taxi_stand(&self, id: u32) -> bool {
        self.player_data.unlock.chocobo_taxi_stands.contains(id)
    }

    fn ride_chocobo_taxi(&mut self, taxi: u32, position: Position, rotation: f32) {
        self.queued_tasks.push(LuaTask::RideChocoboTaxi {
            taxi,
            position,
            rotation,
        });
    }

    fn toggle_caught_fish(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::ToggleCaughtFish { id });
    }

    fn toggle_caught_fish_all(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleCaughtFishAll {});
    }

    fn toggle_caught_spearfish(&mut self, id: u32) {
        self.queued_tasks
            .push(LuaTask::ToggleCaughtSpearfish { id });
    }

    fn toggle_caught_spearfish_all(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleCaughtSpearfishAll {});
    }

    fn toggle_triple_triad_card(&mut self, id: u32) {
        self.queued_tasks
            .push(LuaTask::ToggleTripleTriadCard { id });
    }

    fn toggle_triple_triad_card_all(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleTripleTriadCardAll {});
    }

    fn toggle_adventure(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::ToggleAdventure { id });
    }

    fn toggle_adventure_all(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleAdventureAll {});
    }

    fn toggle_cutscene_seen(&mut self, id: u32, value: bool) {
        self.queued_tasks
            .push(LuaTask::ToggleCutsceneSeen { id, value });
    }

    fn toggle_cutscene_seen_all(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleCutsceneSeenAll {});
    }

    fn toggle_minion(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::ToggleMinion { id });
    }

    /// A minion a quest gives (ToggleMinionUnlock, 271 [minion, 1]); nothing if they have it.
    fn unlock_minion(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::UnlockMinion { id });
    }

    fn toggle_minion_all(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleMinionAll {});
    }

    fn toggle_aether_current(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::ToggleAetherCurrent { id });
    }

    fn toggle_aether_current_all(&mut self) {
        self.queued_tasks.push(LuaTask::ToggleAetherCurrentAll {});
    }

    fn toggle_aether_current_comp_flg_set(&mut self, id: u32) {
        self.queued_tasks
            .push(LuaTask::ToggleAetherCurrentCompFlgSet { id });
    }

    fn toggle_aether_current_comp_flg_set_all(&mut self) {
        self.queued_tasks
            .push(LuaTask::ToggleAetherCurrentCompFlgSetAll {});
    }

    /// The fork's, kept over upstream's warps (2026-12): a pop range of the zone the player is in, by its warp type.
    fn move_to_pop_range(&mut self, id: u32, warp_type: WarpType) {
        self.queued_tasks.push(LuaTask::Warp(WarpInfo {
            target: WarpTarget::PopRangeHere(id),
            warp_type,
            ..Default::default()
        }));
    }

    fn set_hp(&mut self, hp: u32) {
        self.queued_tasks.push(LuaTask::ToServer(ToServer::SetHP(
            self.player_data.character.actor_id,
            hp,
        )));
    }

    fn set_mp(&mut self, mp: u16) {
        self.queued_tasks.push(LuaTask::ToServer(ToServer::SetMP(
            self.player_data.character.actor_id,
            mp,
        )));
    }

    fn start_talk_event(&mut self) {
        self.queued_tasks.push(LuaTask::StartTalkEvent {});
    }

    fn accept_quest(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::AcceptQuest { id });
    }

    fn finish_quest(&mut self, id: u32, optional_item: u32) {
        self.queued_tasks
            .push(LuaTask::FinishQuest { id, optional_item });
    }

    /// A warp's details for its script (`GameData::get_warp_details`): whether the player meets its WarpCondition (the
    /// quests, the class level, the fare in gil), the DefaultTalks shown when they do (`success_event`, before the
    /// question) or don't (`fail_event`), the trip's cutscene and the fare.
    /// The GATEs for the GATE Keepers (`gate.rs`): `current` while one is on (its type, location, GFATE row, the pop
    /// range at its entrance and whether registration is open), `next` the next to begin (the same, and `time`, the
    /// minute it begins, as retail's scene 2 gives it: 18:00:00 for the one beginning at 18:00:01.)
    fn gate_info(&self, lua: &mlua::Lua) -> mlua::Result<mlua::Table> {
        let game_data = match lua.globals().get::<mlua::Value>("GAME_DATA")? {
            mlua::Value::UserData(ud) => ud.borrow::<Arc<Mutex<GameData>>>()?.clone(),
            _ => unreachable!(),
        };
        let now = kawari::common::timestamp_secs() as u64;
        let (current, next) = {
            let mut game_data = game_data.lock();
            (
                crate::gate::Gate::current(&mut game_data, now),
                crate::gate::Gate::next(&mut game_data, now),
            )
        };
        let describe = |gate: &crate::gate::Gate| -> mlua::Result<mlua::Table> {
            let table = lua.create_table()?;
            table.set("kind", gate.row.kind)?;
            table.set("location", gate.row.location)?;
            table.set("row", gate.row.row)?;
            table.set("entrance", gate.row.entrance)?;
            table.set("registering", gate.registering(now))?;
            table.set("time", gate.start - crate::gate::GATE_START_OFFSET)?;
            Ok(table)
        };
        let table = lua.create_table()?;
        if let Some(gate) = current {
            table.set("current", describe(&gate)?)?;
        }
        if let Some(gate) = next {
            table.set("next", describe(&gate)?)?;
        }
        Ok(table)
    }

    fn warp_info(&self, lua: &mlua::Lua, warp_id: u32) -> mlua::Result<mlua::Table> {
        let game_data = match lua.globals().get::<mlua::Value>("GAME_DATA")? {
            mlua::Value::UserData(ud) => ud.borrow::<Arc<Mutex<GameData>>>()?.clone(),
            _ => unreachable!(),
        };
        let details = game_data
            .lock()
            .get_warp_details(warp_id)
            .unwrap_or_default();
        let completed = &self.player_data.quest.completed;
        let quests_done = details.required_quests.is_empty()
            || if details.any_quest {
                details
                    .required_quests
                    .iter()
                    .any(|q| completed.contains(*q))
            } else {
                details
                    .required_quests
                    .iter()
                    .all(|q| completed.contains(*q))
            };
        let gil = self.player_data.inventory.currency.gil.quantity.max(0) as u32;
        let met =
            quests_done && self.current_level as u16 >= details.class_level && gil >= details.gil;
        let table = lua.create_table()?;
        table.set("met", met)?;
        table.set("success_event", details.success_event)?;
        table.set("fail_event", details.fail_event)?;
        table.set("cutscene", details.start_cutscene)?;
        table.set("gil", details.gil)?;
        Ok(table)
    }

    /// Returns the target DefaultTalk event for a given SwitchTalk event.
    /// This takes quest completion into account.
    fn get_switch_talk_target(
        &mut self,
        game_data: mlua::Value,
        switch_talk_id: u32,
    ) -> Option<u32> {
        let game_data = match game_data {
            mlua::Value::UserData(ud) => ud.borrow::<Arc<Mutex<GameData>>>().unwrap().clone(),
            _ => unreachable!(),
        };

        let mut game_data = game_data.lock();

        let subrows = game_data.get_switch_talk_subrows(switch_talk_id);
        // Higher subrows take precedence
        for (_, row) in subrows.iter().rev() {
            let quest0 = adjust_quest_id(row.Quest0);
            let quest1 = adjust_quest_id(row.Quest1);

            let should_check_quest0 = quest0 != 0;
            let should_check_quest1 = quest1 != 0;

            let quest0_completed = self.player_data.quest.completed.contains(quest0);
            let quest1_completed = self.player_data.quest.completed.contains(quest1);

            let quest0_passed = if should_check_quest0 {
                quest0_completed
            } else {
                true
            };
            let quest1_passed = if should_check_quest1 {
                quest1_completed
            } else {
                true
            };

            if quest0_passed && quest1_passed {
                return Some(row.DefaultTalk);
            }
        }

        None
    }

    fn register_for_content(&mut self, content_id: u16) {
        self.queued_tasks
            .push(LuaTask::RegisterForContent { content_id });
    }

    fn quest_sequence(&mut self, id: u32, sequence: u8) {
        self.queued_tasks
            .push(LuaTask::QuestSequence { id, sequence });

        // Keep our copy current, so the rest of the script sees the change.
        if let Some(quest) = self.active_quest_mut(id) {
            quest.sequence = sequence;
        }
    }

    /// Whether this quest (its handler ID, e.g. 65843, or quest ID) is underway.
    pub fn has_active_quest(&mut self, id: u32) -> bool {
        self.active_quest_mut(id).is_some()
    }

    /// Our copy of an active quest.
    fn active_quest_mut(
        &mut self,
        id: u32,
    ) -> Option<&mut crate::zone_connection::PersistentQuest> {
        let adjusted_id = adjust_quest_id(id) as u16;
        self.player_data
            .quest
            .active
            .0
            .iter_mut()
            .find(|quest| quest.id == adjusted_id)
    }

    fn get_quest_variable(&mut self, id: u32, index: u8) -> u8 {
        self.active_quest_mut(id)
            .and_then(|quest| quest.variables.get(index as usize).copied())
            .unwrap_or(0)
    }

    fn set_quest_variable(&mut self, id: u32, index: u8, value: u8) {
        self.queued_tasks
            .push(LuaTask::QuestVariable { id, index, value });

        // Keep our copy current, so the rest of the script sees the change.
        if let Some(quest) = self.active_quest_mut(id)
            && let Some(variable) = quest.variables.get_mut(index as usize)
        {
            *variable = value;
        }
    }

    fn cancel_quest(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::CancelQuest { id });
    }

    fn mark_quest_completed(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::MarkQuestCompleted { id });
    }

    fn incomplete_quest(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::IncompleteQuest { id });
    }

    fn kill(&mut self) {
        self.queued_tasks.push(LuaTask::ToServer(ToServer::Kill(
            self.player_data.character.actor_id,
        )));
    }

    fn set_online_status(&mut self, online_status_id: u8) {
        let ipc =
            ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                category: ActorControlCategory::SetStatusIcon {
                    icon: OnlineStatus::from_repr(online_status_id).unwrap_or_default(),
                },
            }));

        create_ipc_self(self, ipc, self.player_data.character.actor_id);
    }

    fn set_item_level(&mut self, item_level: u32) {
        let ipc =
            ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                category: ActorControlCategory::SetItemLevel { level: item_level },
            }));

        create_ipc_self(self, ipc, self.player_data.character.actor_id);
    }

    fn set_homepoint(&mut self, homepoint: u16) {
        self.queued_tasks.push(LuaTask::SetHomepoint { homepoint });
    }

    fn return_to_homepoint(&mut self) {
        self.queued_tasks.push(LuaTask::ReturnToHomepoint {});
    }

    /// Whether attuning to this aethernet shard is the last its city's aethernet lacks (`GameData::aethernet_extras`:
    /// every other shard of its group is attuned), which opens the aethernet's other destinations.
    fn completes_aethernet(&self, lua: &mlua::Lua, shard: u32) -> mlua::Result<bool> {
        let game_data = match lua.globals().get::<mlua::Value>("GAME_DATA")? {
            mlua::Value::UserData(ud) => ud.borrow::<Arc<Mutex<GameData>>>()?.clone(),
            _ => unreachable!(),
        };
        let groups = game_data.lock().aethernet_extras();
        Ok(last_shard_of_its_group(&groups, shard, |id| {
            self.player_data.aetheryte.unlocked.contains(id)
        }))
    }

    fn has_aetheryte(&self, aetheryte_id: u32) -> bool {
        self.player_data.aetheryte.unlocked.contains(aetheryte_id)
    }

    fn join_content(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::JoinContent { id });
    }

    fn join_quest_battle(&mut self, id: u32, zone_id: u16) {
        self.queued_tasks
            .push(LuaTask::JoinQuestBattle { id, zone_id });
    }

    fn event_action(&mut self, id: u32) {
        self.queued_tasks.push(LuaTask::EventAction { id });
    }

    fn finish_casting_glamour(&mut self) {
        self.queued_tasks.push(LuaTask::FinishCastingGlamour {});
    }

    pub fn resume_event(&mut self, scene: u16, resume_id: u8, params: Vec<u32>) {
        self.queued_tasks.push(LuaTask::ResumeEvent {
            scene,
            resume_id,
            params,
        });
    }

    fn set_duty_exit(&mut self, zone_id: u16, position: Position, rotation: f32) {
        self.queued_tasks.push(LuaTask::SetDutyExit {
            zone_id,
            position,
            rotation,
        });
    }

    /// The fork's, kept over upstream's warps (2026-12) for the scripts that use it: a pop range of another zone.
    fn change_territory_pop_range(&mut self, territory_id: u16, pop_range_id: u32) {
        self.queued_tasks.push(LuaTask::Warp(WarpInfo {
            target: WarpTarget::TerritoryType {
                territory_type_id: territory_id,
                location: TerritoryTypeLocation::PopRange(pop_range_id),
            },
            warp_type: WarpType::Normal,
            ..Default::default()
        }));
    }

    fn warp(&mut self, warp_builder: WarpBuilder) {
        self.queued_tasks.push(LuaTask::Warp(warp_builder.build()));
    }

    /// The fork's, kept over upstream's warps (2026-12) for the scripts that use it (`LuaTask::ChangeTerritory`.)
    fn change_territory(
        &mut self,
        zone_id: u16,
        exit_position: Option<Position>,
        exit_rotation: Option<f32>,
    ) {
        self.queued_tasks.push(LuaTask::ChangeTerritory {
            zone_id,
            exit_position,
            exit_rotation,
        });
    }

    fn remove_cooldowns(&mut self) {
        self.queued_tasks
            .push(LuaTask::ToServer(ToServer::RemoveCooldowns(
                self.player_data.character.actor_id,
            )));
    }

    fn toggle_howto(&mut self, value: bool, id: u32) {
        self.queued_tasks.push(LuaTask::ToggleHowTo { value, id });
    }

    fn send_mailbox_status(&mut self) {
        self.queued_tasks.push(LuaTask::SendMailboxStatus {});
    }

    fn set_grand_company(&mut self, company: GrandCompany) {
        self.queued_tasks.push(LuaTask::SetGrandCompany { company });
    }

    fn set_grand_company_rank(&mut self, rank: u8) {
        self.queued_tasks
            .push(LuaTask::SetGrandCompanyRank { rank });
    }

    fn promote_grand_company(&mut self) {
        self.queued_tasks.push(LuaTask::PromoteGrandCompany);
    }

    fn name_companion(&mut self, scene: u16, yield_id: u8) {
        self.queued_tasks
            .push(LuaTask::NameCompanion { scene, yield_id });
    }

    fn jump(&mut self, name: String) {
        self.queued_tasks.push(LuaTask::ToServer(ToServer::Jump(
            self.player_data.character.actor_id,
            name,
        )));
    }

    fn call(&mut self, name: String) {
        self.queued_tasks.push(LuaTask::ToServer(ToServer::Call(
            self.player_data.character.actor_id,
            name,
        )));
    }

    fn finish_dyeing(&mut self) {
        self.queued_tasks.push(LuaTask::FinishDyeing {});
    }

    fn get_territory_fate_rank(&mut self, game_data: mlua::Value) -> Option<u8> {
        let game_data = match game_data {
            mlua::Value::UserData(ud) => ud.borrow::<Arc<Mutex<GameData>>>().unwrap().clone(),
            _ => unreachable!(),
        };

        let mut game_data = game_data.lock();

        if let Some(row) = game_data.get_fate_progress_ui_row(self.player_data.volatile.zone_id) {
            let fate_count = self.player_data.quest.shared_fates.0[row as usize];
            let rank = game_data.get_fate_rank(row, fate_count);
            return rank;
        }

        None
    }

    fn set_customize(&mut self, customize: CustomizeData) {
        self.queued_tasks.push(LuaTask::SetCustomize { customize });
    }

    fn has_trait(&self, game_data: mlua::Value, trait_id: u32) -> bool {
        let game_data = match game_data {
            mlua::Value::UserData(ud) => ud.borrow::<Arc<Mutex<GameData>>>().unwrap().clone(),
            _ => unreachable!(),
        };

        let mut game_data = game_data.lock();
        // TODO: check quest requirements too

        game_data
            .get_trait_requirements(trait_id)
            .is_some_and(|(level, _quest)| self.current_level >= level)
    }

    fn show_screenimage(&mut self, screen_image: u32) {
        let ipc =
            ServerZoneIpcSegment::new(ServerZoneIpcData::ActorControlSelf(ActorControlSelf {
                category: ActorControlCategory::ShowScreenImage {
                    screen_image,
                    target_actor_id: Default::default(), // TODO: Allow a target?
                },
            }));

        create_ipc_self(self, ipc, self.player_data.character.actor_id);
    }

    fn send_eventlogmessage(&mut self, message_type: u32) {
        let ipc = EventLogMessage {
            message_type,
            ..Default::default()
        }
        .package()
        .unwrap();
        create_ipc_self(self, ipc, self.player_data.character.actor_id);
    }

    pub fn go_to_old_location(&mut self, warp_type: WarpType) {
        self.queued_tasks
            .push(LuaTask::GoToOldLocation { warp_type });
    }
}

/// Whether `shard` is one of a group's shards and every other shard of that group is attuned (`has`.)
pub fn last_shard_of_its_group(
    groups: &[(u8, Vec<u32>, Vec<(u32, u32)>)],
    shard: u32,
    has: impl Fn(u32) -> bool,
) -> bool {
    groups.iter().any(|(_, shards, _)| {
        shards.contains(&shard) && shards.iter().all(|other| *other == shard || has(*other))
    })
}

impl UserData for LuaPlayer {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut(
            "send_message",
            |lua, this, (message, param): (String, Value)| {
                let param: u8 = lua.from_value(param).unwrap_or(0);
                this.send_message(&message, param);
                Ok(())
            },
        );
        methods.add_method_mut(
            "gain_effect",
            |_, this, (effect_id, param, duration): (u16, u16, f32)| {
                this.give_status_effect(effect_id, param, duration);
                Ok(())
            },
        );
        methods.add_method_mut(
            "play_scene",
            |_, this, (scene, scene_flags, params): (u16, u32, Vec<u32>)| {
                this.play_scene(
                    scene,
                    SceneFlags::from_bits(scene_flags).unwrap_or_default(),
                    params,
                );
                Ok(())
            },
        );
        methods.add_method_mut(
            "set_position",
            |lua, this, (position, rotation): (Value, Value)| {
                let position: Position = lua.from_value(position).unwrap();
                let rotation: f32 = lua.from_value(rotation).unwrap();
                this.set_position(position, rotation);
                Ok(())
            },
        );
        methods.add_method_mut(
            "set_festival",
            |_, this, (festival1, festival2, festival3, festival4): (u32, u32, u32, u32)| {
                this.set_festival(festival1, festival2, festival3, festival4);
                Ok(())
            },
        );
        methods.add_method_mut("unlock_aetheryte", |_, this, (unlock, id): (u32, u32)| {
            this.unlock_aetheryte(unlock, id);
            Ok(())
        });
        methods.add_method_mut("unlock", |_, this, action_id: u32| {
            this.unlock(action_id);
            Ok(())
        });
        methods.add_method_mut("unlock_all", |_, this, _: ()| {
            this.unlock_all();
            Ok(())
        });
        methods.add_method_mut("set_speed", |_, this, speed: u16| {
            this.set_speed(speed);
            Ok(())
        });
        methods.add_method_mut("toggle_wireframe", |_, this, _: Value| {
            this.toggle_wireframe();
            Ok(())
        });
        methods.add_method_mut("toggle_invisibility", |_, this, _: Value| {
            this.toggle_invisiblity();
            Ok(())
        });
        methods.add_method_mut(
            "change_territory",
            |lua, this, (zone_id, exit_position, exit_rotation): (u16, Value, Value)| {
                this.change_territory(
                    zone_id,
                    lua.from_value(exit_position).unwrap_or_default(),
                    lua.from_value(exit_rotation).unwrap_or_default(),
                );
                Ok(())
            },
        );
        // Where leaving the duty sends the player (a quest's `onDutyCleared`: Lord of the Inferno's Bowl of Embers sends
        // them on to Camp Drybone, as retail did.)
        methods.add_method_mut(
            "set_duty_exit",
            |lua, this, (zone_id, position, rotation): (u16, Value, Option<f32>)| {
                let position: Position = lua.from_value(position)?;
                this.set_duty_exit(zone_id, position, rotation.unwrap_or_default());
                Ok(())
            },
        );
        methods.add_method_mut("set_remake_mode", |lua, this, mode: Value| {
            let mode: RemakeMode = lua.from_value(mode).unwrap();
            this.set_remake_mode(mode);
            Ok(())
        });
        // Upstream's `WarpBuilder`, or (the fork's, as before upstream's warps of 2026-12, and what upstream's own
        // WarpInnGeneric.lua still passes) a Warp row's number: that warp as it is, nothing hidden.
        methods.add_method_mut("warp", |lua, this, value: Value| {
            match value {
                Value::Integer(warp_id) => this.queued_tasks.push(LuaTask::Warp(WarpInfo {
                    target: WarpTarget::Warp(warp_id as u32),
                    ..Default::default()
                })),
                Value::Number(warp_id) => this.queued_tasks.push(LuaTask::Warp(WarpInfo {
                    target: WarpTarget::Warp(warp_id as u32),
                    ..Default::default()
                })),
                builder => this.warp(<WarpBuilder as mlua::FromLua>::from_lua(builder, lua)?),
            }
            Ok(())
        });
        // The ward chosen at a residential district's zone line (-1 to leave), told to the client after the menu's
        // event ends: the client then makes the jump itself (`events/generic/ExitRange.lua`.)
        methods.add_method_mut("residential_ward_chosen", |_, this, ward: i32| {
            this.queued_tasks
                .push(LuaTask::ResidentialWardChosen { ward });
            Ok(())
        });
        methods.add_method_mut("begin_log_out", |_, this, _: ()| {
            this.begin_log_out();
            Ok(())
        });
        methods.add_method_mut("finish_event", |lua, this, nested_args: Value| {
            this.finish_event(lua.from_value(nested_args).unwrap_or_default());
            Ok(())
        });
        methods.add_method_mut("event_unanswered", |_, this, _: ()| {
            Ok(this.event_unanswered())
        });
        methods.add_method_mut("unlock_classjob", |_, this, classjob_id: u8| {
            this.unlock_classjob(classjob_id);
            Ok(())
        });
        methods.add_method_mut(
            "warp_aetheryte",
            |_, this, (aetheryte_id, teleport): (u32, Option<bool>)| {
                this.warp_aetheryte(aetheryte_id, teleport.unwrap_or(false));
                Ok(())
            },
        );
        methods.add_method_mut("set_level", |_, this, level: u16| {
            this.set_level(level);
            Ok(())
        });
        // A notice from an event (e.g. a quest's progress pop-up): handler (EVENT_ID), which notice, and up to 4 numbers.
        methods.add_method_mut(
            "event_notice",
            |_, this, (handler_id, notice_id, args): (u32, u8, Option<Vec<u32>>)| {
                this.event_notice(handler_id, notice_id, args.unwrap_or_default());
                Ok(())
            },
        );
        methods.add_method_mut(
            "event_log_message",
            |_, this, (handler_id, message_type, params): (u32, u32, Option<Vec<u32>>)| {
                this.event_log_message(handler_id, message_type, params.unwrap_or_default());
                Ok(())
            },
        );
        methods.add_method_mut("start_nested_event", |_, this, handler_id: u32| {
            this.nested_event_packet(handler_id, true);
            Ok(())
        });
        methods.add_method_mut("finish_nested_event", |_, this, handler_id: u32| {
            this.nested_event_packet(handler_id, false);
            Ok(())
        });
        methods.add_method_mut("spawn_quest_bnpc", |_, this, layout_id: u32| {
            this.spawn_quest_battle_npc(layout_id);
            Ok(())
        });
        // A quest's escort (`server/escort.rs`): the battle NPC at this layout ID comes out as the player's, walks
        // behind them and never fights; whatever the quest brings out while it's there goes for it first. `lines`:
        // `follow` (NpcYell rows along the way, the first as it sets off), `far`, `ambushed`, `fight` (in turn),
        // `ambushed_timeline`, `fight_timeline` (ActionTimelines.) A new one starts a new go: no ambush walked into.
        methods.add_method_mut(
            "spawn_quest_escort",
            |_, this, (layout_id, lines): (u32, Option<mlua::Table>)| {
                let mut escort = crate::common::EscortLines::default();
                if let Some(lines) = lines {
                    escort.follow = lines.get::<Option<Vec<u32>>>("follow")?.unwrap_or_default();
                    escort.fight = lines.get::<Option<Vec<u32>>>("fight")?.unwrap_or_default();
                    escort.far = lines.get::<Option<u32>>("far")?.unwrap_or_default();
                    escort.ambushed = lines.get::<Option<u32>>("ambushed")?.unwrap_or_default();
                    escort.ambushed_timeline = lines
                        .get::<Option<u32>>("ambushed_timeline")?
                        .unwrap_or_default();
                    escort.fight_timeline = lines
                        .get::<Option<u32>>("fight_timeline")?
                        .unwrap_or_default();
                }
                this.quest_escort = Some((layout_id, Vec::new()));
                this.quest_escort_at = None;
                this.queued_tasks.push(LuaTask::SpawnQuestEscort {
                    layout_id,
                    lines: escort,
                });
                Ok(())
            },
        );
        // Whether the player's escort is out (it hasn't fallen, they haven't, and they haven't left the zone.)
        methods.add_method("escort_out", |_, this, _: ()| {
            Ok(this.quest_escort.is_some())
        });
        // Whether the escort is out and within `yalms` of the player (across the ground), for what a quest only lets
        // happen with it there.
        methods.add_method("escort_within", |_, this, yalms: f32| {
            let here = this.player_data.volatile.position.0;
            Ok(this.quest_escort.is_some()
                && this.quest_escort_at.is_some_and(|at| {
                    ((at.0.x - here.x).powi(2) + (at.0.z - here.z).powi(2)).sqrt() <= yalms
                }))
        });
        // Walking into an ambush with the escort: true the first time for `id` (an event range) since the escort came,
        // false without an escort or the second time. Retail played the range's scene and brought its enemies out
        // only then (You Have Selected Regicide, Bob's Chronofoil capture a6893e03.)
        methods.add_method_mut("escort_ambush", |_, this, id: u32| {
            let Some((_, ambushes)) = this.quest_escort.as_mut() else {
                return Ok(false);
            };
            if ambushes.contains(&id) {
                return Ok(false);
            }
            ambushes.push(id);
            Ok(true)
        });
        // The escort is where it was going: it's taken away.
        methods.add_method_mut("dismiss_quest_escort", |_, this, _: ()| {
            this.quest_escort = None;
            this.queued_tasks.push(LuaTask::DismissQuestEscort);
            Ok(())
        });
        methods.add_method_mut("open_summoning_bell", |_, this, _: ()| {
            this.queued_tasks.push(LuaTask::OpenSummoningBell);
            Ok(())
        });
        // The client returns a retainer's ID as two signed numbers (a half with its top bit set comes back
        // negative: the 2026-10-18 bundle), so they're taken as i64 and their 32 bits kept.
        methods.add_method_mut("summon_retainer", |_, this, (high, low): (i64, i64)| {
            let (high, low) = (high as u32, low as u32);
            this.queued_tasks.push(LuaTask::SummonRetainer {
                id: crate::retainer::join_id(high, low),
            });
            Ok(())
        });
        methods.add_method_mut("dismiss_retainer", |_, this, _: ()| {
            this.queued_tasks.push(LuaTask::DismissRetainer);
            Ok(())
        });
        methods.add_method_mut(
            "hire_retainer",
            |_, this, (name, classjob, level): (String, Option<u8>, Option<u8>)| {
                this.queued_tasks.push(LuaTask::HireRetainer {
                    name,
                    classjob: classjob.unwrap_or(0),
                    level: level.unwrap_or(1),
                });
                Ok(())
            },
        );
        methods.add_method_mut("send_retainer_list_at_vocate", |_, this, choice: u32| {
            this.queued_tasks
                .push(LuaTask::SendRetainerListAtVocate { choice });
            Ok(())
        });
        methods.add_method_mut(
            "hire_retainer_at_vocate",
            |_, this, (scene, yield_id): (u16, u8)| {
                this.queued_tasks
                    .push(LuaTask::HireRetainerAtVocate { scene, yield_id });
                Ok(())
            },
        );
        methods.add_method_mut(
            "release_retainer_at_vocate",
            |_, this, (high, low, scene, yield_id): (i64, i64, u16, u8)| {
                let (high, low) = (high as u32, low as u32);
                this.queued_tasks.push(LuaTask::ReleaseRetainerAtVocate {
                    id: crate::retainer::join_id(high, low),
                    scene,
                    yield_id,
                });
                Ok(())
            },
        );
        methods.add_method_mut("send_retainer_count", |_, this, _: ()| {
            this.queued_tasks.push(LuaTask::SendRetainerCount);
            Ok(())
        });
        methods.add_method_mut(
            "set_condition",
            |_, this, (condition, on): (kawari::ipc::zone::Condition, bool)| {
                this.queued_tasks
                    .push(LuaTask::SetCondition { condition, on });
                Ok(())
            },
        );
        methods.add_method_mut("list_retainers", |_, this, _: ()| {
            this.queued_tasks.push(LuaTask::ListRetainers);
            Ok(())
        });
        methods.add_method_mut("release_retainer", |_, this, name: String| {
            this.queued_tasks.push(LuaTask::ReleaseRetainer { name });
            Ok(())
        });
        methods.add_method_mut("change_weather", |_, this, id: u8| {
            this.change_weather(id);
            Ok(())
        });
        methods.add_method_mut(
            "modify_currency",
            |_, this, (id, amount): (CurrencyKind, i32)| {
                this.modify_currency(id, amount, true);
                Ok(())
            },
        );
        methods.add_method_mut(
            "modify_crystals",
            |_, this, (id, amount): (CrystalKind, i32)| {
                this.modify_crystal(id, amount, true);
                Ok(())
            },
        );
        methods.add_method_mut("gm_set_orchestrion", |_, this, (value, id): (bool, u32)| {
            this.gm_set_orchestrion(value, id);
            Ok(())
        });
        methods.add_method_mut("toggle_orchestrion", |_, this, id: u32| {
            this.toggle_orchestrion(id);
            Ok(())
        });
        methods.add_method_mut("pay_for_teleport", |_, this, aetheryte_id: u32| {
            this.queued_tasks
                .push(LuaTask::PayForTeleport { aetheryte_id });
            Ok(())
        });
        methods.add_method_mut("obtain_drop", |_, this, (id, quantity): (u32, i32)| {
            this.queued_tasks.push(LuaTask::ObtainDrop { id, quantity });
            Ok(())
        });
        methods.add_method_mut("add_item", |_, this, (id, quantity): (u32, i32)| {
            // Can't think of any situations where we wouldn't want to force a client inventory update after using debug commands.
            this.add_item(id, quantity, true);
            Ok(())
        });
        // An item a quest gives along the way (Dressed to Deceive's attire as it's accepted), as retail gives it: the
        // slot, the "obtained" pop-up and the log line.
        methods.add_method_mut(
            "obtain_item",
            |_, this, (id, quantity): (u32, Option<i32>)| {
                this.queued_tasks.push(LuaTask::ObtainItem {
                    id,
                    quantity: quantity.unwrap_or(1),
                });
                Ok(())
            },
        );
        methods.add_method_mut(
            "log_message",
            |_, this, (log_message, value): (u32, Option<u32>)| {
                this.queued_tasks.push(LuaTask::LogMessage {
                    log_message,
                    value: value.unwrap_or(0),
                });
                Ok(())
            },
        );
        methods.add_method_mut("npc_trade_taken", |_, this, ()| {
            this.queued_tasks.push(LuaTask::NpcTradeTaken);
            Ok(())
        });
        methods.add_method_mut("take_handed_in_items", |_, this, ()| {
            this.queued_tasks.push(LuaTask::TakeHandedInItems);
            Ok(())
        });
        methods.add_method_mut("unlock_content", |_, this, id: u16| {
            this.unlock_content(id);
            Ok(())
        });
        methods.add_method_mut("unlock_all_content", |_, this, _: ()| {
            this.unlock_all_content();
            Ok(())
        });
        methods.add_method_mut("add_exp", |_, this, amount: i32| {
            this.add_exp(amount);
            Ok(())
        });
        methods.add_method_mut(
            "start_event",
            |_, this, (event_id, event_type, event_arg): (u32, u8, u32)| {
                this.start_event(
                    event_id,
                    EventType::from_repr(event_type).unwrap(),
                    event_arg,
                );
                Ok(())
            },
        );
        methods.add_method_mut("set_inn_wakeup", |_, this, watched: bool| {
            this.set_inn_wakeup(watched);
            Ok(())
        });
        methods.add_method_mut(
            "walk_in_event",
            |_, this, (path_id, speed, pop_range_id): (u32, u16, u32)| {
                this.walk_in_event(path_id, speed, pop_range_id);
                Ok(())
            },
        );
        methods.add_method_mut("toggle_mount", |_, this, id: u32| {
            this.toggle_mount(id);
            Ok(())
        });
        methods.add_method_mut("toggle_glasses_style", |_, this, id: u32| {
            this.toggle_glasses_style(id);
            Ok(())
        });
        methods.add_method_mut("toggle_glasses_style_all", |_, this, _: ()| {
            this.toggle_glasses_style_all();
            Ok(())
        });
        methods.add_method_mut("toggle_ornament", |_, this, id: u32| {
            this.toggle_ornament(id);
            Ok(())
        });
        methods.add_method_mut("complete_achievement", |_, this, id: u32| {
            this.queued_tasks
                .push(LuaTask::SetAchievement { id, clear: false });
            Ok(())
        });
        methods.add_method_mut("clear_achievement", |_, this, id: u32| {
            this.queued_tasks
                .push(LuaTask::SetAchievement { id, clear: true });
            Ok(())
        });
        methods.add_method_mut("check_achievements", |_, this, _: ()| {
            this.queued_tasks.push(LuaTask::CheckAchievements);
            Ok(())
        });
        methods.add_method_mut("feed_companion_onion", |_, this, item_id: u32| {
            this.queued_tasks
                .push(LuaTask::FeedCompanionOnion { item_id });
            Ok(())
        });
        methods.add_method_mut(
            "learn_from_item",
            |_, this, (kind, id, item_id): (String, u32, u32)| {
                this.queued_tasks
                    .push(LuaTask::LearnFromItem { kind, id, item_id });
                Ok(())
            },
        );
        methods.add_method_mut("toggle_ornament_all", |_, this, _: ()| {
            this.toggle_ornament_all();
            Ok(())
        });
        methods.add_method_mut("unlock_buddy_equip", |_, this, id: u32| {
            this.unlock_buddy_equip(id);
            Ok(())
        });
        methods.add_method_mut("give_companion_barding", |_, this, id: u32| {
            this.give_companion_barding(id);
            Ok(())
        });
        methods.add_method_mut("unlock_buddy_equip_all", |_, this, _: ()| {
            this.unlock_buddy_equip_all();
            Ok(())
        });
        methods.add_method_mut("toggle_chocobo_taxi_stand", |_, this, id: u32| {
            this.toggle_chocobo_taxi_stand(id);
            Ok(())
        });
        methods.add_method_mut("toggle_chocobo_taxi_stand_all", |_, this, _: ()| {
            this.toggle_chocobo_taxi_stand_all();
            Ok(())
        });
        methods.add_method("has_chocobo_taxi_stand", |_, this, id: u32| {
            Ok(this.has_chocobo_taxi_stand(id))
        });
        // A chocobo porter's ride along ChocoboTaxi `taxi`, from the route's start (`events/generic/Chocobokeep.lua`.)
        methods.add_method_mut(
            "ride_chocobo_taxi",
            |_, this, (taxi, x, y, z, rotation): (u32, f32, f32, f32, f32)| {
                let position = Position(glam::Vec3A::new(x, y, z));
                this.ride_chocobo_taxi(taxi, position, rotation);
                Ok(())
            },
        );
        methods.add_method_mut("toggle_caught_fish", |_, this, id: u32| {
            this.toggle_caught_fish(id);
            Ok(())
        });
        methods.add_method_mut("toggle_caught_fish_all", |_, this, _: ()| {
            this.toggle_caught_fish_all();
            Ok(())
        });
        methods.add_method_mut("toggle_caught_spearfish", |_, this, id: u32| {
            this.toggle_caught_spearfish(id);
            Ok(())
        });
        methods.add_method_mut("toggle_caught_spearfish_all", |_, this, _: ()| {
            this.toggle_caught_spearfish_all();
            Ok(())
        });
        methods.add_method_mut("toggle_triple_triad_card", |_, this, id: u32| {
            this.toggle_triple_triad_card(id);
            Ok(())
        });
        methods.add_method_mut("toggle_triple_triad_card_all", |_, this, _: ()| {
            this.toggle_triple_triad_card_all();
            Ok(())
        });
        methods.add_method_mut("toggle_adventure", |_, this, id: u32| {
            this.toggle_adventure(id);
            Ok(())
        });
        methods.add_method_mut("toggle_adventure_all", |_, this, _: ()| {
            this.toggle_adventure_all();
            Ok(())
        });
        methods.add_method_mut(
            "toggle_cutscene_seen",
            |_, this, (id, value): (u32, bool)| {
                this.toggle_cutscene_seen(id, value);
                Ok(())
            },
        );
        methods.add_method_mut("toggle_cutscene_seen_all", |_, this, _: ()| {
            this.toggle_cutscene_seen_all();
            Ok(())
        });
        methods.add_method_mut("toggle_minion", |_, this, id: u32| {
            this.toggle_minion(id);
            Ok(())
        });
        methods.add_method_mut("unlock_minion", |_, this, id: u32| {
            this.unlock_minion(id);
            Ok(())
        });
        methods.add_method_mut("toggle_minion_all", |_, this, _: ()| {
            this.toggle_minion_all();
            Ok(())
        });
        methods.add_method_mut("toggle_aether_current", |_, this, id: u32| {
            this.toggle_aether_current(id);
            Ok(())
        });
        methods.add_method_mut("toggle_aether_current_all", |_, this, _: ()| {
            this.toggle_aether_current_all();
            Ok(())
        });
        methods.add_method_mut("toggle_aether_current_comp_flg_set", |_, this, id: u32| {
            this.toggle_aether_current_comp_flg_set(id);
            Ok(())
        });
        methods.add_method_mut(
            "toggle_aether_current_comp_flg_set_all",
            |_, this, _: ()| {
                this.toggle_aether_current_comp_flg_set_all();
                Ok(())
            },
        );
        methods.add_method_mut(
            "move_to_pop_range",
            |lua, this, (id, fade_out, warp_type): (u32, Value, Option<u8>)| {
                let fade_out: bool = lua.from_value(fade_out).unwrap_or_default();
                // A warp type of its own: 2 fades out as retail's GATE Keepers' warps did (PrepareZoning with 2, Bob's
                // Chronofoil capture 2c98f9e8.)
                let warp_type = match warp_type {
                    Some(2) => WarpType::Unk2,
                    Some(1) => WarpType::Normal,
                    Some(_) => WarpType::None,
                    None if fade_out => WarpType::Normal,
                    None => WarpType::None,
                };
                this.move_to_pop_range(id, warp_type);
                Ok(())
            },
        );
        methods.add_method_mut("set_hp", |_, this, hp: u32| {
            this.set_hp(hp);
            Ok(())
        });
        methods.add_method_mut("set_mp", |_, this, mp: u16| {
            this.set_mp(mp);
            Ok(())
        });
        // A gatherer's action (resources/scripts/gathering/): what it does at the node is the connection's.
        methods.add_method_mut("gathering_action", |_, this, action_id: u32| {
            this.queued_tasks
                .push(LuaTask::GatheringAction { action_id });
            Ok(())
        });
        // A job gauge counter by name (`GaugeField`, "lilies", "aetherflow"); 0 for one it hasn't got.
        methods.add_method("target_has", |_, this, status: u16| {
            Ok(this.target_statuses.contains(&status))
        });
        methods.add_method("gauge", |_, this, name: String| {
            Ok(this
                .gauge
                .iter()
                .find(|(field, _)| *field == name)
                .map(|(_, value)| *value)
                .unwrap_or(0))
        });
        // Whether a weaponskill's bonus from a target's "rear" or "flank" counts: they're there, the target has
        // no sides, or True North (1250) makes it count anywhere.
        methods.add_method("positional", |_, this, side: String| {
            use crate::server::TargetSide;
            const TRUE_NORTH: u16 = 1250;
            let wanted = match side.as_str() {
                "rear" => TargetSide::Rear,
                "flank" => TargetSide::Flank,
                _ => {
                    return Err(mlua::Error::RuntimeError(format!(
                        "positional: no side \"{side}\""
                    )));
                }
            };
            Ok(this.target_side == Some(wanted)
                || this.target_side == Some(TargetSide::Any)
                || (this.target_side.is_some() && this.status_effects.get(TRUE_NORTH).is_some()))
        });
        methods.add_method("get_effect", |_, this, effect_id: u16| {
            Ok(this.status_effects.get(effect_id))
        });
        // Seconds a status has left (nil if it isn't on, 0 if it never runs out.)
        methods.add_method("effect_time_left", |_, this, effect_id: u16| {
            Ok(this.status_effects.time_left(effect_id))
        });
        methods.add_method_mut("start_talk_event", |_, this, _: ()| {
            this.start_talk_event();
            Ok(())
        });
        // Puts the player on a mount as retail does in a quest (Every Little Thing She Does Is Magitek's reaper,
        // MOUNT0), without the summoning cast: `ZoneConnection::mount_by_event`.
        methods.add_method_mut("mount", |_, this, mount: u16| {
            this.queued_tasks.push(LuaTask::MountByEvent { mount });
            Ok(())
        });
        // A quest's effect on the player begins (QuestEffectDefine's for the quest), with the mount that's part of it, if
        // one is: getting off that, or leaving the zone, ends it (`ZoneConnection::quest_ride_over`.)
        methods.add_method_mut(
            "start_quest_effect",
            |_, this, (quest, mount): (u32, Option<u16>)| {
                this.quest_effect = Some(QuestEffect { quest, mount });
                this.queued_tasks
                    .push(LuaTask::QuestEffect { quest, on: true });
                Ok(())
            },
        );
        // It's over (nothing, if it isn't on.)
        methods.add_method_mut("end_quest_effect", |_, this, quest: u32| {
            if this
                .quest_effect
                .take_if(|effect| effect.quest == quest)
                .is_some()
            {
                this.queued_tasks
                    .push(LuaTask::QuestEffect { quest, on: false });
            }
            Ok(())
        });
        methods.add_method("has_quest_effect", |_, this, quest: u32| {
            Ok(this
                .quest_effect
                .is_some_and(|effect| effect.quest == quest))
        });
        methods.add_method_mut("accept_quest", |_, this, quest_id: u32| {
            this.accept_quest(quest_id);
            Ok(())
        });
        // The sequence of an active quest, or nil if it isn't active.
        methods.add_method_mut("get_quest_sequence", |_, this, quest_id: u32| {
            Ok(this.active_quest_mut(quest_id).map(|quest| quest.sequence))
        });
        // One of an active quest's variables: index 0 is UI8A through 5 for UI8F.
        methods.add_method_mut("get_quest_var", |_, this, (quest_id, index): (u32, u8)| {
            Ok(this.get_quest_variable(quest_id, index))
        });
        methods.add_method_mut(
            "set_quest_var",
            |_, this, (quest_id, index, value): (u32, u8, u8)| {
                this.set_quest_variable(quest_id, index, value);
                Ok(())
            },
        );
        methods.add_method_mut(
            "finish_quest",
            |_, this, (quest_id, optional_item): (u32, Option<u32>)| {
                this.finish_quest(quest_id, optional_item.unwrap_or(0));
                Ok(())
            },
        );
        methods.add_method_mut("has_quest", |_, this, quest_id: u16| {
            Ok(this
                .player_data
                .quest
                .active
                .0
                .iter()
                .any(|quest| quest.id == quest_id)
                || this.player_data.quest.completed.contains(quest_id as u32))
        });
        // Whether a cutscene (its Cutscene row) was seen; never one the game doesn't keep (`cutscene_work_index`.)
        methods.add_method_mut("has_seen_cutscene", |lua, this, cutscene_id: u32| {
            let index = match lua.globals().get::<mlua::Value>("GAME_DATA")? {
                mlua::Value::UserData(ud) => ud
                    .borrow::<Arc<Mutex<GameData>>>()?
                    .lock()
                    .cutscene_work_index(cutscene_id),
                _ => unreachable!(),
            };
            Ok(index.is_some_and(|index| this.player_data.unlock.cutscene_seen.contains(index)))
        });
        methods.add_method_mut(
            "get_switch_talk_target",
            |lua, this, switch_talk_target: u32| {
                Ok(this.get_switch_talk_target(
                    lua.globals().get("GAME_DATA").unwrap(),
                    switch_talk_target,
                ))
            },
        );
        methods.add_method("gate_info", |lua, this, _: ()| this.gate_info(lua));
        methods.add_method("warp_info", |lua, this, warp_id: u32| {
            this.warp_info(lua, warp_id)
        });
        methods.add_method_mut("register_for_content", |_, this, content_id: u16| {
            this.register_for_content(content_id);
            Ok(())
        });
        methods.add_method_mut(
            "quest_sequence",
            |_, this, (quest_id, sequence): (u32, u8)| {
                this.quest_sequence(quest_id, sequence);
                Ok(())
            },
        );
        methods.add_method_mut("cancel_quest", |_, this, quest_id: u32| {
            this.cancel_quest(quest_id);
            Ok(())
        });
        methods.add_method_mut("mark_quest_completed", |_, this, quest_id: u32| {
            this.mark_quest_completed(quest_id);
            Ok(())
        });
        methods.add_method_mut("incomplete_quest", |_, this, quest_id: u32| {
            this.incomplete_quest(quest_id);
            Ok(())
        });
        methods.add_method_mut("kill", |_, this, _: ()| {
            this.kill();
            Ok(())
        });
        methods.add_method_mut("set_online_status", |_, this, online_status_id: u8| {
            this.set_online_status(online_status_id);
            Ok(())
        });
        methods.add_method_mut("set_item_level", |_, this, item_level: u32| {
            this.set_item_level(item_level);
            Ok(())
        });
        methods.add_method_mut("set_homepoint", |_, this, homepoint: u16| {
            this.set_homepoint(homepoint);
            Ok(())
        });
        methods.add_method_mut("return_to_homepoint", |_, this, _: ()| {
            this.return_to_homepoint();
            Ok(())
        });
        methods.add_method("completes_aethernet", |lua, this, shard: u32| {
            this.completes_aethernet(lua, shard)
        });
        methods.add_method("has_aetheryte", |_, this, aetheryte_id: u32| {
            Ok(this.has_aetheryte(aetheryte_id))
        });
        // Whether the character has approval to hire retainers (The Scions of the Seventh Dawn's unlock.)
        methods.add_method("retainers_unlocked", |_, this, _: ()| {
            Ok(this
                .player_data
                .unlock
                .unlocks
                .contains(crate::zone_connection::RETAINER_UNLOCK_LINK))
        });
        methods.add_method_mut("join_content", |_, this, id: u32| {
            this.join_content(id);
            Ok(())
        });
        methods.add_method_mut("join_quest_battle", |_, this, (id, zone_id): (u32, u16)| {
            this.join_quest_battle(id, zone_id);
            Ok(())
        });
        methods.add_method_mut("event_action", |_, this, id: u32| {
            this.event_action(id);
            Ok(())
        });
        // `player:begin_materia_extraction()`: action 2469, for the gear the client named just before.
        methods.add_method_mut("begin_materia_extraction", |_, this, _: ()| {
            this.queued_tasks.push(LuaTask::BeginMateriaExtraction);
            Ok(())
        });
        methods.add_method_mut("finish_casting_glamour", |_, this, _: ()| {
            this.finish_casting_glamour();
            Ok(())
        });
        methods.add_method_mut(
            "resume_event",
            |_, this, (scene, resume_id, params): (u16, u8, Vec<u32>)| {
                this.resume_event(scene, resume_id, params);
                Ok(())
            },
        );
        methods.add_method_mut(
            "change_territory_pop_range",
            |_, this, (territory_id, pop_range_id): (u16, u32)| {
                this.change_territory_pop_range(territory_id, pop_range_id);
                Ok(())
            },
        );
        // A coffer opened (items/Coffer.lua): what it holds (`coffers.rs`) given, the coffer used up.
        methods.add_method_mut("open_coffer", |_, this, item_id: u32| {
            this.queued_tasks.push(LuaTask::OpenCoffer { item_id });
            Ok(())
        });
        // The item being used goes with its effect (items/Items.lua, `use_up`.)
        methods.add_method_mut("use_up_item", |_, this, _: ()| {
            this.uses_up_item = true;
            Ok(())
        });
        methods.add_method_mut(
            "redeem_seal_voucher",
            |_, this, (item_id, seals): (u32, u32)| {
                this.queued_tasks
                    .push(LuaTask::RedeemSealVoucher { item_id, seals });
                Ok(())
            },
        );
        // An aetheryte ticket's teleport (items/TeleportTicket.lua): the ticket used up, then to the pop range.
        methods.add_method_mut(
            "redeem_mgp_voucher",
            |_, this, (item_id, mgp): (u32, u32)| {
                this.queued_tasks
                    .push(LuaTask::RedeemMgpVoucher { item_id, mgp });
                Ok(())
            },
        );
        methods.add_method_mut(
            "teleport_by_ticket",
            |_, this, (item_id, territory_id, pop_range_id): (u32, u16, u32)| {
                this.queued_tasks.push(LuaTask::TeleportByTicket {
                    item_id,
                    territory_id,
                    pop_range_id,
                });
                Ok(())
            },
        );
        methods.add_method_mut("remove_cooldowns", |_, this, _: ()| {
            this.remove_cooldowns();
            Ok(())
        });
        methods.add_method_mut("toggle_howto", |_, this, (value, id): (bool, u32)| {
            this.toggle_howto(value, id);
            Ok(())
        });
        methods.add_method_mut("send_mailbox_status", |_, this, _: ()| {
            this.send_mailbox_status();
            Ok(())
        });
        methods.add_method_mut("set_grand_company", |_, this, company: u8| {
            this.set_grand_company(GrandCompany::from_repr(company).unwrap_or_default());
            Ok(())
        });
        methods.add_method_mut("set_grand_company_rank", |_, this, rank: u8| {
            this.set_grand_company_rank(rank);
            Ok(())
        });
        // The personnel officer's promotion, once the client's own checks passed (ComDefGrandCompanyOfficer's scene 2.)
        methods.add_method_mut("promote_grand_company", |_, this, _: ()| {
            this.promote_grand_company();
            Ok(())
        });
        // The chocobo's name the client typed (an event text answer): taken, and the yield resumed with 1 (0 if unusable.)
        methods.add_method_mut("name_companion", |_, this, (scene, yield_id): (u16, u8)| {
            this.name_companion(scene, yield_id);
            Ok(())
        });
        methods.add_method_mut("jump", |_, this, name: String| {
            this.jump(name);
            Ok(())
        });
        methods.add_method_mut("call", |_, this, name: String| {
            this.call(name);
            Ok(())
        });
        methods.add_method_mut("finish_dyeing", |_, this, _: ()| {
            this.finish_dyeing();
            Ok(())
        });
        methods.add_method_mut("get_territory_fate_rank", |lua, this, _: ()| {
            Ok(this.get_territory_fate_rank(lua.globals().get("GAME_DATA").unwrap()))
        });
        methods.add_method_mut("set_customize", |lua, this, customize: Value| {
            this.set_customize(lua.from_value(customize).unwrap());
            Ok(())
        });
        methods.add_method("has_trait", |lua, this, id: u32| {
            Ok(this.has_trait(lua.globals().get("GAME_DATA").unwrap(), id))
        });
        // How many of a currency the client counts outside the inventory (Achievement Certificates) the player has.
        methods.add_method("player_currency", |_, this, item_id: u32| {
            Ok(this.player_data.unlock.player_currencies.count(item_id))
        });
        // How many Achievement Certificates the player's achievement points are owed.
        methods.add_method("achievement_certificates_owed", |lua, this, _: ()| {
            let game_data = match lua.globals().get::<mlua::Value>("GAME_DATA")? {
                mlua::Value::UserData(ud) => ud.borrow::<Arc<Mutex<GameData>>>()?.clone(),
                _ => return Ok(0),
            };
            let points = game_data
                .lock()
                .achievement_points(&this.player_data.unlock.achievements);
            Ok(crate::zone_connection::certificates_owed(
                points,
                this.player_data
                    .unlock
                    .player_currencies
                    .count(crate::zone_connection::ACHIEVEMENT_CERTIFICATES_TOTAL),
            ))
        });
        methods.add_method_mut("give_achievement_certificates", |_, this, _: ()| {
            this.queued_tasks.push(LuaTask::GiveAchievementCertificates);
            Ok(())
        });
        methods.add_method_mut("show_screenimage", |_, this, id: u32| {
            this.show_screenimage(id);
            Ok(())
        });
        methods.add_method_mut("send_eventlogmessage", |_, this, message_type: u32| {
            this.send_eventlogmessage(message_type);
            Ok(())
        });
        methods.add_method_mut("go_to_old_location", |_, this, warp_type: WarpType| {
            this.go_to_old_location(warp_type);
            Ok(())
        });
    }

    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("teleport_query", |_, this| {
            Ok(this.player_data.teleport_query.clone())
        });
        fields.add_field_method_get("rotation", |_, this| Ok(this.player_data.volatile.rotation));
        fields.add_field_method_get("position", |_, this| Ok(this.player_data.volatile.position));
        fields.add_field_method_get("scene_error_code", |_, this| Ok(this.scene_error_code));
        fields.add_field_method_get("inventory", |_, this| {
            Ok(this.player_data.inventory.clone())
        });
        fields.add_field_method_get("zone", |_, this| Ok(this.zone_data.clone()));
        fields.add_field_method_get("saw_inn_wakeup", |_, this| {
            Ok(this.player_data.saw_inn_wakeup)
        });
        fields.add_field_method_get("parameters", |_, this| Ok(this.base_parameters.clone()));
        fields.add_field_method_get("rested_exp", |_, this| {
            Ok(this.player_data.classjob.rested_exp)
        });
        fields.add_field_method_get("active_grand_company", |_, this| {
            Ok(this.player_data.grand_company.active_company)
        });
        fields.add_field_method_get("city_state", |_, this| Ok(this.player_data.city_state));
        fields.add_field_method_get("chara_make", |_, this| {
            Ok(this.player_data.customize.chara_make.clone())
        });
        fields.add_field_method_get("level", |_, this| Ok(this.current_level));
        fields.add_field_method_get("content_id", |_, this| {
            Ok(this.player_data.character.content_id)
        });
        fields.add_field_method_get("classjob", |_, this| Ok(this.classjob));
        fields.add_field_method_get("is_player", |_, this| Ok(this.is_player));
        fields.add_field_method_get("in_combat", |_, this| Ok(this.in_combat));
        fields.add_field_method_get("hp", |_, this| Ok(this.hp));
        fields.add_field_method_get("max_hp", |_, this| Ok(this.max_hp));
        fields.add_field_method_get("mp", |_, this| Ok(this.mp));
        fields.add_field_method_get("max_mp", |_, this| Ok(this.max_mp));
        fields.add_field_method_get("target_level", |_, this| Ok(this.target_level));
        fields.add_field_method_get("target_health", |_, this| Ok(this.target_health));
        fields.add_field_method_get("target_casting", |_, this| Ok(this.target_casting));
        fields.add_field_method_get("homepoint", |_, this| {
            Ok(this.player_data.aetheryte.homepoint)
        });
        fields.add_field_method_get("in_subdivision", |_, this| {
            let division_type = this
                .zone_data
                .get_ward_division(this.player_data.volatile.position);
            Ok(division_type == WardDivision::SubDivision)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::last_shard_of_its_group;

    /// Ul'dah's aethernet in Bob's Chronofoil capture 7a4214b7 (2026-11-17): shards 43 and 48 played their scene with
    /// {1, 1}, and 42, attuned last, with {2, 2} and the other destinations (45, 46 and 93.) The group's shards here
    /// are those three for the test's sake; the server reads them from the Aetheryte sheet.
    #[test]
    fn the_last_shard_completes_the_aethernet() {
        let groups = vec![(2u8, vec![42, 43, 48], vec![(45, 0), (46, 0), (93, 0)])];
        let has = |attuned: &'static [u32]| move |id: u32| attuned.contains(&id);
        assert!(!last_shard_of_its_group(&groups, 43, has(&[])));
        assert!(!last_shard_of_its_group(&groups, 48, has(&[43])));
        assert!(last_shard_of_its_group(&groups, 42, has(&[43, 48])));
        // An aetheryte that's no shard of any group never does.
        assert!(!last_shard_of_its_group(&groups, 9, has(&[42, 43, 48])));
    }
}

//! Translates tasks and handles other information from `LuaPlayer`.

use crate::{
    Event, InstanceQuery, ItemInfoQuery, ToServer, ZoneConnection,
    event::EventHandler,
    inventory::{CrystalsStorage, CurrencyStorage, Item},
    lua::{LuaPlayer, LuaTask},
    zone_connection::{OldLocation, item_use::ItemUse},
};
use icarus::AetherCurrent::AetherCurrentSheet;
use kawari::{
    common::{
        ContainerType, ERR_INVENTORY_ADD_FAILED, HandlerId, InstanceContentType, ObjectTypeId,
        ObjectTypeKind, WarpType,
    },
    constants::{
        ADVENTURE_BITMASK_SIZE, AETHER_CURRENT_BITMASK_SIZE,
        AETHER_CURRENT_COMP_FLG_SET_BITMASK_SIZE, BUDDY_EQUIP_BITMASK_SIZE,
        CAUGHT_FISH_BITMASK_SIZE, CAUGHT_SPEARFISH_BITMASK_SIZE, CHOCOBO_TAXI_STANDS_BITMASK_SIZE,
        CUTSCENE_SEEN_BITMASK_SIZE, GLASSES_STYLES_BITMASK_SIZE, MINION_BITMASK_SIZE,
        ORNAMENT_BITMASK_SIZE, TRIPLE_TRIAD_CARDS_BITMASK_SIZE,
    },
    ipc::zone::{
        ActorControlCategory, ClientTriggerCommand, DutyFinderSetting, EventLogMessage,
        EventNotice, EventStart, EventType, ItemInfo, SceneFlags, ServerZoneIpcData,
        ServerZoneIpcSegment,
    },
};

/// The summoning bell's list of retainers (CmnDefRetainerBell scene 0, flags as on retail.)
const SUMMONING_BELL_SCENE_LIST: u16 = 0;
/// "You have not yet hired a retainer."
const SUMMONING_BELL_SCENE_NO_RETAINER: u16 = 1001;
/// "You have not yet received approval to hire retainers.": retail's answer before The Scions of the Seventh Dawn
/// (Bob's Chronofoil capture fef41136, 2026-10-06: a new character, 25 quests done, at the Gridanian inn's bell;
/// scene 1000, flags 0x2000, no arguments, and EventFinish once it returned.)
const SUMMONING_BELL_SCENE_NO_APPROVAL: u16 = 1000;

/// The second number of retail's NpcTradeTaken packet, 18 in all eleven seen (Bob's Chronofoil captures 7a4214b7 and
/// 0cafbf61.)
const NPC_TRADE_TAKEN_VALUE: u32 = 18;

impl ZoneConnection {
    /// Retail's packet as a trade's items are taken, from the bags or the quest's own (`NPC_TRADE_TAKEN_VALUE`.)
    pub(super) async fn send_npc_trade_taken(&mut self) {
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::NpcTradeTaken {
            unk1: 0,
            unk2: NPC_TRADE_TAKEN_VALUE,
        });
        self.send_ipc_self(ipc).await;
    }

    pub async fn process_lua_player(
        &mut self,
        player: &mut LuaPlayer,
        events: &mut Vec<(Box<dyn EventHandler>, Event)>,
    ) -> bool {
        // First, send zone-related segments
        for segment in &player.zone_data.queued_segments {
            let mut edited_segment = segment.clone();
            edited_segment.target_actor = player.player_data.character.actor_id;
            self.send_segment(edited_segment).await;
        }
        player.zone_data.queued_segments.clear();

        // These are to run functions that could possibly generate more tasks.
        // We can't do this in the loop!'
        let mut run_finish_event = false;
        let mut continue_nesting = false;
        let mut last_nested_args = Vec::new();
        let mut last_nested_event_id = HandlerId::default();

        let mut tasks = player.queued_tasks.clone();
        player.queued_tasks.clear();
        // Retail completes a quest before it ends the event (UpdateQuest, FinishQuest, QuestTracker, then EventFinish:
        // Bob's Chronofoil captures bab8c255 and 0845b9a2). A script that finished the event first left the quest it
        // had just completed under the Scenario Guide (Bob's bundle 20261029-152644, My Little Chocobo: the client
        // seems to refresh that list as the event ends.) So an event's end waits for the quests finished with it.
        if let Some(last_finish) = tasks.iter().rposition(|task| {
            matches!(
                task,
                LuaTask::FinishQuest { .. } | LuaTask::MarkQuestCompleted { .. }
            )
        }) && let Some(finish_event) = tasks[..last_finish]
            .iter()
            .position(|task| matches!(task, LuaTask::FinishEvent { .. }))
        {
            let task = tasks.remove(finish_event);
            tasks.insert(last_finish, task);
        }
        let completes_a_quest = tasks
            .iter()
            .any(|task| matches!(task, LuaTask::FinishQuest { .. }));
        for task in &tasks {
            match task {
                LuaTask::ChangeTerritory {
                    zone_id,
                    exit_position,
                    exit_rotation,
                } => {
                    self.change_zone(
                        *zone_id,
                        *exit_position,
                        *exit_rotation,
                        WarpType::Normal,
                        0,
                    )
                    .await
                }
                LuaTask::SetDutyExit {
                    zone_id,
                    position,
                    rotation,
                } => {
                    self.old_location = Some(OldLocation {
                        zone_id: *zone_id,
                        query: InstanceQuery::Public,
                        position: *position,
                        rotation: *rotation,
                    });
                }
                LuaTask::Warp(info) => {
                    let mut info = info.clone();
                    // The fork's. A ward chosen in the residential menu (`ExitRange.lua`) goes as retail's: type 1
                    // from a ferry skipper, type 15 (as the aethernet) from a city's aetheryte, told apart by the
                    // event the menu is nested in; the look is the type's (`server/zone.rs`, `zoning_look`.) Bob's
                    // Chronofoil capture b7cee495.
                    let nested_in = |handler_type| {
                        events
                            .iter()
                            .any(|(_, event)| event.id.handler_type() == handler_type)
                    };
                    if matches!(info.target, crate::WarpTarget::HousingWard { .. })
                        && nested_in(kawari::common::HandlerType::ExitRange)
                    {
                        info = crate::WarpInfo {
                            target: info.target,
                            warp_type: if nested_in(kawari::common::HandlerType::Aetheryte) {
                                WarpType::TownTranslate
                            } else {
                                WarpType::Normal
                            },
                            ..Default::default()
                        };
                    }
                    self.warp(info, &player.zone_data, None).await
                }
                LuaTask::SetRemakeMode(remake_mode) => {
                    let mut database = self.database.lock();
                    database.set_remake_mode(
                        player.player_data.character.content_id as u64,
                        *remake_mode,
                    );
                }
                LuaTask::BeginLogOut => self.begin_log_out().await,
                LuaTask::FinishEvent { nested_args } => {
                    last_nested_args = nested_args.clone();
                    last_nested_event_id = events.last().unwrap().1.id;
                    self.event_finish(events).await;
                    run_finish_event = true;
                }
                LuaTask::UnlockClassJob { classjob_id } => {
                    let starting_level;
                    let soul_crystal_id;
                    {
                        let mut game_data = self.game_data.lock();

                        starting_level = game_data
                            .get_starting_level(*classjob_id as u16)
                            .unwrap_or(1);
                        soul_crystal_id = game_data.get_soul_crystal_item_id(*classjob_id as u16);
                    }

                    self.set_level_for(*classjob_id, starting_level as u16);

                    self.actor_control_self(ActorControlCategory::UnlockClass {
                        classjob_id: *classjob_id as u32,
                    })
                    .await;

                    // UnlockClass only sets it to level 1, but we want to change the level.
                    self.actor_control_self(ActorControlCategory::SetLevel {
                        classjob_id: *classjob_id as u32,
                        level: starting_level as u32,
                    })
                    .await;

                    if let Some(item_id) = soul_crystal_id {
                        let soul_crystal = Item {
                            quantity: 1,
                            item_id,
                            ..Default::default()
                        };

                        let destination = self
                            .player_data
                            .inventory
                            .add_in_next_free_armory_slot(13)
                            .unwrap();
                        self.player_data.inventory.add_in_slot(
                            soul_crystal,
                            &destination.container,
                            destination.slot,
                        );
                        self.send_inventory().await;
                    }
                }
                LuaTask::WarpAetheryte {
                    aetheryte_id,
                    teleport,
                } => {
                    let warp_type = if *teleport {
                        WarpType::Teleport
                    } else {
                        WarpType::Normal
                    };
                    self.warp_aetheryte(*aetheryte_id, false, warp_type, &player.zone_data)
                        .await;
                }
                LuaTask::ToggleInvisibility { invisible } => {
                    self.set_invisibility(*invisible).await;
                }
                LuaTask::Unlock { id } => {
                    self.player_data.unlock.unlocks.set(*id);

                    self.actor_control_self(ActorControlCategory::ToggleUnlock {
                        id: *id,
                        unlocked: true,
                    })
                    .await;
                }
                LuaTask::UnlockAll => {
                    self.player_data.unlock.unlocks.set_all();
                }
                LuaTask::UnlockAetheryte { id, on } => {
                    let unlock_all = *id == 0;
                    if unlock_all {
                        for i in 1..239 {
                            if *on {
                                self.player_data.aetheryte.unlocked.set(i);
                            } else {
                                self.player_data.aetheryte.unlocked.clear(i);
                            }

                            self.actor_control_self(ActorControlCategory::LearnTeleport {
                                id: i,
                                unlocked: *on,
                            })
                            .await;
                        }
                    } else {
                        if *on {
                            self.player_data.aetheryte.unlocked.set(*id);
                        } else {
                            self.player_data.aetheryte.unlocked.clear(*id);
                        }

                        self.actor_control_self(ActorControlCategory::LearnTeleport {
                            id: *id,
                            unlocked: *on,
                        })
                        .await;
                        if *on {
                            self.learn_aethernet_extras().await;
                        }
                    }
                    if *on {
                        self.check_teleport_unlock(true).await;
                    }
                }
                LuaTask::EventNotice {
                    handler_id,
                    notice_id,
                    args,
                } => {
                    let notice = EventNotice {
                        handler_id: HandlerId(*handler_id),
                        notice_id: *notice_id,
                        args: args.clone(),
                    };
                    match notice.package() {
                        Some(ipc) => self.send_ipc_self(ipc).await,
                        None => tracing::warn!(
                            "An event notice can have at most 4 numbers, not {}: {notice:?}",
                            args.len()
                        ),
                    }
                }
                LuaTask::EventLogMessage {
                    handler_id,
                    message_type,
                    params,
                } => {
                    let message = EventLogMessage {
                        handler_id: HandlerId(*handler_id),
                        message_type: *message_type,
                        params: params.clone(),
                    };
                    match message.package() {
                        Some(ipc) => self.send_ipc_self(ipc).await,
                        None => tracing::warn!("Couldn't send event log message {message:?}"),
                    }
                }
                LuaTask::NestedEventPacket { handler_id, start } => {
                    let Some((_, event)) = events.last() else {
                        tracing::warn!("Tried to nest event {handler_id} without an event!");
                        continue;
                    };
                    self.nested_event = start.then_some(HandlerId(*handler_id));
                    if *start {
                        // As before every EventStart on retail (its nested events' too.)
                        self.sheathe_weapon_for_event().await;
                    }
                    let ipc = if *start {
                        ServerZoneIpcSegment::new(ServerZoneIpcData::EventStart(EventStart {
                            target_id: event.actor_id,
                            handler_id: HandlerId(*handler_id),
                            event_type: EventType::Nest,
                            ..Default::default()
                        }))
                    } else {
                        ServerZoneIpcSegment::new(ServerZoneIpcData::EventFinish {
                            handler_id: HandlerId(*handler_id),
                            event_type: EventType::Nest,
                            result: 1,
                            arg: 0,
                        })
                    };
                    self.send_ipc_self(ipc).await;
                }
                LuaTask::SetLevel { level } => {
                    self.set_current_level(*level);
                    self.update_class_info().await;
                    self.send_stats().await; // Needed because stats change based on level.
                }
                LuaTask::ModifyCurrency {
                    id,
                    amount,
                    send_client_update,
                } => {
                    let slot = self.player_data.inventory.currency.get_item_for_id(*id);

                    if *amount > 0 {
                        slot.quantity = slot.quantity.saturating_add(*amount);
                    } else {
                        slot.quantity = slot.quantity.saturating_sub(-(*amount));
                    }

                    if *send_client_update {
                        let slot = *slot;

                        let ipc = ServerZoneIpcSegment::new(
                            ServerZoneIpcData::UpdateInventorySlot(ItemInfo {
                                sequence: self.player_data.item_sequence,
                                container: ContainerType::Currency,
                                slot: CurrencyStorage::get_slot_for_id(*id),
                                ..slot.into()
                            }),
                        );
                        self.send_ipc_self(ipc).await;
                    }
                }
                LuaTask::ModifyCrystal {
                    id,
                    amount,
                    send_client_update,
                } => {
                    let slot = self.player_data.inventory.crystals.get_item_for_id(*id);

                    if *amount > 0 {
                        slot.quantity = slot.quantity.saturating_add(*amount);
                    } else {
                        slot.quantity = slot.quantity.saturating_sub(-(*amount));
                    }

                    if *send_client_update {
                        let slot = *slot;

                        let ipc = ServerZoneIpcSegment::new(
                            ServerZoneIpcData::UpdateInventorySlot(ItemInfo {
                                sequence: self.player_data.item_sequence,
                                container: ContainerType::Currency,
                                slot: CrystalsStorage::get_slot_for_id(*id),
                                ..slot.into()
                            }),
                        );
                        self.send_ipc_self(ipc).await;
                    }
                }
                LuaTask::GmSetOrchestrion { value, id } => {
                    self.gm_set_orchestrion(*value, *id);
                }
                LuaTask::ToggleOrchestrion { id } => {
                    self.toggle_orchestrion(*id).await;
                }
                LuaTask::LogMessage { log_message, value } => {
                    self.actor_control_self(ActorControlCategory::LogMessagePlayer {
                        log_message: *log_message,
                        param1: *value,
                        param2: 0,
                        param3: 0,
                        param4: 0,
                        param5: 0,
                    })
                    .await;
                }
                // (With the quest's reward, it's taken in the middle of that: `finish_quest`.)
                LuaTask::NpcTradeTaken | LuaTask::TakeHandedInItems if completes_a_quest => {
                    self.trade_with_reward = true;
                }
                LuaTask::NpcTradeTaken => {
                    self.send_npc_trade_taken().await;
                }
                LuaTask::TakeHandedInItems => {
                    if self.player_data.inventory.take_handed_in() > 0 {
                        self.send_inventory().await;
                        self.send_npc_trade_taken().await;
                    }
                }
                LuaTask::ObtainItem { id, quantity } => {
                    self.obtain_event_item(*id, *quantity).await;
                }
                LuaTask::AddItem {
                    id,
                    quantity,
                    send_client_update,
                } => {
                    let new_item: Option<Item>;
                    {
                        let mut game_data = self.game_data.lock();
                        new_item = game_data
                            .get_item_info(ItemInfoQuery::ById(*id))
                            .map(|x| Item::new(&x, *quantity));
                    }
                    if let Some(new_item) = new_item {
                        if self.player_data.inventory.add_obtained_item(new_item) {
                            if *send_client_update {
                                self.send_inventory().await;
                            }
                        } else {
                            tracing::error!(ERR_INVENTORY_ADD_FAILED);
                            self.send_notice(ERR_INVENTORY_ADD_FAILED).await;
                        }
                    } else {
                        tracing::error!(ERR_INVENTORY_ADD_FAILED);
                        self.send_notice(ERR_INVENTORY_ADD_FAILED).await;
                    }
                }
                LuaTask::UnlockContent { id } => {
                    {
                        let mut game_data = self.game_data.lock();
                        if let Some(instance_content_type) = game_data.find_type_for_content(*id) {
                            // Each id has to be subtracted by it's offset in the InstanceContent Excel sheet. For example, all guildheists start at ID 10000.
                            match instance_content_type {
                                InstanceContentType::Dungeon => {
                                    self.player_data
                                        .content
                                        .unlocked_dungeons
                                        .set(*id as u32 - 1);
                                }
                                InstanceContentType::Raid => {
                                    self.player_data
                                        .content
                                        .unlocked_raids
                                        .set(*id as u32 - 30001);
                                }
                                InstanceContentType::Guildhests => {
                                    self.player_data
                                        .content
                                        .unlocked_guildhests
                                        .set(*id as u32 - 10001);
                                }
                                InstanceContentType::Trial => {
                                    self.player_data
                                        .content
                                        .unlocked_trials
                                        .set(*id as u32 - 20001);
                                }
                                _ => {
                                    tracing::warn!(
                                        "Not sure what to do about {instance_content_type:?} {id}!"
                                    );
                                }
                            };
                        } else {
                            tracing::warn!("Unknown content {id}!");
                        }
                    }

                    self.actor_control_self(ActorControlCategory::UnlockInstanceContent {
                        id: *id as u32,
                        unlocked: true,
                    })
                    .await;
                }
                LuaTask::UnlockAllContent => {
                    self.player_data.content.unlocked_special_content.set_all();
                    self.player_data.content.unlocked_raids.set_all();
                    self.player_data.content.unlocked_dungeons.set_all();
                    self.player_data.content.unlocked_guildhests.set_all();
                    self.player_data.content.unlocked_trials.set_all();
                    self.player_data
                        .content
                        .unlocked_crystalline_conflicts
                        .set_all();
                    self.player_data.content.unlocked_frontlines.set_all();
                    self.player_data.content.unlocked_misc_content.set_all();
                }
                LuaTask::AddExp { amount } => {
                    self.add_exp(crate::server::drop_rates::exp_signed(*amount, "other"))
                        .await;
                }
                LuaTask::StartEvent {
                    event_id,
                    event_type,
                    event_arg,
                } => {
                    let target_object;
                    if let Some(event) = events.last() {
                        target_object = event.1.actor_id;
                    } else {
                        // Fall back to the player as a sensible default
                        target_object = ObjectTypeId {
                            object_id: self.player_data.character.actor_id,
                            object_type: ObjectTypeKind::None,
                        };
                    }

                    self.start_event(
                        target_object,
                        HandlerId(*event_id),
                        *event_type,
                        *event_arg,
                        events,
                        player,
                    )
                    .await;
                }
                LuaTask::SetInnWakeup { watched } => {
                    self.player_data.saw_inn_wakeup = *watched;
                }
                LuaTask::GiveAchievementCertificates => {
                    self.give_achievement_certificates().await;
                }
                LuaTask::ToggleMount { id } => {
                    let order;
                    {
                        let mut game_data = self.game_data.lock();
                        order = game_data.find_mount_order(*id).unwrap_or(0);
                    }

                    let should_unlock = self.player_data.unlock.mounts.toggle(order as u32);

                    self.actor_control_self(ActorControlCategory::ToggleMountUnlock {
                        order: order as u32,
                        id: *id,
                        unlocked: should_unlock,
                    })
                    .await;
                }
                LuaTask::SpawnQuestBattleNpc { layout_id } => {
                    // Retail's SpawnNpc names the quest and what brought the enemy out: the current event's (Bob's
                    // Chronofoil captures of 2026-10-18 and 2026-10-26.)
                    let (quest, trigger) = events
                        .last()
                        .map(|(_, event)| (event.id, event.actor_id.object_id.0))
                        .unwrap_or_default();
                    // Brought out by a range: it's that range's until it falls or leaves (`quest_bnpcs_out`.)
                    if let Some((_, event)) = events.last()
                        && event.event_type == EventType::WithinRange
                        && !player
                            .quest_bnpcs_out
                            .iter()
                            .any(|(layout, _)| layout == layout_id)
                    {
                        player.quest_bnpcs_out.push((*layout_id, event.event_arg));
                    }
                    self.handle
                        .send(ToServer::SpawnQuestBattleNpc(
                            self.id,
                            self.player_data.character.actor_id,
                            *layout_id,
                            quest,
                            trigger,
                        ))
                        .await;
                }
                LuaTask::SpawnQuestEscort { layout_id, lines } => {
                    let (quest, trigger) = events
                        .last()
                        .map(|(_, event)| (event.id, event.actor_id.object_id.0))
                        .unwrap_or_default();
                    self.handle
                        .send(ToServer::SpawnQuestEscort(
                            self.id,
                            self.player_data.character.actor_id,
                            *layout_id,
                            quest,
                            trigger,
                            lines.clone(),
                        ))
                        .await;
                }
                LuaTask::DismissQuestEscort => {
                    self.handle
                        .send(ToServer::DismissQuestEscort(
                            self.player_data.character.actor_id,
                        ))
                        .await;
                }
                LuaTask::OpenSummoningBell => {
                    // Without approval (the unlock The Scions of the Seventh Dawn gives), scene 1000; then 1001 with
                    // no retainer yet, or the list.
                    let scene = if !self.retainers_unlocked() {
                        SUMMONING_BELL_SCENE_NO_APPROVAL
                    } else if self.has_retainers() {
                        SUMMONING_BELL_SCENE_LIST
                    } else {
                        SUMMONING_BELL_SCENE_NO_RETAINER
                    };
                    if let Some(event) = events.last() {
                        self.event_scene(&event.1, scene, SceneFlags::HIDE_HOTBAR, Vec::new())
                            .await;
                    }
                }
                LuaTask::SummonRetainer { id } => {
                    if !self.summon_retainer(*id, events).await {
                        self.event_finish(events).await;
                        run_finish_event = true;
                    }
                }
                LuaTask::DismissRetainer => {
                    self.dismiss_retainer(events).await;
                }
                LuaTask::HireRetainer {
                    name,
                    classjob,
                    level,
                } => {
                    self.hire_retainer(name, *classjob, *level).await;
                }
                LuaTask::PayForTeleport { aetheryte_id } => {
                    self.pay_for_teleport(*aetheryte_id).await;
                }
                LuaTask::ObtainDrop { id, quantity } => {
                    self.obtain_drop(*id, *quantity).await;
                }
                LuaTask::ListRetainers => {
                    self.list_retainers().await;
                }
                LuaTask::SendRetainerListAtVocate { choice } => {
                    self.send_retainer_list_for(Some(*choice)).await;
                }
                LuaTask::HireRetainerAtVocate { scene, yield_id } => {
                    self.hire_retainer_at_vocate(*scene, *yield_id).await;
                }
                LuaTask::ReleaseRetainerAtVocate {
                    id,
                    scene,
                    yield_id,
                } => {
                    self.release_retainer_at_vocate(*id, *scene, *yield_id)
                        .await;
                }
                LuaTask::SendRetainerCount => {
                    self.send_retainer_count().await;
                }
                LuaTask::SetCondition { condition, on } => {
                    self.conditions.toggle_condition(*condition, *on);
                    self.send_conditions().await;
                }
                LuaTask::ReleaseRetainer { name } => {
                    self.release_retainer_by_name(name).await;
                }
                LuaTask::ToggleGlassesStyle { id } => {
                    self.toggle_glasses_style(*id).await;
                }
                LuaTask::ToggleGlassesStyleAll => {
                    let max_glasses_style_id = GLASSES_STYLES_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_glasses_style_id {
                        self.toggle_glasses_style(i).await;
                    }
                }
                LuaTask::ToggleOrnament { id } => {
                    self.toggle_ornament(*id).await;
                }
                LuaTask::SetAchievement { id, clear } => {
                    if *clear {
                        self.clear_achievement(*id);
                    } else {
                        self.complete_achievement(*id, true).await;
                    }
                }
                LuaTask::CheckAchievements => {
                    let completed = self.check_achievements(true).await;
                    self.send_notice(&format!(
                        "[achievement] {completed} achievement(s) completed. (Only some kinds of requirements are \
                         checked, see the fork's documentation.)"
                    ))
                    .await;
                }
                LuaTask::LearnFromItem { kind, id, item_id } => {
                    self.use_item(ItemUse::Learn {
                        kind: kind.clone(),
                        id: *id,
                        item: *item_id,
                    });
                }
                LuaTask::FeedCompanionOnion { item_id } => {
                    self.feed_companion_onion(*item_id).await;
                }
                LuaTask::ToggleOrnamentAll => {
                    let max_ornament_id = ORNAMENT_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_ornament_id {
                        self.toggle_ornament(i).await;
                    }
                }
                LuaTask::UnlockBuddyEquip { id } => {
                    self.unlock_buddy_equip(*id).await;
                }
                LuaTask::PayArcade { machine, mgp } => {
                    self.pay_arcade(*machine, *mgp).await;
                }
                LuaTask::GiveCompanionBarding { id } => {
                    self.give_companion_barding(*id).await;
                }
                LuaTask::UnlockBuddyEquipAll => {
                    let max_buddy_equip_id = BUDDY_EQUIP_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_buddy_equip_id {
                        self.unlock_buddy_equip(i).await;
                    }
                }
                LuaTask::ToggleChocoboTaxiStand { id } => {
                    self.toggle_chocobo_taxi_stand(*id).await;
                }
                LuaTask::RideChocoboTaxi {
                    taxi,
                    position,
                    rotation,
                } => {
                    self.begin_chocobo_taxi(*taxi, *position, *rotation).await;
                }
                LuaTask::ToggleChocoboTaxiStandAll => {
                    let max_chocobo_taxi_stand_id = CHOCOBO_TAXI_STANDS_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_chocobo_taxi_stand_id {
                        self.toggle_chocobo_taxi_stand(i).await;
                    }
                }
                LuaTask::ToggleCaughtFish { id } => {
                    self.toggle_caught_fish(*id).await;
                }
                LuaTask::ToggleCaughtFishAll => {
                    let max_caught_fish_id = CAUGHT_FISH_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_caught_fish_id {
                        self.toggle_caught_fish(i).await;
                    }
                }
                LuaTask::ToggleCaughtSpearfish { id } => {
                    self.toggle_caught_spearfish(*id).await;
                }
                LuaTask::ToggleCaughtSpearfishAll => {
                    let max_caught_spearfish_id = CAUGHT_SPEARFISH_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_caught_spearfish_id {
                        self.toggle_caught_spearfish(i).await;
                    }
                }
                LuaTask::ToggleTripleTriadCard { id } => {
                    self.toggle_triple_triad_card(*id).await;
                }
                LuaTask::ToggleTripleTriadCardAll => {
                    let max_triple_triad_card_id = TRIPLE_TRIAD_CARDS_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_triple_triad_card_id {
                        self.toggle_triple_triad_card(i).await;
                    }
                }
                LuaTask::ToggleAdventure { id } => {
                    self.toggle_adventure(*id, false).await;
                }
                LuaTask::ToggleAdventureAll => {
                    let max_adventure_id = ADVENTURE_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_adventure_id {
                        if i == 0 {
                            self.toggle_adventure(i, true).await;
                        } else {
                            self.toggle_adventure(i, false).await;
                        }
                    }
                }
                LuaTask::ToggleCutsceneSeen { id, value } => {
                    let index = self.game_data.lock().cutscene_work_index(*id);
                    match index {
                        Some(index) => self.toggle_cutscene_seen(index, *value).await,
                        None => tracing::warn!("Whether cutscene {id} was seen isn't kept"),
                    }
                }
                LuaTask::ToggleCutsceneSeenAll => {
                    let max_cutscene_seen_id = CUTSCENE_SEEN_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_cutscene_seen_id {
                        self.toggle_cutscene_seen(i, true).await;
                    }
                }
                LuaTask::ToggleMinion { id } => {
                    self.toggle_minion(*id).await;
                }
                LuaTask::UnlockMinion { id } => {
                    self.unlock_minion(*id).await;
                }
                LuaTask::ToggleMinionAll => {
                    let max_minion_id = MINION_BITMASK_SIZE as u32 * 8;

                    for i in 0..max_minion_id {
                        self.toggle_minion(i).await;
                    }
                }
                LuaTask::ToggleAetherCurrent { id } => {
                    self.toggle_aether_current(*id).await;
                }
                LuaTask::ToggleAetherCurrentAll => {
                    let max_aether_current_id = AETHER_CURRENT_BITMASK_SIZE as u32 * 8;

                    for i in AetherCurrentSheet::STARTING_ROW
                        ..(AetherCurrentSheet::STARTING_ROW + max_aether_current_id)
                    {
                        self.toggle_aether_current(i).await;
                    }
                }
                LuaTask::ToggleAetherCurrentCompFlgSet { id } => {
                    self.toggle_aether_current_comp_flg_set(*id).await;
                }
                LuaTask::ToggleAetherCurrentCompFlgSetAll => {
                    let max_aether_current_comp_flg_set_id =
                        AETHER_CURRENT_COMP_FLG_SET_BITMASK_SIZE as u32 * 8;

                    // AetherCurrentCompFlgSet starts at Index 1
                    for i in 1..max_aether_current_comp_flg_set_id {
                        self.toggle_aether_current_comp_flg_set(i).await;
                    }
                }
                LuaTask::SendSegment { segment } => {
                    self.send_segment(segment.clone()).await;
                }
                LuaTask::StartTalkEvent => {
                    if let Some(event) = events.last_mut() {
                        event
                            .0
                            .on_talk(
                                &event.1,
                                ObjectTypeId {
                                    object_id: self.player_data.character.actor_id,
                                    object_type: ObjectTypeKind::None,
                                },
                                player,
                                &mut *self,
                            )
                            .await;

                        continue_nesting = true;
                    }
                }
                LuaTask::AcceptQuest { id } => {
                    self.accept_quest(*id).await;
                }
                LuaTask::MountByEvent { mount } => {
                    self.mount_by_event(*mount).await;
                }
                LuaTask::QuestEffect { quest, on } => {
                    self.tell_quest_effect(*quest, *on).await;
                }
                LuaTask::MarkQuestCompleted { id } => {
                    self.mark_quest_completed(*id).await;
                }
                LuaTask::FinishQuest { id, optional_item } => {
                    // this means "all"
                    if *id == 65535 {
                        self.finish_all_quests().await;
                    } else {
                        self.finish_quest(*id, *optional_item).await;
                    }
                }
                LuaTask::GainStatusEffect {
                    effect_id,
                    effect_param,
                    duration,
                } => {
                    self.gain_effect(*effect_id, *effect_param, *duration).await;
                }
                LuaTask::RegisterForContent { content_id } => {
                    self.register_for_content(
                        [*content_id, 0, 0, 0, 0],
                        DutyFinderSetting::default(),
                    )
                    .await;
                }
                LuaTask::QuestSequence { id, sequence } => {
                    self.set_quest_sequence(*id, *sequence).await;
                }
                LuaTask::QuestVariable { id, index, value } => {
                    self.set_quest_variable(*id, *index, *value).await;
                }
                LuaTask::CancelQuest { id } => {
                    self.cancel_quest(*id).await;
                }
                LuaTask::IncompleteQuest { id } => {
                    // this means "all"
                    if *id == 65535 {
                        self.incomplete_all_quests().await;
                    } else {
                        self.incomplete_quest(*id).await;
                    }
                }
                LuaTask::SetHomepoint { homepoint } => {
                    self.player_data.aetheryte.homepoint = *homepoint as i32;

                    // Also update the client live
                    self.actor_control_self(ActorControlCategory::SetHomepoint {
                        id: *homepoint as u32,
                    })
                    .await;

                    self.handle
                        .send(ToServer::SetHomepoint(
                            self.player_data.character.actor_id,
                            *homepoint as i32,
                        ))
                        .await;
                }
                LuaTask::ReturnToHomepoint => {
                    self.warp_aetheryte(
                        self.player_data.aetheryte.homepoint as u32,
                        false,
                        WarpType::Return,
                        &player.zone_data,
                    )
                    .await;
                }
                LuaTask::JoinContent { id } => {
                    self.join_content(*id as u16, DutyFinderSetting::default())
                        .await;
                }
                LuaTask::JoinQuestBattle { id, zone_id } => {
                    self.join_quest_battle(*id, *zone_id).await;
                }
                LuaTask::EventAction { id } => {
                    // The progress bar is shown on whatever the current event is with.
                    let Some((_, event)) = events.last() else {
                        tracing::warn!("Tried to start event action {id} without an event!");
                        continue;
                    };
                    let target = event.actor_id;

                    let cast_time;
                    {
                        let mut game_data = self.game_data.lock();
                        cast_time = game_data.get_event_action_cast_time(*id);
                    }

                    self.actor_control_target(
                        self.player_data.character.actor_id,
                        target,
                        ActorControlCategory::EventAction { unk1: 1, id: *id },
                    )
                    .await;
                    self.event_action_id = *id;

                    self.handle
                        .send(ToServer::QuestEventAction(
                            self.id,
                            self.player_data.character.actor_id,
                            cast_time,
                            *id,
                        ))
                        .await;
                }
                LuaTask::BeginMateriaExtraction => {
                    self.begin_extraction();
                }
                LuaTask::FinishCastingGlamour => {
                    // NOTE: Needs a replay from retail, I guessed here because TBH who manually casts glamours anymore

                    if let Some(ClientTriggerCommand::PrepareCastGlamour {
                        dst_container_type,
                        dst_container_index,
                        src_container_type,
                        src_container_index,
                    }) = self.glamour_information
                    {
                        let Some(src_slot) = self
                            .player_data
                            .inventory
                            .get_item(src_container_type, src_container_index as u16)
                        else {
                            return true;
                        };
                        let Some(dst_slot) = self
                            .player_data
                            .inventory
                            .get_item_mut(dst_container_type, dst_container_index as u16)
                        else {
                            return true;
                        };

                        dst_slot.glamour_id = src_slot.item_id;

                        // The client needs to be informed about the new glamoured item, but this is extreme...
                        self.send_inventory().await;
                        self.inform_equip().await;

                        self.send_conditions().await; // So the client gets unstuck.
                    }
                    if let Some(ClientTriggerCommand::PrepareRemoveGlamour {
                        dst_container_type,
                        dst_container_index,
                    }) = self.glamour_information
                    {
                        let Some(dst_slot) = self
                            .player_data
                            .inventory
                            .get_item_mut(dst_container_type, dst_container_index as u16)
                        else {
                            return true;
                        };

                        dst_slot.glamour_id = 0;

                        // The client needs to be informed about the new glamoured item, but this is extreme...
                        self.send_inventory().await;
                        self.inform_equip().await;

                        self.send_conditions().await; // So the client gets unstuck.
                    }

                    // Reset information so it's not accidentally reused.
                    self.glamour_information = None;
                }
                LuaTask::OpenGatheringWindow => {
                    if let Some(event) = events.last() {
                        self.open_gathering_point(&event.1).await;
                    }
                }
                LuaTask::GatheringAction { action_id } => {
                    let event = events.last().map(|(_, event)| event);
                    self.use_gathering_action(*action_id, player, event).await;
                }
                LuaTask::PlayScene {
                    scene,
                    scene_flags,
                    params,
                } => {
                    if let Some(event) = events.last() {
                        self.event_scene(&event.1, *scene, *scene_flags, params.clone())
                            .await;
                    } else {
                        tracing::warn!(
                            "Something tried to call play_scene({scene}, {scene_flags}, {params:?}) but there was no active event! This is a bug!"
                        );
                    }
                }
                LuaTask::ResumeEvent {
                    scene,
                    resume_id,
                    params,
                } => {
                    if let Some(event) = events.last() {
                        self.resume_event(event.1.id, *scene, *resume_id, params.clone())
                            .await;
                    } else {
                        tracing::warn!(
                            "Something tried to call resume_event({scene}, {resume_id}, {params:?}) but there was no active event! This is a bug!"
                        );
                    }
                }
                LuaTask::TeleportByTicket {
                    item_id,
                    territory_id,
                    pop_range_id,
                } => {
                    self.use_item(ItemUse::Ticket {
                        item: *item_id,
                        territory: *territory_id,
                        pop_range: *pop_range_id,
                    });
                }
                LuaTask::RedeemMgpVoucher { item_id, mgp } => {
                    self.use_item(ItemUse::MgpVoucher {
                        item: *item_id,
                        mgp: *mgp,
                    });
                }
                LuaTask::RedeemSealVoucher { item_id, seals } => {
                    self.use_item(ItemUse::SealVoucher {
                        item: *item_id,
                        seals: *seals,
                    });
                }
                LuaTask::OpenCoffer { item_id } => {
                    self.use_item(ItemUse::Coffer { item: *item_id });
                }
                LuaTask::ToggleHowTo { value, id } => {
                    if *value {
                        self.player_data.unlock.seen_active_help.clear(*id);
                    } else {
                        self.player_data.unlock.seen_active_help.set(*id);
                    }
                }
                LuaTask::SendMailboxStatus => {
                    self.send_mailbox_status().await;
                }
                LuaTask::SetGrandCompany { company } => {
                    // Retail (Bob's Chronofoil capture c99fe374, enlisting): the company's achievement, then
                    // GrandCompanyInfo.
                    self.set_grand_company(*company);
                    self.check_achievements(true).await;
                    self.send_grand_company_info().await;
                }
                LuaTask::SetGrandCompanyRank { rank } => {
                    self.set_grand_company_rank(*rank);
                    self.send_grand_company_info().await;
                }
                LuaTask::PromoteGrandCompany => {
                    self.promote_grand_company().await;
                }
                LuaTask::NameCompanion { scene, yield_id } => {
                    self.name_companion(*scene, *yield_id).await;
                }
                LuaTask::FinishDyeing => {
                    if let Some(dye_information) = &self.dyeing_information {
                        // TODO: consume the dye

                        let Some(dst_slot) = self.player_data.inventory.get_item_mut(
                            dye_information.target_container,
                            dye_information.target_slot as u16,
                        ) else {
                            return true;
                        };

                        dst_slot.stains = [dye_information.dye1, dye_information.dye2];

                        // The client needs to be informed about the newly dyed item, but this is extreme...
                        self.send_inventory().await;
                        self.inform_equip().await;

                        self.send_conditions().await; // So the client gets unstuck.
                        self.dyeing_information = None;
                    } else {
                        tracing::warn!("finish_dyeing called without dye information prepared?!");
                    }
                }
                LuaTask::SetCustomize { customize } => {
                    self.player_data.customize.chara_make.customize = customize.clone();
                    {
                        let mut database = self.database.lock();
                        database.commit_customize(&self.player_data);
                    }
                    self.respawn_player(false).await;
                }
                LuaTask::ToServer(msg) => {
                    self.handle.send(msg.clone()).await;
                }
                LuaTask::GoToOldLocation { warp_type } => {
                    self.go_to_old_location(*warp_type, &player.zone_data).await;
                }
                LuaTask::ResidentialWardChosen { ward } => {
                    self.actor_control_self(ActorControlCategory::ResidentialWardChosen {
                        unk: 0,
                        ward: *ward,
                    })
                    .await;
                }
            }
        }

        // We want to process again, since we probably added more tasks.
        // If we *don't* do this there is a pretty big delay before this can happen again.
        if run_finish_event {
            // Inform the parent that its nested event finished
            if let Some(event) = events.last() {
                event
                    .0
                    .on_nested_event_finished(
                        &event.1,
                        self,
                        last_nested_event_id,
                        &last_nested_args,
                        player,
                    )
                    .await;
                // An event that goes on (its script set CONTINUES_AFTER_NESTED) plays what it queued next.
                if event.0.continues_after_nested() {
                    return true;
                }
            }

            return true;
        }

        continue_nesting
    }

    /// Reloads Global.lua
    pub async fn reload_scripts(&mut self) {
        {
            let mut lua = self.lua.lock();
            if let Err(err) = lua.init(self.game_data.clone(), self.database.clone()) {
                tracing::warn!("Failed to load Init.lua: {:?}", err);
            }
        }

        // Then inform the server state to reload its own state as well
        self.handle.send(ToServer::ReloadScripts).await;
    }
}

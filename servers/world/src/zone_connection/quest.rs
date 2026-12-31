//! Quests!

use icarus::Quest::QuestSheet;
use mlua::Function;

use crate::{
    Event, EventHandler, ItemInfoQuery, ItemRow, LuaEventHandler, ToServer, ZoneConnection,
    common::adjust_quest_id,
    event::quest_script_path,
    inventory::{CurrencyKind, ITEM_FLAG_HQ, Item, Storage},
    lua::{KawariLua, LuaPlayer, LuaTask},
    scenario_guide::{GuideShown, guide_as_taken},
    server::drop_rates,
    zone_connection::PersistentQuest,
};
use kawari::{
    common::{ContainerType, HandlerId, HandlerType, ObjectId},
    config::get_config,
    constants::COMPLETED_QUEST_BITMASK_SIZE,
    ipc::zone::{
        ActiveQuest, ActorControlCategory, EventLogMessage, MapMarkers, QuestActiveList,
        QuestTracker, ServerZoneIpcData, ServerZoneIpcSegment, TrackedQuest,
    },
};

/// The unlock link for retainers, and the quest that gives it: The Scions of the Seventh Dawn (its Quest row's
/// UnlockLink, `docs/src/fork/quests.md`.)
pub const RETAINER_UNLOCK_LINK: u32 = 3;
pub const RETAINER_UNLOCK_QUEST: u32 = 509;
/// My Little Chocobo's Grand Company saddle (quest, BuddyEquip row), given and worn as it ends: retail's 5 for the Twin
/// Adders' 700 (Bob's Chronofoil capture 0845b9a2) and 9 for the Immortal Flames' 702 (bab8c255); the Maelstrom's 701
/// isn't recorded, 1 is that company's BuddyEquip row with Order 1, as the other two are.
const COMPANY_SADDLES: [(u32, u32); 3] = [(700, 5), (701, 1), (702, 9)];

/// The quests that complete an AetherCurrentCompFlgSet (flying) as they're finished: The Ultimate Weapon (4522) and
/// A Realm Reborn's set, 19 (Bob's Chronofoil capture 9ba7d981, 2026-11-17.) No sheet column for it has been found.
pub const QUEST_FLYING_SETS: [(u32, u32); 1] = [(4522, 19)];
/// The aether current ID retail's ActorControlSelf 164 carried for it (past the currents', so the client does nothing
/// for one current.)
const FLYING_SET_CURRENT_ID: u32 = 2818308;
/// LogMessage 1306, "Mount speed at <place> has increased."
const MOUNT_SPEED_LOG_MESSAGE: u32 = 1306;

/// The packet that tells the Scenario Guide what to show.
fn guide_packet(guide: &GuideShown) -> ServerZoneIpcData {
    match guide {
        GuideShown::Underway {
            quest,
            last_completed,
        } => ServerZoneIpcData::AcceptQuest {
            quest_id: *quest,
            last_completed: *last_completed,
        },
        GuideShown::Next {
            last_completed,
            next,
        } => {
            let mut next_quests = [0u16; 3];
            let mut issuer_locations = [0u32; 3];
            for (i, (quest, location)) in next.iter().take(3).enumerate() {
                next_quests[i] = *quest as u16;
                issuer_locations[i] = *location;
            }
            ServerZoneIpcData::ScenarioGuide {
                last_completed: *last_completed,
                next_quests,
                issuer_locations,
            }
        }
    }
}

/// A journal slot with nothing in it: quest 0.
fn empty_quest_slot() -> PersistentQuest {
    PersistentQuest {
        id: 0,
        sequence: 0,
        variables: [0; 6],
        accept_class_job: 0,
    }
}

/// Puts a quest just accepted in the journal's first empty slot, as retail does (418 of 418 in 70 Chronofoil
/// captures, 50 of them into a gap below a slot in use), and says which.
pub(crate) fn place_quest(active: &mut Vec<PersistentQuest>, quest: PersistentQuest) -> usize {
    match active.iter().position(|slot| slot.id == 0) {
        Some(slot) => {
            active[slot] = quest;
            slot
        }
        None => {
            active.push(quest);
            active.len() - 1
        }
    }
}

/// Empties journal slot `index`. The quests in the other slots stay where they are, as the client's do (retail's
/// UpdateQuest of the one slot: 62 of 417 emptied below a slot in use, none of those moved); empty slots at the end
/// aren't kept.
pub(crate) fn clear_quest_slot(active: &mut Vec<PersistentQuest>, index: usize) {
    if let Some(slot) = active.get_mut(index) {
        *slot = empty_quest_slot();
    }
    while active.last().is_some_and(|slot| slot.id == 0) {
        active.pop();
    }
}

/// The journal slots tracked: the first five with a quest in them.
pub(crate) fn tracked_slots(active: &[PersistentQuest]) -> [TrackedQuest; 5] {
    let mut tracked = [TrackedQuest::default(); 5];
    let in_use = active.iter().enumerate().filter(|(_, slot)| slot.id != 0);
    for (entry, (index, _)) in tracked.iter_mut().zip(in_use) {
        *entry = TrackedQuest {
            active: true,
            quest_index: index as u8,
        };
    }
    tracked
}

impl ZoneConnection {
    /// What the client is sent for one of our active quests.
    fn active_quest_entry(quest: &PersistentQuest) -> ActiveQuest {
        ActiveQuest {
            id: quest.id,
            sequence: quest.sequence,
            accept_class_job: quest.accept_class_job,
            bitflags: quest.variables,
            ..Default::default()
        }
    }

    /// Empties the journal slot `index` and tells the client so: retail's UpdateQuest of that slot with nothing in it
    /// (`clear_quest_slot`.)
    async fn clear_quest(&mut self, index: usize) {
        clear_quest_slot(&mut self.player_data.quest.active.0, index);
        self.send_emptied_quest_slot(index).await;
    }

    /// Retail's UpdateQuest for a slot just emptied: its index and 20 zero bytes.
    async fn send_emptied_quest_slot(&mut self, index: usize) {
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::UpdateQuest {
            index: index as u8,
            quest: ActiveQuest::default(),
        });
        self.send_ipc_self(ipc).await;
    }

    /// The journal slot of an active quest.
    fn quest_slot(&self, adjusted_id: u32) -> Option<usize> {
        self.player_data
            .quest
            .active
            .0
            .iter()
            .position(|quest| quest.id as u32 == adjusted_id)
    }

    /// The quest a won quest battle moves on: the QuestBattle sheet's (`sheet_quest`, a Quest row ID) when it's one
    /// being done, otherwise the active quest whose QUESTBATTLE parameters name the battle. Trial by Wind's row
    /// (54) doesn't name quest 91, so its win moved nothing and the battle was offered again and again (Bob's bundle
    /// of 2026-10-27.)
    pub fn quest_for_quest_battle(&self, quest_battle_id: u32, sheet_quest: u32) -> u32 {
        if self.quest_slot(adjust_quest_id(sheet_quest)).is_some() {
            return sheet_quest;
        }
        let active: Vec<u32> = self
            .player_data
            .quest
            .active
            .0
            .iter()
            .filter(|quest| quest.id != 0)
            .map(|quest| quest.id as u32 + QuestSheet::STARTING_ROW)
            .collect();
        let mut game_data = self.game_data.lock();
        active
            .into_iter()
            .find(|quest| {
                (0..4).any(|n| {
                    game_data.quest_param(*quest, &format!("QUESTBATTLE{n}")) == Some(quest_battle_id)
                })
            })
            .unwrap_or_else(|| {
                tracing::warn!(
                    "Quest battle {quest_battle_id}: its sheet's quest {sheet_quest} isn't being done, and no active quest names the battle"
                );
                sheet_quest
            })
    }

    /// Sends the current state of the quest in `slot` to the client.
    async fn send_quest_update(&mut self, slot: usize) {
        let Some(quest) = self.player_data.quest.active.0.get(slot) else {
            return;
        };

        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::UpdateQuest {
            index: slot as u8,
            quest: Self::active_quest_entry(quest),
        });
        self.send_ipc_self(ipc).await;
    }

    pub async fn send_active_quests(&mut self) {
        let mut quests = Vec::new();
        for quest in &self.player_data.quest.active.0 {
            quests.push(Self::active_quest_entry(quest));
        }

        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::QuestActiveList(QuestActiveList {
            quests,
        }));
        self.send_ipc_self(ipc).await;
    }

    /// Tells the client which main scenario quest to show in the Scenario Guide, see `GameData::get_scenario_guide`: the
    /// one underway (the AcceptQuest packet), else what's next (ScenarioGuide.) Only when it changed.
    pub async fn send_scenario_guide(&mut self) {
        let completed = &self.player_data.quest.completed;
        let active = &self.player_data.quest.active.0;
        let guide = self.game_data.lock().get_scenario_guide(
            |id| completed.contains(id),
            |id| active.iter().any(|quest| quest.id as u32 == id),
            self.scenario_guide_sent.as_ref(),
            self.player_data.classjob.current_class as u8,
            self.player_data.classjob.first_class as u8,
            self.player_data.grand_company.active_company as u8,
        );
        let Some(guide) = guide else {
            tracing::info!("Scenario Guide: no main scenario quest to show");
            return;
        };
        let anew = std::mem::take(&mut self.tell_scenario_guide_anew);
        if !anew
            && self
                .scenario_guide_sent
                .as_ref()
                .is_some_and(|sent| sent.same_as(&guide))
        {
            return;
        }
        tracing::info!("Scenario Guide: {guide:?} (next: quest, issuer location)");
        let ipc = ServerZoneIpcSegment::new(guide_packet(&guide));
        self.send_ipc_self(ipc).await;
        self.scenario_guide_sent = Some(guide);
    }

    /// The map markers for the quests the player could take up in this zone (`GameData::quest_map_markers`), as
    /// retail sends them (Bob's Chronofoil captures da424662 and d3379099): ActorControlSelf 511 with `flags`, the
    /// markers in the smallest UpdateMapMarkers that holds them (2, 4, 8, 16 or 32; none when there are none), then
    /// 512.
    /// Retail's flags: 63 a moment after entering a zone, 27 as a quest is completed (before its journal update, the
    /// list without it and with what it opened), 1 otherwise: twice on a class change and after inventory changes.
    /// The client works out from them more than the map: Kawari sent none at all, and the guide's class quest below
    /// the Main Scenario Guide kept the quest just completed until the next login, on a class change too (Bob's
    /// bundle 20261112-222427: O Brother, Where Art Thou after it was done, Following in His Footsteps underway).
    pub async fn send_map_markers(&mut self, flags: u32) {
        let territory = self.player_data.volatile.zone_id as u16;
        let markers = {
            let level = self.current_level(&self.game_data.lock());
            let completed = &self.player_data.quest.completed;
            let active = &self.player_data.quest.active.0;
            let (festivals, phases) =
                crate::server::game_events::festivals(self.config.active_festivals);
            let festivals: Vec<(u16, u16)> = festivals.into_iter().zip(phases).collect();
            let highest_level = self
                .player_data
                .classjob
                .levels
                .0
                .iter()
                .copied()
                .max()
                .unwrap_or(level);
            self.game_data.lock().quest_map_markers(
                territory,
                |id| completed.contains(id),
                |id| active.iter().any(|quest| quest.id as u32 == id),
                self.player_data.classjob.current_class as u8,
                level,
                highest_level,
                self.player_data.grand_company.active_company as u8,
                &festivals,
            )
        };
        tracing::debug!("Map markers ({flags}) in {territory}: {markers:?}");
        self.actor_control_self(ActorControlCategory::MapMarkerUpdateBegin { flags })
            .await;
        for chunk in markers.chunks(32) {
            let list = MapMarkers::new(chunk);
            let data = match chunk.len() {
                // One or two: retail's 32-byte packet (capture 1277d60a: 52 of them, UpdateMapMarkers4 only for three
                // and four.)
                0..=2 => ServerZoneIpcData::UpdateMapMarkers2(list),
                3..=4 => ServerZoneIpcData::UpdateMapMarkers4(list),
                5..=8 => ServerZoneIpcData::UpdateMapMarkers8(list),
                9..=16 => ServerZoneIpcData::UpdateMapMarkers16(list),
                _ => ServerZoneIpcData::UpdateMapMarkers32(list),
            };
            self.send_ipc_self(ServerZoneIpcSegment::new(data)).await;
        }
        self.actor_control_self(ActorControlCategory::MapMarkerUpdateEnd)
            .await;
    }

    /// Puts the completed quests right (`repair_quests_marked_as_zero`, `catch_up_finished_with`). At login it runs
    /// before the ZoneInit, whose layer filter key is picked from them: Bob's mark of 2026-12-10 ("I had to reset the
    /// solar to fix it"), the first login after 3882's pair was added, came into the Rising Stones with the old key
    /// (98265) while the completed quests sent right after had 1355; only the next ActorSetPos (the Solar's door)
    /// carried 98267.
    pub fn bring_completed_quests_up_to_date(&mut self) {
        repair_quests_marked_as_zero(&mut self.player_data.quest.completed);
        catch_up_finished_with(&mut self.player_data.quest.completed);
    }

    pub async fn send_quest_information(&mut self) {
        self.bring_completed_quests_up_to_date();
        // (The whole journal goes out with this, which the client takes as it is at login: the gaps close.)
        if self.initial_login {
            self.player_data
                .quest
                .active
                .0
                .retain(|quest| quest.id != 0);
        }
        self.send_active_quests().await;

        // quest complete list
        {
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::QuestCompleteList {
                completed_quests: self.player_data.quest.completed.data.clone(),
                unlocked_map_markers: self.player_data.quest.unlocked_map_markers.data.clone(),
            });
            self.send_ipc_self(ipc).await;
        }

        // legacy quest complete list
        {
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::LegacyQuestList {
                bitmask: self.player_data.quest.completed_legacy.data.clone(),
            });
            self.send_ipc_self(ipc).await;
        }

        // levequest complete list
        {
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::LevequestCompleteList {
                completed_levequests: self.player_data.quest.completed_levequests.data.clone(),
                unk2: Vec::default(),
            });
            self.send_ipc_self(ipc).await;
        }

        self.send_quest_tracker().await;
    }

    pub async fn accept_quest(&mut self, id: u32) {
        let adjusted_id = adjust_quest_id(id);

        // A main scenario quest is the Scenario Guide's from here (retail told it with no quest completed last); any other
        // isn't its business: told of one, it stopped (`AcceptQuest` in core/src/ipc/zone/server/mod.rs.)
        let main_scenario = self.game_data.lock().is_main_scenario_quest(adjusted_id);
        if let Some(guide) = guide_as_taken(adjusted_id, main_scenario) {
            let ipc = ServerZoneIpcSegment::new(guide_packet(&guide));
            self.send_ipc_self(ipc).await;
            self.scenario_guide_sent = Some(guide);
        }

        // Add it to our own internal data model, then update its slot in the journal
        let slot = place_quest(
            &mut self.player_data.quest.active.0,
            PersistentQuest {
                id: adjusted_id as u16,
                sequence: 0xFF,
                variables: [0; 6],
                accept_class_job: self.player_data.classjob.current_class as u8,
            },
        );
        // The markers without it come before the journal's update, as retail.
        self.send_map_markers(MAP_MARKERS_CHANGED).await;
        self.send_quest_update(slot).await;

        self.send_quest_tracker().await;
    }

    /// `optional_item` is the reward the player picked (an item id, as the client returns it), or 0.
    pub async fn finish_quest(&mut self, id: u32, optional_item: u32) {
        let adjusted_id = adjust_quest_id(id);

        // Out of our own data model: its slot emptied, the others where they are (`clear_quest_slot`.)
        let emptied = self.quest_slot(adjusted_id);
        if let Some(index) = emptied {
            clear_quest_slot(&mut self.player_data.quest.active.0, index);
        }

        // Grant rewards
        let mut rewards;
        {
            let mut game_data = self.game_data.lock();
            let level = self.current_level(&game_data);
            rewards = game_data.get_quest_rewards(id, level);
        }
        // At the owner's rates (`server/drop_rates.rs`.)
        rewards.0 = drop_rates::exp(rewards.0, "quests");
        rewards.1 = drop_rates::gil(rewards.1, "quests");

        // The items it always gives, and the optional reward they picked, as long as it's really one of this quest's.
        let mut reward_items: Vec<Item> = Vec::new();
        // The gear among them, for the pop-ups after the slots (`show_obtained_gear`.)
        let mut gear = Vec::new();
        {
            let mut game_data = self.game_data.lock();
            let mut given = game_data.get_quest_reward_items(id);
            if optional_item != 0 {
                match game_data.get_quest_optional_reward(id, optional_item) {
                    Some(quantity) => given.push((optional_item, quantity as u32)),
                    None => tracing::warn!(
                        "Quest {id} doesn't have {optional_item} as an optional reward, so it wasn't given!"
                    ),
                }
            }
            for (item_id, count) in given {
                let Some(info) = game_data.get_item_info(ItemInfoQuery::ById(item_id)) else {
                    continue;
                };
                let mut item = Item::new(&info, count as i32);
                if RECORDED_HQ_REWARDS.contains(&item_id) {
                    item.item_flags |= ITEM_FLAG_HQ;
                }
                if is_gear(&info) {
                    gear.push(shown_item_id(&item));
                }
                reward_items.push(item);
            }
        }
        // Those there's room for, once what was handed in is out of the bags.
        let mut room = self.player_data.inventory.clone();
        room.take_handed_in();
        reward_items.retain(|item| {
            let fits = room.add_obtained_item(*item);
            if !fits {
                tracing::error!(
                    "Couldn't add the reward {} for quest {id}, the inventory is full!",
                    item.item_id
                );
                gear.retain(|gear| *gear != shown_item_id(item));
            }
            fits
        });

        // The log lines for the rewards come first, as retail (Bob's Chronofoil captures): the gil (LogMessage 1605),
        // then each item given (1606, or 1607 with a count.)
        if rewards.1 > 0 {
            self.send_reward_log(QUEST_REWARD_GIL_LOG, vec![rewards.1])
                .await;
        }
        for item in &reward_items {
            self.send_item_reward_log(shown_item_id(item), item.quantity.max(0) as u32)
                .await;
        }

        // Then what the quest's last trade handed over: its slot emptied and NpcTradeTaken, before any other slot
        // (Bob's Chronofoil capture df31880a: all eleven first hand-ins of the crafters and gatherers.)
        if std::mem::take(&mut self.trade_with_reward) {
            if self.player_data.inventory.take_handed_in() > 0 {
                self.send_inventory().await;
            }
            self.send_npc_trade_taken().await;
        }

        // Add gil
        self.player_data.inventory.currency.get_slot_mut(0).quantity = self
            .player_data
            .inventory
            .currency
            .get_slot_mut(0)
            .quantity
            .saturating_add_unsigned(rewards.1);
        self.send_inventory().await;

        // Its currency (Grand Company seals), after the gil as retail (Bob's Chronofoil captures b8432613 and c99fe374:
        // 300 Serpent Seals in the currency's slot 2, 300 Flame Seals in slot 3, then LogMessage 1300 with the company
        // and the count.)
        let company = self.player_data.grand_company.active_company as u8;
        let currency = self.game_data.lock().get_quest_currency_reward(id, company);
        if let Some((currency_id, count)) = currency {
            self.give_quest_currency(id, currency_id, count).await;
        }

        if !reward_items.is_empty() {
            for item in reward_items {
                self.player_data.inventory.add_obtained_item(item);
            }
            self.send_inventory().await;
        }
        self.show_obtained_gear(gear).await;

        // Then the EXP (retail: after the gil and items.)
        if rewards.0 > 0 {
            self.add_exp(rewards.0 as i32).await;
        }

        // A class's joining quest unlocks it (its CLASSJOB parameter), after the EXP as retail.
        self.unlock_quest_classjob(id).await;
        // A job's first quest gives its soul crystal, after the EXP as retail.
        self.give_job_soul_crystal(id).await;

        // The allied society it introduces, and the achievement for meeting it, before the markers as retail (Voyce of
        // Concern, Bob's Chronofoil capture 7a4214b7.)
        self.grant_quest_society_rank(adjusted_id).await;
        // Flying and riding speed it opens (The Ultimate Weapon's, the same order on retail: after the achievement
        // and the ScenarioGuide, before the EventFinish; Bob's Chronofoil capture 9ba7d981.)
        self.grant_quest_travel(adjusted_id).await;

        // Retail's map markers come before the journal's update, already without this quest and with what it
        // opened (flags 27: `send_map_markers`.)
        self.player_data.quest.completed.set(adjusted_id);
        // The quests retail finishes with this one (`finished_with`), told after it below.
        let retired: Vec<u16> = finished_with(adjusted_id as u16)
            .into_iter()
            .filter(|retired| !self.player_data.quest.completed.contains(*retired as u32))
            .collect();
        for quest in &retired {
            self.player_data.quest.completed.set(*quest as u32);
        }
        // What the Scenario Guide shows now, before the markers. A main scenario quest done tells it anew even if another
        // underway stays (retail's 3765 again, with 3764 last, as 528 was done.)
        if self.game_data.lock().is_main_scenario_quest(adjusted_id) {
            self.tell_scenario_guide_anew = true;
        }
        self.send_scenario_guide().await;
        self.send_map_markers(MAP_MARKERS_QUEST_COMPLETED).await;

        // Its slot emptied, as retail: an UpdateQuest of that slot with nothing in it, right before the FinishQuest.
        // Until 2026-12-13 the quests after it moved up a slot and the whole journal was sent again
        // (QuestActiveList), which the client doesn't take over a slot that holds another quest: Bob finished
        // Through the Maelstrom (1363, slot 0) with Legacy of Allag (1709) in slot 1, and his journal kept 1363 and
        // lost 1709 (his mark of 2026-12-13, server capture zone-1797154305.) Retail never sends the list after
        // login, never moves a quest to another slot, and puts a new one in the first empty slot (417 slots
        // emptied, 62 of them below one in use; 418 accepted, 50 of them into such a gap; 70 Chronofoil captures.)
        if let Some(index) = emptied {
            self.send_emptied_quest_slot(index).await;
        }
        self.grant_quest_unlocks(id, true).await;
        // An aethernet destination that waited for this quest (the White Wolf Gate's.)
        self.learn_aethernet_extras().await;

        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::FinishQuest {
            quest_id: adjusted_id as u16,
            flag1: 1,
            flag2: 1,
        });
        self.send_ipc_self(ipc).await;

        // Those finished with it, right after it, in ascending order.
        for retired in retired {
            if let Some(index) = self.quest_slot(retired as u32) {
                self.clear_quest(index).await;
            }
            let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::FinishQuest {
                quest_id: retired,
                flag1: 1,
                flag2: 1,
            });
            self.send_ipc_self(ipc).await;
        }

        self.send_quest_tracker().await;

        self.check_achievements(true).await;
    }

    /// The class or job a quest's completion unlocks: its CLASSJOB parameter, which every class's joining quest has
    /// (Way of the Gladiator for the other classes, ClsGla011_00285, CLASSJOB 1; the Rogue's My First Daggers; the
    /// level 30 jobs' first quests: 25 quests in the Quest sheet.) Nothing else in the sheets says so: the ClassJob
    /// sheet's UnlockQuest is 0 for the base classes, and the Quest sheet's ClassJobUnlock is the class a quest belongs
    /// to (Way of the Gladiator for Gladiators and So You Want to Be a Gladiator have it, the one that unlocks doesn't.)
    /// A class already unlocked (a crafter's later quests that carry the parameter too) is left as it is. Retail, as a
    /// Conjurer finished 285 (Bob's Chronofoil capture d3379099, 2026-11-04): after the quest's EXP, UnlockClass (8)
    /// with the class, ActorControlSelf 257 (the owner, 0, 0xE0000000, 1, 1) and 260 (0, 0, 7: the pet hotbar's,
    /// as for a class change), then SetLevel (9) with the class and its starting level; the class then shows as
    /// unlocked and its weapon can be equipped.
    async fn unlock_quest_classjob(&mut self, quest_id: u32) {
        let (classjob_id, starting_level) = {
            let mut game_data = self.game_data.lock();
            let Some(classjob_id) = game_data
                .get_quest_variables(quest_id)
                .into_iter()
                .find(|(name, _)| name == "CLASSJOB")
                .map(|(_, value)| value)
            else {
                return;
            };
            let starting_level = game_data
                .get_starting_level(classjob_id as u16)
                .unwrap_or(1);
            (classjob_id, starting_level)
        };
        if classjob_id == 0
            || self
                .level_for(classjob_id as u16)
                .is_none_or(|level| level > 0)
        {
            return;
        }
        tracing::info!("Quest {quest_id} unlocks class {classjob_id} (level {starting_level})");
        self.set_level_for(classjob_id as u8, starting_level as u16);
        self.actor_control_self(ActorControlCategory::UnlockClass { classjob_id })
            .await;
        self.clear_pet_hotbar().await;
        self.actor_control_self(ActorControlCategory::SetLevel {
            classjob_id,
            level: starting_level as u32,
        })
        .await;
        // A new Beastmaster's beasts, none yet (retail's, Bob's Chronofoil capture 811cb228.)
        if classjob_id == super::unlock::CLASSJOB_BEASTMASTER as u32 {
            self.send_beasts().await;
        }
    }

    /// A job's first quest (the ClassJob row whose UnlockQuest it is) gives that job's soul crystal (its
    /// ItemSoulCrystal) into the bags. Retail, after Seer Folly's EXP (Bob's Chronofoil capture 8d550e33, 2026-11-05: a
    /// conjurer, the White Mage's 4547): InventoryActionAck (0xFFFFFFFF, 6), ActorControlSelf 540 with the quest's
    /// HOW_TO_JOB (94), the crystal's slot (the first free one in the bags), LogMessage 789 (ActorControlSelf 517) with
    /// the item and EventLogMessage 750 with it, then the quest's FinishQuest. The Quest sheet doesn't list the crystal
    /// among its items (its OtherReward, 15, names it in the journal). Nothing if they have it already.
    async fn give_job_soul_crystal(&mut self, quest_id: u32) {
        const SOUL_CRYSTAL_LOG: u32 = 750;
        let (item, how_to) = {
            let mut game_data = self.game_data.lock();
            let Some((classjob_id, item_id)) = game_data.get_job_unlocked_by_quest(quest_id) else {
                return;
            };
            tracing::info!("Quest {quest_id} gives job {classjob_id}'s soul crystal {item_id}");
            let how_to = game_data
                .get_quest_variables(quest_id)
                .into_iter()
                .find(|(name, _)| name == "HOW_TO_JOB")
                .map(|(_, value)| value);
            let item = game_data
                .get_item_info(ItemInfoQuery::ById(item_id))
                .map(|info| Item::new(&info, 1));
            (item, how_to)
        };
        let Some(item) = item else {
            return;
        };
        let item_id = item.item_id;
        let inventory = &mut self.player_data.inventory;
        if inventory.find_soul_crystal(item_id).is_some()
            || inventory.count_in_bags(item_id) > 0
            || (inventory.equipped.soul_crystal.item_id == item_id
                && inventory.equipped.soul_crystal.quantity > 0)
        {
            return;
        }
        let Some((container, slot)) = self.player_data.inventory.add_obtained_item_at(item) else {
            tracing::error!(
                "Couldn't give the soul crystal {item_id} for quest {quest_id}, the inventory is full!"
            );
            return;
        };
        self.send_inventory_ack(u32::MAX).await;
        if let Some(how_to) = how_to {
            self.actor_control_self(ActorControlCategory::JobHowTo { how_to })
                .await;
        }
        self.send_inventory_slot(container, slot).await;
        self.actor_control_self(ActorControlCategory::LogMessagePlayer {
            log_message: OBTAINED_POP_UP,
            param1: item_id,
            param2: 0,
            param3: 0,
            param4: 0,
            param5: 0,
        })
        .await;
        self.send_reward_log(SOUL_CRYSTAL_LOG, vec![item_id]).await;
    }

    /// A quest's currency reward. A Grand Company's seals go in their own slot of the currency (1-3), with retail's
    /// log line (LogMessage 1300: the company, the count); anything else as an obtained item.
    async fn give_quest_currency(&mut self, quest_id: u32, currency_id: u32, count: u32) {
        let company = match CurrencyKind::from_repr(currency_id) {
            Some(CurrencyKind::StormSeal) => 1,
            Some(CurrencyKind::SerpentSeal) => 2,
            Some(CurrencyKind::FlameSeal) => 3,
            _ => 0,
        };
        if company == 0 {
            let item = {
                let mut game_data = self.game_data.lock();
                game_data
                    .get_item_info(ItemInfoQuery::ById(currency_id))
                    .map(|info| Item::new(&info, count as i32))
            };
            if item.is_some_and(|item| self.player_data.inventory.add_obtained_item(item)) {
                self.send_item_reward_log(currency_id, count).await;
                self.send_inventory().await;
            } else {
                tracing::error!("Couldn't add the currency {currency_id} for quest {quest_id}");
            }
            return;
        }
        self.give_company_seals(company, count).await;
    }

    /// Seals of a Grand Company (1 the Maelstrom, 2 the Twin Adder, 3 the Immortal Flames), in their slot of the
    /// currency, with retail's log line (LogMessage 1300: the company, the count; a quest's reward in Bob's captures).
    /// Up to what the player's rank in it holds (GrandCompanyRank's MaxSeals: 10,000 at the first), as retail caps
    /// them. A quest's reward and the Hunting Log's (`zone_connection/hunting_log.rs`) both come through here.
    pub async fn give_company_seals(&mut self, company: u32, count: u32) {
        const LOG_MESSAGE_SEALS: u32 = 1300;
        /// "You were unable to receive all the company seals."
        const LOG_MESSAGE_NOT_ALL_SEALS: u32 = 1301;
        const LOG_MESSAGE: u32 = 517;
        let currency = match company {
            1 => CurrencyKind::StormSeal,
            2 => CurrencyKind::SerpentSeal,
            3 => CurrencyKind::FlameSeal,
            _ => return,
        };
        let cap = self
            .player_data
            .grand_company
            .company_ranks
            .0
            .get(company as usize - 1)
            .copied()
            .and_then(|rank| self.game_data.lock().get_gc_rank_seals(rank))
            .map(|(max, _)| max)
            .filter(|max| *max > 0);
        let slot = company as u16;
        let seals = self.player_data.inventory.currency.get_slot_mut(slot);
        seals.item_id = currency as u32;
        let wanted = seals.quantity.saturating_add_unsigned(count);
        seals.quantity = cap.map_or(wanted, |cap| wanted.min(cap as i32));
        let all_received = seals.quantity == wanted;
        self.send_inventory_ack(u32::MAX).await;
        self.send_inventory_slot(ContainerType::Currency, slot)
            .await;
        self.actor_control_self(ActorControlCategory::Unknown {
            category: LOG_MESSAGE,
            param1: LOG_MESSAGE_SEALS,
            param2: company,
            param3: count,
            param4: 0,
            param5: 0,
        })
        .await;
        // (Four FATEs' seals at the cap of 80,000: Bob's Chronofoil captures 3c680060 and ea704111.)
        if !all_received {
            self.actor_control_self(ActorControlCategory::Unknown {
                category: LOG_MESSAGE,
                param1: LOG_MESSAGE_NOT_ALL_SEALS,
                param2: 0,
                param3: 0,
                param4: 0,
                param5: 0,
            })
            .await;
        }
    }

    /// Marks quest `id` completed with no rewards: its FinishQuest, as retail sends one for a quest another replaces
    /// right after that one's (Lurkers in the Grotto's, then 464's; Bob's Chronofoil capture of 2026-10-21.)
    pub async fn mark_quest_completed(&mut self, id: u32) {
        let adjusted_id = adjust_quest_id(id);
        // Already done (`finished_with` finishes some of the same with their quest): one FinishQuest, as retail.
        if self.player_data.quest.completed.contains(adjusted_id) {
            return;
        }
        if let Some(index) = self.quest_slot(adjusted_id) {
            self.clear_quest(index).await;
        }
        self.player_data.quest.completed.set(adjusted_id);
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::FinishQuest {
            quest_id: adjusted_id as u16,
            flag1: 1,
            flag2: 1,
        });
        self.send_ipc_self(ipc).await;
    }

    /// Unlocks what finishing quest `id` (its full row ID) grants (`GameData::get_quest_unlock_links`). `notify`
    /// tells the client straight away; otherwise it's in PlayerSetup, at login.
    pub async fn grant_quest_unlocks(&mut self, id: u32, notify: bool) {
        self.grant_company_saddle(adjust_quest_id(id), notify).await;
        let links = self.game_data.lock().get_quest_unlock_links(id);
        for link in links {
            if self.player_data.unlock.unlocks.contains(link) {
                continue;
            }
            tracing::info!("Quest {id} unlocks unlock link {link}");
            self.player_data.unlock.unlocks.set(link);
            if notify {
                self.actor_control_self(ActorControlCategory::ToggleUnlock {
                    id: link,
                    unlocked: true,
                })
                .await;
            }
        }
    }

    /// My Little Chocobo's saddle (`COMPANY_SADDLES`). As the quest ends (`notify`) it's given and put on in every slot
    /// (ActorControlSelf 254, then 255 for each, before FinishQuest as on retail); at login a character who finished
    /// the quest without it (before 2026-10-29) is given it, and wears it if the chocobo wears nothing.
    async fn grant_company_saddle(&mut self, quest: u32, notify: bool) {
        let Some((_, saddle)) = COMPANY_SADDLES.iter().find(|(id, _)| *id == quest) else {
            return;
        };
        if notify {
            self.give_companion_barding(*saddle).await;
            return;
        }
        if self.player_data.companion.unlocked_equip.contains(*saddle) {
            return;
        }
        tracing::info!(
            "{} finished quest {quest} without its saddle {saddle}: given",
            self.player_data.character.name
        );
        self.player_data.companion.unlocked_equip.set(*saddle);
        let barding = &mut self.player_data.buddy.barding.0;
        barding.resize(3, 0);
        if barding.iter().all(|row| *row == 0) {
            barding.fill(*saddle as u8);
        }
    }

    /// Characters who finished quests before quest unlocks were handled get them at login.
    pub async fn check_quest_unlocks(&mut self) {
        let completed: Vec<u32> = (0..COMPLETED_QUEST_BITMASK_SIZE as u32 * 8)
            .filter(|quest| self.player_data.quest.completed.contains(*quest))
            .collect();
        for quest in completed {
            self.grant_quest_unlocks(quest + QuestSheet::STARTING_ROW, false)
                .await;
        }
        // And the retainers' approval only with the quest that gives it: characters given it otherwise (an unlock-all,
        // an import) before finishing The Scions of the Seventh Dawn lose it until they do (Bob, 2026-10-26.) Their
        // retainers stay; the bell answers that they haven't approval yet.
        if self
            .player_data
            .unlock
            .unlocks
            .contains(RETAINER_UNLOCK_LINK)
            && !self
                .player_data
                .quest
                .completed
                .contains(RETAINER_UNLOCK_QUEST)
        {
            tracing::info!(
                "{} has the retainers' unlock without having finished quest {RETAINER_UNLOCK_QUEST}: taken back",
                self.player_data.character.name
            );
            self.player_data.unlock.unlocks.clear(RETAINER_UNLOCK_LINK);
        }
    }

    /// Whether the character may hire and call retainers (the unlock The Scions of the Seventh Dawn gives.)
    pub fn retainers_unlocked(&self) -> bool {
        self.player_data
            .unlock
            .unlocks
            .contains(RETAINER_UNLOCK_LINK)
    }

    pub async fn finish_all_quests(&mut self) {
        self.player_data.quest.completed.data = vec![0xFF; COMPLETED_QUEST_BITMASK_SIZE];
        self.send_quest_information().await;
    }

    pub async fn send_quest_tracker(&mut self) {
        // Right now we don't support tracking, so just send the first five quests.
        let tracked_quests = tracked_slots(&self.player_data.quest.active.0);

        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::QuestTracker(QuestTracker {
            tracked_quests,
        }));
        self.send_ipc_self(ipc).await;

        // Quests changed, so the main scenario quest to show may have too.
        self.send_scenario_guide().await;
    }

    pub async fn cancel_quest(&mut self, id: u32) {
        let adjusted_id = adjust_quest_id(id);

        // Out of our own data model and the client's journal: the markers with it again, then its slot emptied, as retail
        // (seven given up, none of them the main scenario's: that the guide goes back to what's next then is a guess.)
        if let Some(index) = self.quest_slot(adjusted_id) {
            clear_quest_slot(&mut self.player_data.quest.active.0, index);
            self.send_map_markers(MAP_MARKERS_CHANGED).await;
            self.send_emptied_quest_slot(index).await;
        }

        self.send_quest_tracker().await;
    }

    /// Tells the client a quest's effect on the player begins or is over: QuestEffectStart or QuestEffectEnd with
    /// QuestEffectDefine's effect for the quest (`player:start_quest_effect`.) Retail's, both times (Bob's Chronofoil
    /// captures 0b3334f2 and 1e72789c of 2026-12-29, Sleigh Bells Ring's 334): right after the Mount packet, and between
    /// the last step's notice and the quest's update. The client's script asks `IsQuestEffect` for what its NPCs say.
    pub async fn tell_quest_effect(&mut self, quest: u32, on: bool) {
        let Some(effect) = self.game_data.lock().quest_effect(quest) else {
            tracing::warn!("Quest {quest} has no effect in QuestEffectDefine");
            return;
        };
        let data = if on {
            ServerZoneIpcData::QuestEffectStart { effect, unk: 0 }
        } else {
            ServerZoneIpcData::QuestEffectEnd { effect, unk: 0 }
        };
        self.send_ipc_self(ServerZoneIpcSegment::new(data)).await;
    }

    /// The player got off a quest's ride, left the zone or gave the quest up: its effect is over (whoever gave it gives it
    /// again, by the client's script.) True if there was one. Not seen on retail, where both rode to the end: a guess from
    /// the client's script, whose sleigh keeper has nothing for a player on foot who still has the effect.
    pub async fn quest_ride_over(&mut self, player: &mut LuaPlayer) -> bool {
        let Some(effect) = player.quest_effect.take_if(|effect| effect.mount.is_some()) else {
            return false;
        };
        self.tell_quest_effect(effect.quest, false).await;
        true
    }

    /// The player abandons a quest from the journal (client trigger 800.) Retail's answer was the quest's slot emptied
    /// and the tracker, no more (four abandoned across Bob's and Connor's Chronofoil captures 5b1bb948, d9454551 and
    /// 17338003.) One that isn't in the journal gets no answer. What the quest gave stays in the bags: no item's
    /// slot came with any of the four, though whether those quests had given any isn't known.
    pub async fn abandon_quest(&mut self, quest: u32) {
        if self.quest_slot(adjust_quest_id(quest)).is_none() {
            tracing::warn!("Quest {quest} can't be abandoned: it isn't in the journal");
            return;
        }
        tracing::info!("Quest {quest} abandoned");
        self.cancel_quest(quest).await;
    }

    pub async fn set_quest_sequence(&mut self, id: u32, sequence: u8) {
        let adjusted_id = adjust_quest_id(id);
        let Some(slot) = self.quest_slot(adjusted_id) else {
            tracing::warn!(
                "Tried to set the sequence of quest {adjusted_id}, but it isn't active!"
            );
            return;
        };

        self.player_data.quest.active.0[slot].sequence = sequence;
        self.send_quest_update(slot).await;
        self.send_quest_tracker().await;
    }

    /// Changes an active quest's variables (index 0-5, value) without telling the client: the next journal update
    /// (e.g. `set_quest_sequence`) carries them.
    pub fn preset_quest_variables(&mut self, id: u32, variables: &[(u8, u8)]) {
        let adjusted_id = adjust_quest_id(id);
        let Some(slot) = self.quest_slot(adjusted_id) else {
            return;
        };
        for (index, value) in variables {
            if let Some(variable) = self.player_data.quest.active.0[slot]
                .variables
                .get_mut(*index as usize)
            {
                *variable = *value;
            }
        }
    }

    /// Sets one of an active quest's variables (0 = UI8A through 5 = UI8F.)
    pub async fn set_quest_variable(&mut self, id: u32, index: u8, value: u8) {
        let adjusted_id = adjust_quest_id(id);
        let Some(slot) = self.quest_slot(adjusted_id) else {
            tracing::warn!("Tried to set a variable of quest {adjusted_id}, but it isn't active!");
            return;
        };
        let Some(variable) = self.player_data.quest.active.0[slot]
            .variables
            .get_mut(index as usize)
        else {
            return;
        };

        *variable = value;
        self.send_quest_update(slot).await;
    }

    pub async fn incomplete_quest(&mut self, id: u32) {
        let adjusted_id = adjust_quest_id(id);
        self.player_data.quest.completed.clear(adjusted_id);
        self.send_quest_information().await;
    }

    pub async fn incomplete_all_quests(&mut self) {
        self.player_data.quest.completed.data = vec![0x0; COMPLETED_QUEST_BITMASK_SIZE];
        self.send_quest_information().await;
    }

    /// Every active quest's `onBNpcKill` for a battle NPC's fall.
    fn tell_quests_of_kill(
        &mut self,
        lua_player: &mut LuaPlayer,
        base_id: u32,
        name_id: u32,
        layout_id: u32,
    ) {
        let quest_ids: Vec<u16> = self
            .player_data
            .quest
            .active
            .0
            .iter()
            .map(|quest| quest.id)
            .filter(|id| *id != 0)
            .collect();

        // Scripts should see the latest quest state.
        self.sync_lua_player(lua_player);

        // It's out no more; what its fall brings out (a second wave) is its range's as it was.
        let range = lua_player
            .quest_bnpcs_out
            .iter()
            .position(|(layout, _)| *layout == layout_id && layout_id != 0)
            .map(|at| lua_player.quest_bnpcs_out.remove(at).1);
        let queued_before = lua_player.queued_tasks.len();

        for quest_id in quest_ids {
            // Another kind with the same BNpcBase isn't the one the Quest sheet names.
            if !self.game_data.lock().quest_counts_kill_of(
                quest_id as u32 + QuestSheet::STARTING_ROW,
                base_id,
                name_id,
            ) {
                continue;
            }
            let handler_id = HandlerId::new(HandlerType::Quest, quest_id);
            let Some(path) = quest_script_path(&self.game_data, handler_id) else {
                continue;
            };
            let Some(handler) = LuaEventHandler::new(
                handler_id,
                None,
                &path,
                self.game_data.clone(),
                None,
                self.database.clone(),
            ) else {
                continue;
            };

            handler.on_battle_npc_killed(lua_player, base_id, layout_id);
        }

        if let Some(range) = range {
            let brought_out: Vec<u32> = lua_player.queued_tasks[queued_before..]
                .iter()
                .filter_map(|task| match task {
                    LuaTask::SpawnQuestBattleNpc { layout_id } => Some(*layout_id),
                    _ => None,
                })
                .collect();
            for layout in brought_out {
                if !lua_player
                    .quest_bnpcs_out
                    .iter()
                    .any(|(out, _)| *out == layout)
                {
                    lua_player.quest_bnpcs_out.push((layout, range));
                }
            }
        }
    }

    /// A battle NPC we fought was defeated: gives its EXP, rolls its drops (`battle/Drops.lua`), and lets every
    /// active quest know, so it can count it towards its objectives.
    pub async fn on_battle_npc_killed(
        &mut self,
        lua_player: &mut LuaPlayer,
        events: &mut Vec<(Box<dyn EventHandler>, Event)>,
        actor_id: ObjectId,
        base_id: u32,
        name_id: u32,
        layout_id: u32,
        level: u8,
    ) {
        // Their own quest escort fell (the server tells its owner, `credit_battle_npc_kill`): no kill of theirs, so
        // no EXP, log entry or drops; their quests hear of it (`onBNpcKill`) and it's out no more.
        let own_escort = lua_player
            .quest_escort
            .as_ref()
            .is_some_and(|(layout, _)| *layout == layout_id && layout_id != 0);
        if own_escort {
            lua_player.quest_escort = None;
            self.tell_quests_of_kill(lua_player, base_id, name_id, layout_id);
            self.process_lua_player(lua_player, events).await;
            return;
        }
        let (exp, player_level) = {
            let mut game_data = self.game_data.lock();
            let exp = game_data.get_bnpc_exp(level);
            let level = self
                .synced_level
                .map(|level| level as u16)
                .unwrap_or_else(|| self.current_level(&game_data));
            (exp, level)
        };
        // The Hunting Log first: retail counted the kill (and gave a finished entry's EXP) before the kill's own EXP.
        self.record_hunting_log_kill(name_id).await;
        // Enemies well below you give less (retail: full down to 2 levels below, then 10 % less a level.)
        let mut exp = exp * kill_exp_percent(level as i32 - player_level as i32) / 100;
        // In a duty, retail gave players synced down no kill EXP at all, and nobody a kill chain (Bob's captures.)
        let in_duty = self.content_finder_condition_id != 0;
        let synced_down = self
            .synced_level
            .is_some_and(|synced| (synced as u16) < self.current_level(&self.game_data.lock()));
        if in_duty && synced_down {
            exp = 0;
        }
        // Nor in an unrestricted party without Level Sync (`server/duty_finder.rs`).
        if self.unsynced_unrestricted() {
            exp = 0;
        }
        // At the owner's rate (`server/drop_rates.rs`.)
        exp = drop_rates::exp_signed(exp, "kills");
        // Only enemies at or above your level count towards a chain.
        let chain = self.exp_chain_bonus(!in_duty && level as u16 >= player_level);
        if let Some((index, window, _)) = chain {
            self.actor_control_self(ActorControlCategory::ExpChain {
                index,
                window: window * 100,
            })
            .await;
        }
        if exp > 0 {
            self.add_kill_exp(exp, chain.map(|(_, _, bonus)| bonus).unwrap_or(0), actor_id)
                .await;
        }
        // Their chocobo companion, if it's out, gets as much (a stand-in; `server/companion.rs`.)
        self.handle
            .send(ToServer::CompanionKill(
                self.player_data.character.actor_id,
                exp.max(0) as u32,
            ))
            .await;

        self.tell_quests_of_kill(lua_player, base_id, name_id, layout_id);

        // No drops from enemies for an unrestricted party without Level Sync (coffers still give theirs.)
        if !self.unsynced_unrestricted() {
            let before = lua_player.queued_tasks.len();
            roll_drops(lua_player, name_id, level);
            // Each drop at the owner's rate for its kind of item here (`server/drop_rates.rs`.)
            let place = {
                let mut game_data = self.game_data.lock();
                game_data.drop_place(
                    self.player_data.volatile.zone_id as u16,
                    self.content_finder_condition_id,
                )
            };
            let game_data = self.game_data.clone();
            scale_drops(
                &mut lua_player.queued_tasks,
                before,
                |item| drop_rates::item_percent(&place, &game_data.lock().item_class(item)),
                fastrand::f32,
            );
        }

        self.process_lua_player(lua_player, events).await;

        // "To Crush Your Enemies" counts it.
        self.add_to_achievement_counter(super::achievement::COUNTER_ENEMIES_DEFEATED, 1)
            .await;
        self.sync_lua_player(lua_player);
    }

    /// A FATE was completed with the player among those who fought in it: every active quest hears of it
    /// (`onFateCompleted`). Retail moved The Rise and Fall of Gentlemen (1204) on as FATE 555 was completed, its
    /// notice and UpdateQuest in the same instant as the FATE's state 7 and ahead of the FATE's EXP, gil and seals
    /// (Bob's Chronofoil capture 76e7c0c8, 2026-12-19.)
    pub async fn on_fate_completed(
        &mut self,
        lua_player: &mut LuaPlayer,
        events: &mut Vec<(Box<dyn EventHandler>, Event)>,
        fate_id: u32,
    ) {
        let quest_ids: Vec<u16> = self
            .player_data
            .quest
            .active
            .0
            .iter()
            .map(|quest| quest.id)
            .filter(|id| *id != 0)
            .collect();
        self.sync_lua_player(lua_player);

        for quest_id in quest_ids {
            let handler_id = HandlerId::new(HandlerType::Quest, quest_id);
            let Some(path) = quest_script_path(&self.game_data, handler_id) else {
                continue;
            };
            let Some(handler) = LuaEventHandler::new(
                handler_id,
                None,
                &path,
                self.game_data.clone(),
                None,
                self.database.clone(),
            ) else {
                continue;
            };
            handler.on_fate_completed(lua_player, fate_id);
        }

        self.process_lua_player(lua_player, events).await;
        self.sync_lua_player(lua_player);
    }

    /// The player is leaving a duty they cleared: every active quest hears of it (`onDutyCleared`), as retail moved
    /// It's Probably Pirates (245) along as Bob left Sastasha (Chronofoil capture of 2026-10-23).
    pub async fn on_duty_cleared(
        &mut self,
        lua_player: &mut LuaPlayer,
        events: &mut Vec<(Box<dyn EventHandler>, Event)>,
        content_id: u16,
    ) {
        let quest_ids: Vec<u16> = self
            .player_data
            .quest
            .active
            .0
            .iter()
            .map(|quest| quest.id)
            .filter(|id| *id != 0)
            .collect();
        self.sync_lua_player(lua_player);

        for quest_id in quest_ids {
            let handler_id = HandlerId::new(HandlerType::Quest, quest_id);
            let Some(path) = quest_script_path(&self.game_data, handler_id) else {
                continue;
            };
            let Some(handler) = LuaEventHandler::new(
                handler_id,
                None,
                &path,
                self.game_data.clone(),
                None,
                self.database.clone(),
            ) else {
                continue;
            };
            handler.on_duty_cleared(lua_player, content_id);
        }

        self.process_lua_player(lua_player, events).await;
        self.sync_lua_player(lua_player);
    }

    /// Moves the EXP chain along for a kill that counts and returns its place in the chain (from 0), the window the
    /// next kill has (in seconds) and its bonus in percent; None for a kill that doesn't count.
    ///
    /// From Bob's Chronofoil captures (141 kills): the bonus is 0, 20, 25, 30, 40, then 50 from the sixth kill on, and
    /// the next kill has 100, 80, 60, 40, 20, then 10 s after the last one to keep it going (it broke after 62 s at the
    /// third, held after 44.5.) Only enemies at or above your level count.
    pub fn exp_chain_bonus(&mut self, counts: bool) -> Option<(u32, u32, u32)> {
        if !counts {
            return None;
        }
        let now = std::time::Instant::now();
        let (count, last) = self.exp_chain;
        let index = match last {
            Some(last)
                if count > 0
                    && now.duration_since(last).as_secs_f32()
                        <= exp_chain_window(count - 1) as f32 =>
            {
                count
            }
            _ => 0,
        };
        self.exp_chain = (index + 1, Some(now));
        Some((
            index,
            exp_chain_window(index),
            exp_chain_bonus_percent(index),
        ))
    }

    /// A duty's EXP for its `boss`th boss, or its last (None, with the clear, before its tomestones): the row's, with
    /// the rested part on top (`rested_exp_part`), for players synced down too, who get no kill EXP in a duty. Exact in
    /// Bob's Chronofoil captures: Snowcloak's 24,464, 42,809 and 55,034 of 16,310, 28,540 and 36,690 (three players
    /// each) and The Akh Afah Amphitheatre (Hard)'s 1,754 of 1,170 (three of three.) An unrestricted party's got none
    /// (24 clears at 87.)
    pub async fn duty_boss_exp(&mut self, content_id: u16, boss: Option<u8>) {
        if self.unsynced_unrestricted() {
            return;
        }
        let exp = self.game_data.lock().get_duty_boss_exp(content_id, boss);
        let exp = drop_rates::exp(exp, "duties");
        if exp > 0 {
            tracing::info!("Duty {content_id}'s boss {boss:?} (none: its last): {exp} EXP");
            self.add_duty_exp(exp as i32).await;
        }
    }

    /// The duty the player is in was cleared (`newcomer_here`: someone there hadn't cleared it before.) As retail (Bob's
    /// Chronofoil captures c99fe374, cc62ad94, 700cc294, 3ec702a8 and f5e78b52: 14 clears), from the duty's director:
    /// on the player's own first clear the duty's clear EXP, then EventLogMessage 9393 with it; on the first clear or
    /// with a newcomer there the first-timer bonus's EXP, then EventLogMessage 2163 with the EXP and gil, then the gil.
    /// A repeat clear with nobody new gave neither (ba1b86c5's two Copperbell Mines, cc26e0ea's two Tam-Taras); the
    /// arcanist's second Copperbell, a Duty Finder party, had the bonus without the clear EXP. The duty is remembered as
    /// cleared (`set_content_cleared`.)
    ///
    /// A duty whose rewards are tomestones (the level 50 ones: no EXP or gil in its row) gives the final boss's Allagan
    /// Tomestones of Poetics at every clear and the first-timer bonus's on top with EventLogMessage 4226 and nothing
    /// else: Thornmarch (Hard), 12 then 60 with 4226 in both Bob's Chronofoil capture a6893e03 and Connor's af05916c,
    /// whose other four clears had their rows' too (Castrum Meridianum 100 and 100, the Porta Decumana 100 and 100, the
    /// Praetorium 150 and 100, the Whorleater (Hard) 15 and 75). Across the captures 4226 came at 34 clears and 2163 at
    /// 29, never both. Until 2026-12-04 these duties gave nothing.
    pub async fn duty_clear_rewards(&mut self, content_id: u16, newcomer_here: bool) {
        let first_clear = !self.has_cleared_content(content_id);
        self.set_content_cleared(content_id);
        if first_clear {
            // The client marks it cleared (retail's ActorControlSelf 130 `[the InstanceContent, 1]` at a first clear and
            // no other: 28 of 44 clears.)
            self.actor_control_self(ActorControlCategory::Unknown {
                category: CONTENT_CLEARED,
                param1: content_id as u32,
                param2: 1,
                param3: 0,
                param4: 0,
                param5: 0,
            })
            .await;
        }
        self.duty_boss_exp(content_id, None).await;
        self.duty_clear_tomestones(content_id, first_clear || newcomer_here)
            .await;
        let Some((clear_exp, bonus_exp, bonus_gil)) =
            self.game_data.lock().get_duty_clear_rewards(content_id)
        else {
            return;
        };
        // At the owner's rates (`server/drop_rates.rs`.)
        let (clear_exp, bonus_exp, bonus_gil) = (
            drop_rates::exp(clear_exp, "duties"),
            drop_rates::exp(bonus_exp, "duties"),
            drop_rates::gil(bonus_gil, "duties"),
        );
        let handler_id = HandlerId::new(HandlerType::InstanceContent, content_id);
        tracing::info!(
            "Duty {content_id} cleared (first clear {first_clear}, a newcomer there {newcomer_here}): {clear_exp} EXP, bonus {bonus_exp} EXP and {bonus_gil} gil"
        );
        if first_clear && clear_exp > 0 {
            self.add_exp(clear_exp as i32).await;
            self.send_director_log(handler_id, DUTY_CLEAR_EXP_LOG, vec![clear_exp])
                .await;
        }
        if (first_clear || newcomer_here) && (bonus_exp > 0 || bonus_gil > 0) {
            if bonus_exp > 0 {
                self.add_exp(bonus_exp as i32).await;
            }
            self.send_director_log(
                handler_id,
                DUTY_FIRST_TIMER_BONUS_LOG,
                vec![bonus_exp, bonus_gil],
            )
            .await;
            if bonus_gil > 0 {
                crate::zone_connection::item::add_gil(self, bonus_gil);
                self.send_inventory_slot(ContainerType::Currency, 0).await;
            }
        }
    }

    /// A cleared duty's tomestones (`duty_clear_rewards`): the boss's, then the first-timer bonus's with its line, each
    /// with the currency slot as retail sent it (UpdateInventorySlot: container 2000, slot 6, item 28). Only at level
    /// 50 and above, where Poetics can be had (both retail players were 50; under it isn't recorded.)
    async fn duty_clear_tomestones(&mut self, content_id: u16, first_timer_bonus: bool) {
        let (boss, bonus, level) = {
            let mut game_data = self.game_data.lock();
            let (boss, bonus) = game_data.get_duty_clear_tomestones(content_id);
            (boss, bonus, self.current_level(&game_data))
        };
        let Some(amounts) = duty_tomestones(boss, bonus, first_timer_bonus, level) else {
            return;
        };
        tracing::info!(
            "Duty {content_id} cleared: {amounts:?} Allagan Tomestones of Poetics (the boss's, the first-timer bonus's)"
        );
        for (amount, is_bonus) in [(amounts.0, false), (amounts.1, true)] {
            if amount == 0 {
                continue;
            }
            if is_bonus {
                let handler_id = HandlerId::new(HandlerType::InstanceContent, content_id);
                self.send_director_log(handler_id, DUTY_FIRST_TIMER_TOMESTONES_LOG, Vec::new())
                    .await;
            }
            let slot = self
                .player_data
                .inventory
                .currency
                .get_slot_mut(POETICS_SLOT);
            // The line with each (retail's 2164 with the amount, or 2173 alone from a player who had all they can.)
            let line = if slot.quantity >= POETICS_MOST {
                (TOMESTONES_FULL_LOG, POETICS, 0)
            } else {
                (TOMESTONES_LOG, amount, POETICS)
            };
            slot.quantity = slot
                .quantity
                .saturating_add_unsigned(amount)
                .min(POETICS_MOST);
            self.send_inventory_slot(ContainerType::Currency, POETICS_SLOT)
                .await;
            self.actor_control_self(ActorControlCategory::LogMessageValues {
                log_message: line.0,
                value1: line.1,
                value2: line.2,
            })
            .await;
        }
    }

    /// A duty's log line (EventLogMessage from its director.)
    async fn send_director_log(
        &mut self,
        handler_id: HandlerId,
        message_type: u32,
        params: Vec<u32>,
    ) {
        let message = EventLogMessage {
            handler_id,
            message_type,
            params,
        };
        if let Some(ipc) = message.package() {
            self.send_ipc_self(ipc).await;
        }
    }

    /// The duty a roulette rolled was cleared: its first clear since the day's reset (15:00 UTC, `server/daily.rs`,
    /// kept across restarts) gives the roulette's bonus, gil and for Leveling EXP (`duty_finder::roulette_bonus`.)
    /// Retail's packets for it aren't recorded; the gil comes with the quest reward's log line (1605), the EXP with
    /// the usual EXP message.
    pub async fn roulette_cleared(&mut self, roulette: u8) {
        let key = format!("roulette-{roulette}");
        let content_id = self.player_data.character.content_id as u64;
        if !crate::server::daily::claim(content_id, &key) {
            tracing::info!("Roulette {roulette} cleared again today: no bonus");
            return;
        }
        let (exp, gil) = {
            let mut game_data = self.game_data.lock();
            let level = self.current_level(&game_data) as u32;
            let at = |game_data: &mut crate::GameData, level: u32| {
                game_data
                    .get_param_grow(level)
                    .map(|row| (row.ScaledQuestXP as u32, row.QuestExpModifier as u32))
                    .unwrap_or_default()
            };
            let (scaled, modifier) = at(&mut game_data, level);
            let (_, modifier_90) = at(&mut game_data, 90);
            crate::server::duty_finder::roulette_bonus(roulette, scaled, modifier, modifier_90)
        };
        let (exp, gil) = (
            drop_rates::exp(exp, "duties"),
            drop_rates::gil(gil, "duties"),
        );
        tracing::info!("Roulette {roulette}'s first clear today: {exp} EXP, {gil} gil");
        if gil > 0 {
            self.send_reward_log(QUEST_REWARD_GIL_LOG, vec![gil]).await;
            self.player_data.inventory.currency.get_slot_mut(0).quantity = self
                .player_data
                .inventory
                .currency
                .get_slot_mut(0)
                .quantity
                .saturating_add_unsigned(gil);
            self.send_inventory().await;
        }
        if exp > 0 {
            self.add_exp(exp as i32).await;
        }
    }

    /// A FATE this player helped with was completed: its EXP and gil and Grand Company seals
    /// (gold rank; retail sometimes gave items too, not done.)
    pub async fn give_fate_rewards(&mut self, fate_id: u32) {
        let Some((exp, gil, seals)) = self.game_data.lock().get_fate_rewards(fate_id) else {
            return;
        };
        let (exp, gil) = (drop_rates::exp(exp, "fates"), drop_rates::gil(gil, "fates"));
        self.player_data.inventory.currency.get_slot_mut(0).quantity = self
            .player_data
            .inventory
            .currency
            .get_slot_mut(0)
            .quantity
            .saturating_add_unsigned(gil);
        self.send_inventory().await;
        if exp > 0 {
            self.add_fate_exp(exp as i32).await;
        }
        // Seals for the company they're in, after the EXP as retail.
        let company = self.player_data.grand_company.active_company as u32;
        if company != 0 && seals > 0 {
            self.give_company_seals(company, seals).await;
        }
    }

    /// The pop-up for each piece of gear a quest gave, after the items' slots and before the EXP: LogMessage 789
    /// (ActorControlSelf 517) with the item. Retail sent it for every piece that went in the bags (151 of 151 across
    /// Bob's Chronofoil captures, whatever the class or level) and for none that went in the Armoury Chest (0 of 41,
    /// the client's setting to store gear there); for no material, crystal, minion or tackle. This server puts them in
    /// the bags.
    async fn show_obtained_gear(&mut self, items: Vec<u32>) {
        for item_id in items {
            self.actor_control_self(ActorControlCategory::LogMessagePlayer {
                log_message: OBTAINED_POP_UP,
                param1: item_id,
                param2: 0,
                param3: 0,
                param4: 0,
                param5: 0,
            })
            .await;
        }
    }

    /// An item reward's log line: 1606 for one, 1607 with a count.
    async fn send_item_reward_log(&mut self, item_id: u32, count: u32) {
        if count > 1 {
            self.send_reward_log(QUEST_REWARD_ITEMS_LOG, vec![0, item_id, count])
                .await;
        } else {
            self.send_reward_log(QUEST_REWARD_ITEM_LOG, vec![0, item_id])
                .await;
        }
    }

    /// What finishing a quest opens for travel, as retail did with The Ultimate Weapon (Bob's Chronofoil capture
    /// 9ba7d981 of 2026-11-17, 9643.3 s):
    /// * flying: the AetherCurrentCompFlgSet it completes (`QUEST_FLYING_SETS`), told with ActorControlSelf 164
    ///   `[2818308, 1, 0x13000000, 0, 1]`: an ID past the aether currents' (0x2B0104, sent as recorded), the set
    ///   complete, no screen image, set 19, and the flying mounts' help;
    /// * riding speed: LogMessage 1306 `[place, 0]` for each place whose MountSpeed row names the quest
    ///   (`GameData::mount_speed_places_for_quest`: 46, 425, 426 and 427.) The client works the speed out itself from
    ///   the quest's completion.
    async fn grant_quest_travel(&mut self, quest: u32) {
        if let Some((_, set)) = QUEST_FLYING_SETS.iter().find(|(id, _)| *id == quest)
            && !self
                .player_data
                .aether_current
                .comp_flg_set
                .contains(*set - 1)
        {
            tracing::info!("Quest {quest} completes aether current set {set} (flying)");
            self.player_data.aether_current.comp_flg_set.set(*set - 1);
            self.actor_control_self(ActorControlCategory::ToggleAetherCurrentUnlock {
                id: FLYING_SET_CURRENT_ID,
                attunement_complete: true,
                padding: 0,
                screen_image_id: 0,
                zone_id: *set as u8,
                unk1: false,
                show_flying_mounts_help: true,
                remove_aether_current: false,
            })
            .await;
        }
        let places = self.game_data.lock().mount_speed_places_for_quest(quest);
        for place in places {
            self.send_reward_log(MOUNT_SPEED_LOG_MESSAGE, vec![place, 0])
                .await;
        }
    }

    /// A reward's log line (EventLogMessage from no event.)
    async fn send_reward_log(&mut self, message_type: u32, params: Vec<u32>) {
        let message = EventLogMessage {
            handler_id: HandlerId(0),
            message_type,
            params,
        };
        if let Some(ipc) = message.package() {
            self.send_ipc_self(ipc).await;
        }
    }

    pub fn record_fate_completion(&mut self) {
        let mut game_data = self.game_data.lock();
        if let Some(row) = game_data.get_fate_progress_ui_row(self.player_data.volatile.zone_id) {
            self.player_data.quest.shared_fates.0[row as usize] += 1;
        }
    }
}

/// LogMessage rows for a cleared duty's first-clear EXP, and for its first-timer bonus (EXP, gil.)
const DUTY_CLEAR_EXP_LOG: u32 = 9393;
const DUTY_FIRST_TIMER_BONUS_LOG: u32 = 2163;
/// The first-timer bonus's line where it's tomestones, with no parameters.
const DUTY_FIRST_TIMER_TOMESTONES_LOG: u32 = 4226;
/// Allagan Tomestones of Poetics: their slot in the currency container, and the most one can hold.
const POETICS_SLOT: u16 = 6;
const POETICS_MOST: i32 = 2000;
/// Allagan Tomestone of Poetics' item.
const POETICS: u32 = 28;
/// LogMessage: so many tomestones obtained `[amount, item]`; and none, having all one can `[item]`.
const TOMESTONES_LOG: u32 = 2164;
const TOMESTONES_FULL_LOG: u32 = 2173;
/// ActorControlSelf `[InstanceContent, 1]`: cleared for the first time.
const CONTENT_CLEARED: u32 = 130;
const POETICS_FROM_LEVEL: u16 = 50;

/// What a cleared duty gives in Poetics: (the final boss's, the first-timer bonus's), or nothing under level 50 or for
/// a duty without any.
fn duty_tomestones(
    boss: u32,
    bonus: u32,
    first_timer_bonus: bool,
    level: u16,
) -> Option<(u32, u32)> {
    let bonus = if first_timer_bonus { bonus } else { 0 };
    (level >= POETICS_FROM_LEVEL && (boss > 0 || bonus > 0)).then_some((boss, bonus))
}

#[cfg(test)]
mod duty_tomestone_tests {
    /// Thornmarch (Hard) gone over (2026-12-04): retail's clear gave 12 Poetics, then 60 more with EventLogMessage
    /// 4226 for a first-timer there (both runs); Kawari gave a level 50 duty nothing.
    #[test]
    fn a_level_50_duty_s_clear_gives_its_tomestones() {
        use super::duty_tomestones;
        assert_eq!(duty_tomestones(12, 60, true, 50), Some((12, 60)));
        assert_eq!(duty_tomestones(12, 60, false, 50), Some((12, 0)));
        assert_eq!(duty_tomestones(12, 60, true, 49), None);
        // A levelling dungeon's row has none.
        assert_eq!(duty_tomestones(0, 0, true, 50), None);
    }
}

/// LogMessage rows for a quest's rewards: the gil, an item, items with a count.
const QUEST_REWARD_GIL_LOG: u32 = 1605;
const QUEST_REWARD_ITEM_LOG: u32 = 1606;
const QUEST_REWARD_ITEMS_LOG: u32 = 1607;
/// LogMessage row of the pop-up for an item obtained.
const OBTAINED_POP_UP: u32 = 789;

/// The rewards retail gave in high quality (their log line, slot and pop-up): The Way of the Samurai's (2559) and Taking the
/// Red's (2576), to both characters (Bob's Chronofoil captures 5f05f877 and df31880a.) The Quest sheet marks only the
/// rewards to pick from, and no other of the captures' rewards came so; what says it isn't known.
const RECORDED_HQ_REWARDS: [u32; 2] = [20388, 20389];

/// An item as messages name it: 1,000,000 more in high quality.
fn shown_item_id(item: &Item) -> u32 {
    if item.item_flags & ITEM_FLAG_HQ != 0 {
        item.item_id + 1_000_000
    } else {
        item.item_id
    }
}

/// Whether an item is something to wear (an EquipSlotCategory of its own.)
fn is_gear(item: &ItemRow) -> bool {
    item.equip_category != Default::default()
}

/// An EXP chain's bonus at this place in it (from 0), in percent.
fn exp_chain_bonus_percent(index: u32) -> u32 {
    match index {
        0 => 0,
        1 => 20,
        2 => 25,
        3 => 30,
        4 => 40,
        _ => 50,
    }
}

/// How long the next kill has to keep a chain going after the one at this place, in seconds.
fn exp_chain_window(index: u32) -> u32 {
    match index {
        0 => 100,
        1 => 80,
        2 => 60,
        3 => 40,
        4 => 20,
        _ => 10,
    }
}

/// How much of an enemy's EXP you get for one `difference` levels from you (the enemy's minus yours), in percent:
/// all of it down to 2 below, then 10 % less a level (Bob's captures: 70 % at 4 below, 60 % at 5, about 40 % at 7.)
fn kill_exp_percent(difference: i32) -> i32 {
    if difference >= -2 {
        100
    } else {
        (110 + 10 * difference).max(0)
    }
}

/// What an enemy dropped (the items a script queued from `from` on) at the owner's rates: each item's count at the
/// rate for its kind (`drop_rates::scale_count`: below 100 % it comes less often, above it more of it comes), and
/// one that comes to nothing isn't given.
fn scale_drops(
    tasks: &mut Vec<LuaTask>,
    from: usize,
    mut percent: impl FnMut(u32) -> u32,
    mut roll: impl FnMut() -> f32,
) {
    let mut index = 0;
    tasks.retain_mut(|task| {
        index += 1;
        if index <= from {
            return true;
        }
        let LuaTask::AddItem { id, quantity, .. } = task else {
            return true;
        };
        let count = drop_rates::scale_count((*quantity).max(0) as u32, percent(*id), roll());
        *quantity = count.min(i32::MAX as u32) as i32;
        count > 0
    });
}

/// Runs `battle/Drops.lua`'s `onBNpcKill`, which gives the player whatever the defeated battle NPC dropped.
fn roll_drops(lua_player: &mut LuaPlayer, name_id: u32, level: u8) {
    let file_name = get_config()
        .filesystem
        .locate_script_file("battle/Drops.lua");
    let Ok(file) = std::fs::read(&file_name) else {
        tracing::warn!("Failed to load {file_name}, enemies won't drop anything!");
        return;
    };

    let lua = KawariLua::new();
    let result = lua.0.scope(|scope| {
        lua.0
            .load(file)
            .set_name("@".to_string() + &file_name)
            .exec()?;
        let player = scope.create_userdata_ref_mut(lua_player)?;
        let func: Function = lua.0.globals().get("onBNpcKill")?;
        func.call::<()>((name_id, level, player))
    });
    if let Err(err) = result {
        tracing::warn!("Error while calling onBNpcKill in {file_name}: {err:?}");
    }
}

#[cfg(test)]
mod exp_tests {
    use super::*;

    #[test]
    fn chain_and_level_penalty() {
        assert_eq!(
            (0..7).map(exp_chain_bonus_percent).collect::<Vec<_>>(),
            vec![0, 20, 25, 30, 40, 50, 50]
        );
        assert_eq!(exp_chain_window(2), 60);
        assert_eq!(exp_chain_window(9), 10);
        assert_eq!(kill_exp_percent(3), 100);
        assert_eq!(kill_exp_percent(-2), 100);
        assert_eq!(kill_exp_percent(-4), 70);
        assert_eq!(kill_exp_percent(-5), 60);
        assert_eq!(kill_exp_percent(-7), 40);
        assert_eq!(kill_exp_percent(-20), 0);
    }

    /// An enemy's drops at the owner's rates: half as often at 50 %, twice as much at 200 %, never at 0, and what
    /// was queued before the drops (a quest's own) is left alone.
    #[test]
    fn drops_at_the_owner_s_rates() {
        let item = |id, quantity| LuaTask::AddItem {
            id,
            quantity,
            send_client_update: true,
        };
        let counts = |tasks: &[LuaTask]| -> Vec<(u32, i32)> {
            tasks
                .iter()
                .filter_map(|task| match task {
                    LuaTask::AddItem { id, quantity, .. } => Some((*id, *quantity)),
                    _ => None,
                })
                .collect()
        };
        let rates = |id| match id {
            5291 => 200,
            4758 => 50,
            5492 => 0,
            _ => 100,
        };
        let mut tasks = vec![
            item(7, 1),
            item(5291, 2),
            item(4758, 1),
            item(5492, 3),
            item(12, 1),
        ];
        scale_drops(&mut tasks, 1, rates, || 0.4);
        assert_eq!(counts(&tasks), [(7, 1), (5291, 4), (4758, 1), (12, 1)]);
        let mut tasks = vec![item(4758, 1)];
        scale_drops(&mut tasks, 0, rates, || 0.6);
        assert!(tasks.is_empty());
        // Retail: a level 6 conjurer got 38 of 55 for a level 2 enemy.
        assert_eq!(55 * kill_exp_percent(2 - 6) / 100, 38);
    }
}

/// The quests retail finishes together with `quest` (`resources/data/quests_finished_with.json`: Dressed for Conquest,
/// 3871, finishes the old 1003 of the same name; Trial by Turtle, 3865, finishes 815, 816, 819 and 820), which the
/// player never plays. Read from Bob's Chronofoil captures; until 2026-11-12 Kawari left them unfinished, so the quest
/// journal and anything waiting for them saw them as never done.
pub fn finished_with(quest: u16) -> Vec<u16> {
    #[derive(serde::Deserialize)]
    struct Table {
        quests: std::collections::HashMap<String, Vec<u16>>,
    }
    static TABLE: std::sync::OnceLock<std::collections::HashMap<u16, Vec<u16>>> =
        std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let table: Table = serde_json::from_str(include_str!(
            "../../../../resources/data/quests_finished_with.json"
        ))
        .expect("resources/data/quests_finished_with.json doesn't read");
        table
            .quests
            .into_iter()
            .filter_map(|(key, mut quests)| {
                quests.sort_unstable();
                key.parse().ok().map(|key| (key, quests))
            })
            .collect()
    });
    table.get(&quest).cloned().unwrap_or_default()
}

/// Every quest with others retail finishes with it, in ascending order.
fn quests_finishing_others() -> Vec<u16> {
    // The table is small: asking each quest in the bitmask's range would be 5,000 lookups for the same answer.
    static KEYS: std::sync::OnceLock<Vec<u16>> = std::sync::OnceLock::new();
    KEYS.get_or_init(|| {
        let mut keys: Vec<u16> = (0..=u16::MAX)
            .filter(|quest| !finished_with(*quest).is_empty())
            .collect();
        keys.sort_unstable();
        keys
    })
    .clone()
}

/// Marks done the quests retail finishes with one this character has done (`finished_with`) where they aren't: a
/// character that finished the quest before its pair was known here never got them. Bob's mark of 2026-12-02 in the
/// Waking Sands ("on the wrong layer phase"): his character had finished The Ultimate Weapon (4522) before
/// 2026-11-29, when its script began finishing 524 with it, so the layer filter stayed at 92223 (92224 waits for 524)
/// and the client, which draws the place's people from the quests it knows are done, stayed a step behind too. Called
/// before the completed quests are sent at login. Returns what it marked.
pub fn catch_up_finished_with(
    completed: &mut crate::bitmask::QuestBitmask<COMPLETED_QUEST_BITMASK_SIZE>,
) -> Vec<u16> {
    let mut marked = Vec::new();
    for quest in quests_finishing_others() {
        if !completed.contains(quest as u32) {
            continue;
        }
        for other in finished_with(quest) {
            if !completed.contains(other as u32) {
                completed.set(other as u32);
                marked.push(other);
            }
        }
    }
    if !marked.is_empty() {
        tracing::info!(
            "Marked {marked:?} done: retail finishes them with quests this character has finished"
        );
    }
    marked
}

#[cfg(test)]
mod finished_with_tests {
    use super::finished_with;

    /// Retail's FinishQuests in Bob's captures: 3871 then 1003 (da424662), 3865 then 815, 816, 819, 820 (44df02fc).
    #[test]
    fn quests_retail_finishes_together() {
        assert_eq!(finished_with(3871), vec![1003]);
        assert_eq!(finished_with(3865), vec![815, 816, 819, 820]);
        assert!(finished_with(1004).is_empty());
        // 1553 then 1016, the quest its accept check names (651981e7.)
        assert_eq!(finished_with(1553), vec![1016]);
        // 1709 then 1199 (9e8505e7, 2026-12-08.)
        assert_eq!(finished_with(1709), vec![1199]);
        // 303 then 305 and 324, 307 then 327 (ec09c9e2, 2026-12-09.)
        assert_eq!(finished_with(303), vec![305, 324]);
        assert_eq!(finished_with(307), vec![327]);
        // Gridania's side quests (18cc0a29, 2026-12-09; 175's in c0a12d38 too.)
        assert_eq!(finished_with(175), vec![198]);
        assert_eq!(finished_with(176), vec![374]);
        assert_eq!(finished_with(380), vec![156]);
        assert_eq!(finished_with(381), vec![382]);
        assert_eq!(finished_with(384), vec![159]);
        // 4521 (Operation Archon) then the old 1036 (667a68c5.)
        assert_eq!(finished_with(4521), vec![1036]);
        // 4522 (The Ultimate Weapon) then 524 (9ba7d981, 50e72631, 6320ae56.)
        assert_eq!(finished_with(4522), vec![524]);
        // Moving On to It's Possibly a Primal, in the order of retail's FinishQuests (1277d60a, 2026-12-02.)
        assert_eq!(finished_with(3874), vec![1176, 1177]);
        assert_eq!(finished_with(3875), vec![1178]);
        assert_eq!(
            finished_with(3876),
            vec![
                1179, 1180, 1181, 1182, 1183, 1184, 1185, 1186, 1187, 1561, 1562
            ]
        );
        assert_eq!(finished_with(3877), vec![1188]);
    }
}

/// `send_map_markers`' flags as a zone is entered, as a quest is completed, and otherwise (retail's.)
pub const MAP_MARKERS_ZONE_IN: u32 = 63;
pub const MAP_MARKERS_QUEST_COMPLETED: u32 = 27;
pub const MAP_MARKERS_CHANGED: u32 = 1;

/// The quests each quest script marks done with it (`player:mark_quest_completed`, their QUEST_ALSO_COMPLETED: the
/// ones a streamlined quest replaced, or that retail finishes with it), by quest number. Until 2026-11-12 each of
/// those calls marked quest 0 instead (`adjust_quest_id`), so `repair_quests_marked_as_zero` puts them right.
const SCRIPTS_ALSO_COMPLETED: &[(u32, &[u32])] = &[
    (245, &[675]),
    (397, &[398]),
    (402, &[404]),
    (517, &[871]),
    (543, &[464]),
    (748, &[752]),
    (846, &[847]),
    (850, &[854]),
    (876, &[877]),
    (890, &[896]),
    (924, &[925, 926]),
    (953, &[954]),
    (3856, &[708]),
    (3857, &[717]),
    (3858, &[718]),
    (3859, &[726]),
    (3860, &[733]),
    (3861, &[734]),
    (3862, &[740]),
    (3863, &[784]),
    (3864, &[785]),
    (3866, &[839]),
    (3867, &[872, 881]),
    (3868, &[917]),
    (3869, &[937]),
    (3870, &[968, 971, 974]),
];

/// A character with quest 0 marked done was hit by `mark_quest_completed`'s old bug (`adjust_quest_id`): quest 0 is
/// no quest (it showed as blank entries in the journal, Bob's bundle 20261112-223259), and the quests the scripts
/// meant were left unfinished. Clears it and marks those of `SCRIPTS_ALSO_COMPLETED` whose quest is done. Returns
/// whether anything changed. (A character given every quest, `finish_all_quests`, has them all already.)
pub fn repair_quests_marked_as_zero(
    completed: &mut crate::bitmask::QuestBitmask<COMPLETED_QUEST_BITMASK_SIZE>,
) -> bool {
    if !completed.contains(0) {
        return false;
    }
    completed.clear(0);
    let mut marked = Vec::new();
    for (quest, also) in SCRIPTS_ALSO_COMPLETED {
        if completed.contains(*quest) {
            for other in *also {
                if !completed.contains(*other) {
                    completed.set(*other);
                    marked.push(*other);
                }
            }
        }
    }
    tracing::info!(
        "Cleared quest 0 from the completed quests; marked {marked:?} done, as their scripts meant"
    );
    true
}

//! Utility functions for managing unlock data and bitmasks.

use crate::{ToServer, ZoneConnection, server::Bestiary};
use icarus::{Adventure::AdventureSheet, AetherCurrent::AetherCurrentSheet};
use kawari::{
    common::{ObjectId, value_to_flag_byte_index_value},
    constants::BEASTS_BITMASK_SIZE,
    ipc::zone::{ActorControlCategory, ServerZoneIpcData, ServerZoneIpcSegment},
};

/// Beastmaster, by its ClassJob row (the CLASSJOB of Strangers in the Wood, 5490.)
pub const CLASSJOB_BEASTMASTER: u16 = 43;

/// The list of beasts as the packet has it: 16 bytes, whatever's saved (nothing at all for a new character.)
/// The levels the three Battlehorns come at (the Action sheet's.)
const BATTLEHORN_LEVELS: [u16; 3] = [1, 10, 20];

fn beast_list(saved: &[u8]) -> [u8; BEASTS_BITMASK_SIZE] {
    let mut list = [0; BEASTS_BITMASK_SIZE];
    for (to, from) in list.iter_mut().zip(saved) {
        *to = *from;
    }
    list
}

impl ZoneConnection {
    /// The city aethernets' extra destinations (the gates, the airship landing): once every shard of a city's
    /// aethernet is attuned, its extras are learned (LearnTeleport each, after the last shard's), those that need a
    /// quest once it's done. Retail, Bob's Chronofoil capture cc62ad94 of 2026-10-28: the last of Limsa Lominsa's,
    /// Gridania's and Ul'dah's shards each brought their gates and airship landing at once (45, 46, 93; 31, 32, 94; 38,
    /// 39, 40, 95), before the city's big Aetheryte in Ul'dah, but not the White Wolf Gate (54), which needs quest 66338.
    pub async fn learn_aethernet_extras(&mut self) {
        let groups = self.game_data.lock().aethernet_extras();
        let mut learned = Vec::new();
        for (_, shards, extras) in groups {
            let has = |id: u32| self.player_data.aetheryte.unlocked.contains(id);
            if !shards.iter().all(|shard| has(*shard)) {
                continue;
            }
            for (extra, quest) in extras {
                if has(extra) || (quest != 0 && !self.quest_completed(quest)) {
                    continue;
                }
                learned.push(extra);
            }
        }
        for id in learned {
            self.player_data.aetheryte.unlocked.set(id);
            tracing::info!("Aethernet extra destination {id} learned");
            self.actor_control_self(ActorControlCategory::LearnTeleport { id, unlocked: true })
                .await;
        }
    }

    pub async fn toggle_orchestrion(&mut self, orchestrion_id: u32) {
        let should_unlock = self
            .player_data
            .unlock
            .orchestrion_rolls
            .toggle(orchestrion_id);

        let mut item_id = 0;

        if should_unlock {
            {
                let mut game_data = self.game_data.lock();
                item_id = game_data
                    .find_orchestrion_item_id(orchestrion_id)
                    .unwrap_or(0);
            }
        }

        self.actor_control_self(ActorControlCategory::ToggleOrchestrionUnlock {
            song_id: orchestrion_id,
            unlocked: should_unlock,
            item_id,
        })
        .await;
    }

    pub async fn toggle_glasses_style(&mut self, glasses_style_id: u32) {
        let should_unlock = self
            .player_data
            .unlock
            .glasses_styles
            .toggle(glasses_style_id);

        self.actor_control_self(ActorControlCategory::ToggleGlassesStyleUnlock {
            id: glasses_style_id,
            unlocked: should_unlock,
        })
        .await;
    }

    /// A fashion accessory, by its Ornament row. The mask's bit, and what the client is told, is that row's Order, as a
    /// mount's is (retail's 938: 34 for row 36, 52 for 55, 15 for 16; the client reads it so.) It was the row until
    /// 2026-12-28, which taught another accessory.
    pub async fn toggle_ornament(&mut self, ornament_id: u32) {
        let Some(order) = self.game_data.lock().find_ornament_order(ornament_id) else {
            return;
        };
        let should_unlock = self.player_data.unlock.ornaments.toggle(order);

        self.actor_control_self(ActorControlCategory::ToggleOrnamentUnlock {
            id: order,
            unlocked: should_unlock,
        })
        .await;
    }

    pub async fn unlock_buddy_equip(&mut self, buddy_equip_id: u32) {
        self.player_data
            .companion
            .unlocked_equip
            .set(buddy_equip_id);

        self.actor_control_self(ActorControlCategory::BuddyEquipUnlock { id: buddy_equip_id })
            .await;
    }

    pub async fn toggle_chocobo_taxi_stand(&mut self, chocobo_taxi_stand_id: u32) {
        let should_unlock = self
            .player_data
            .unlock
            .chocobo_taxi_stands
            .toggle(chocobo_taxi_stand_id);

        self.actor_control_self(ActorControlCategory::ToggleChocoboTaxiStandUnlock {
            id: chocobo_taxi_stand_id,
            unlocked: should_unlock,
        })
        .await;
    }

    pub async fn toggle_caught_fish(&mut self, caught_fish_id: u32) {
        let (value, index) = value_to_flag_byte_index_value(caught_fish_id);

        self.player_data.unlock.caught_fish.data[index as usize] ^= value;

        self.actor_control_self(ActorControlCategory::SetCaughtFishBitmask {
            index: index as u32,
            value: self.player_data.unlock.caught_fish.data[index as usize] as u32,
        })
        .await;
    }

    pub async fn toggle_caught_spearfish(&mut self, caught_spearfish_id: u32) {
        let (value, index) = value_to_flag_byte_index_value(caught_spearfish_id);

        self.player_data.unlock.caught_spearfish.data[index as usize] ^= value;

        self.actor_control_self(ActorControlCategory::SetCaughtSpearfishBitmask {
            index: index as u32,
            value: self.player_data.unlock.caught_spearfish.data[index as usize] as u32,
        })
        .await;
    }

    pub async fn toggle_triple_triad_card(&mut self, triple_triad_card_id: u32) {
        let should_unlock = self
            .player_data
            .unlock
            .triple_triad_cards
            .toggle(triple_triad_card_id);

        self.actor_control_self(ActorControlCategory::ToggleTripleTriadCardUnlock {
            id: triple_triad_card_id,
            unlocked: should_unlock,
        })
        .await;
    }

    // TODO: make logic that determines if all_vistas_recorded should be true or false automatically
    pub async fn toggle_adventure(&mut self, adventure_id: u32, all_vistas_recorded: bool) {
        let should_unlock = self.player_data.unlock.adventures.toggle(adventure_id);

        self.actor_control_self(ActorControlCategory::ToggleAdventureUnlock {
            id: adventure_id + AdventureSheet::STARTING_ROW,
            all_vistas_recorded,
            unlocked: should_unlock,
        })
        .await;
    }

    /// The client has seen a cutscene (client trigger 307): kept by its work index, and the client told of it when it's
    /// new. Retail's answer, 0.03 to 0.14 s later, was ActorControlSelf 516 with the index (never the cutscene's row: 1 for
    /// 647 was 549) 106 times in Bob's and Connor's Chronofoil captures; for one seen before (7), or one the game doesn't
    /// keep (217), there was none.
    pub async fn cutscene_seen(&mut self, cutscene_id: u32) {
        let Some(index) = self.game_data.lock().cutscene_work_index(cutscene_id) else {
            return;
        };
        if !self.player_data.unlock.cutscene_seen.contains(index) {
            self.toggle_cutscene_seen(index, true).await;
        }
    }

    /// Marks a cutscene (by its work index, `GameData::cutscene_work_index`) as seen or not.
    pub async fn toggle_cutscene_seen(&mut self, index: u32, value: bool) {
        if value {
            self.player_data.unlock.cutscene_seen.set(index);
        } else {
            self.player_data.unlock.cutscene_seen.clear(index);
        }

        self.actor_control_self(ActorControlCategory::ToggleCutsceneSeen {
            index,
            unlocked: value,
        })
        .await;
    }

    /// A minion a quest gives: Midgardsormr as The Rising Chorus's scene 20 ends (Bob's Chronofoil capture a65853e2,
    /// ActorControlSelf 271 [119, 1].) One they have stays theirs, and nothing is said.
    pub async fn unlock_minion(&mut self, minion_id: u32) {
        if !self.player_data.unlock.minions.contains(minion_id) {
            self.toggle_minion(minion_id).await;
        }
    }

    pub async fn toggle_minion(&mut self, minion_id: u32) {
        let should_unlock = self.player_data.unlock.minions.toggle(minion_id);

        self.actor_control_self(ActorControlCategory::ToggleMinionUnlock {
            minion_id,
            unlocked: should_unlock,
        })
        .await;
    }

    pub async fn toggle_aether_current(&mut self, aether_current_id: u32) {
        let aether_current_set;
        {
            let mut game_data = self.game_data.lock();
            aether_current_set = game_data.find_aether_current_set(aether_current_id as i32);
        }

        if let Some(aether_current_set_id) = aether_current_set {
            let should_unlock = self
                .player_data
                .aether_current
                .unlocked
                .toggle(aether_current_id - AetherCurrentSheet::STARTING_ROW);

            if should_unlock {
                let currents_needed_for_zone;
                let screen_image_id;

                {
                    let mut game_data = self.game_data.lock();

                    currents_needed_for_zone = game_data
                        .get_aether_currents_from_zone(aether_current_set_id)
                        .unwrap();

                    screen_image_id = game_data
                        .get_screenimage_from_aether_current_comp_flg_set(aether_current_set_id)
                        .unwrap();
                }

                let mut zone_complete = true;

                for current_needed in currents_needed_for_zone {
                    let current_unlocked = self.player_data.aether_current.unlocked.contains(
                        (current_needed - AetherCurrentSheet::STARTING_ROW as i32) as u32,
                    );

                    if !current_unlocked {
                        zone_complete = false;
                        break;
                    }
                }

                self.actor_control_self(ActorControlCategory::ToggleAetherCurrentUnlock {
                    id: aether_current_id,
                    attunement_complete: zone_complete,
                    padding: 0,
                    screen_image_id: screen_image_id as u16,
                    zone_id: aether_current_set_id as u8,
                    unk1: zone_complete,
                    show_flying_mounts_help: false,
                    remove_aether_current: false,
                })
                .await;
            } else {
                self.actor_control_self(ActorControlCategory::ToggleAetherCurrentUnlock {
                    id: aether_current_id,
                    attunement_complete: false,
                    padding: 0,
                    screen_image_id: 0,
                    zone_id: aether_current_set_id as u8,
                    unk1: false,
                    show_flying_mounts_help: false,
                    remove_aether_current: true,
                })
                .await;
            }
        }
    }

    pub async fn toggle_aether_current_comp_flg_set(
        &mut self,
        aether_current_comp_flg_set_id: u32,
    ) {
        // Because AetherCurrentCompFlgSet starts at Index 1, we need to adjust the mask so this gives the proper values
        let should_unlock = self
            .player_data
            .aether_current
            .comp_flg_set
            .toggle(aether_current_comp_flg_set_id - 1);

        let screen_image_id;
        {
            let mut game_data = self.game_data.lock();
            screen_image_id = game_data
                .get_screenimage_from_aether_current_comp_flg_set(aether_current_comp_flg_set_id)
                .unwrap();
        }

        self.actor_control_self(ActorControlCategory::ToggleAetherCurrentUnlock {
            id: 0xFFFFFFFF, // The client does a check, if (as of 7.31h) id is greater than 56, then no individual Aether Current logic is done. This, hopefully, lasts for long.
            attunement_complete: should_unlock,
            padding: 0,
            screen_image_id: screen_image_id as u16,
            zone_id: aether_current_comp_flg_set_id as u8,
            unk1: should_unlock,
            show_flying_mounts_help: false,
            remove_aether_current: !should_unlock,
        })
        .await;

        // A zone's aether currents all attuned completes its "Freebird" achievement.
        self.check_achievements(true).await;
    }

    // Difference between this an toggle_orchestrion, is that this one doesn't send an ActorControlSelf
    // The GM command itself manages the unlock for the client, so it isn't needed here
    pub fn gm_set_orchestrion(&mut self, value: bool, orchestrion_id: u32) {
        if value {
            self.player_data
                .unlock
                .orchestrion_rolls
                .set(orchestrion_id);
        } else {
            self.player_data
                .unlock
                .orchestrion_rolls
                .clear(orchestrion_id);
        }
    }

    /// A Beastmaster's beast (an XBMPet row) is learned, from the enemy `captured` or a gourd (nobody): ActorControl 1547
    /// with its Pet row, to the player and everyone around. The client asks for the list then (client trigger 2421,
    /// `send_beasts`.) Bob's Chronofoil captures 811cb228 (2026-12-26, the Cu Sith Gourd) and 65d51be7 (2026-12-29, a
    /// cactuar.) Whether there is such a beast.
    pub async fn learn_beast(&mut self, beast: u32, captured: ObjectId) -> bool {
        let Some(pet_id) = self.game_data.lock().get_beast_pet(beast) else {
            tracing::warn!("There's no beast {beast}");
            return false;
        };
        self.player_data.unlock.beasts.set(beast - 1);
        let actor_id = self.player_data.character.actor_id;
        let category = ActorControlCategory::BeastLearned {
            captured,
            pet_id,
            beast,
        };
        self.actor_control(actor_id, category.clone()).await;
        self.handle
            .send(ToServer::BroadcastActorControl(actor_id, category))
            .await;
        self.tell_the_server_of_beasts().await;
        true
    }

    /// The pact is forged with an enemy felled (`familiar::captured`): the EXP of a first capture, then the beast, as
    /// retail's came: 220 with nothing on top, where level 3 took 1,100 (Bob's Chronofoil capture 65d51be7, the only one
    /// there is: that it's a fifth of a level's at every level is a guess.)
    pub async fn capture_beast(&mut self, beast: u32, captured: ObjectId) {
        if self.player_data.unlock.beasts.contains(beast - 1) {
            return;
        }
        let exp = {
            let mut game_data = self.game_data.lock();
            let level = self.current_level(&game_data);
            game_data.get_max_exp(level as u32) / 5
        };
        self.add_exp(exp).await;
        self.learn_beast(beast, captured).await;
    }

    /// The beasts the Beastmaster has: as the class is unlocked, and when the client asks (client trigger 2421.)
    pub async fn send_beasts(&mut self) {
        let learned = beast_list(&self.player_data.unlock.beasts.data);
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::Beasts { learned });
        self.send_ipc_self(ipc).await;
        self.tell_the_server_of_beasts().await;
    }

    /// The beasts on the three Battlehorns, from the Master's Bestiary (client trigger 2420): only ones they have, each on
    /// one horn, and a horn for each of the levels 1, 10 and 20.
    pub async fn assign_battlehorns(&mut self, horns: [u32; 3]) {
        let level = self.level_for(CLASSJOB_BEASTMASTER).unwrap_or_default();
        let has = |beast: u32| {
            (1..=u8::MAX as u32).contains(&beast)
                && self.player_data.unlock.beasts.contains(beast - 1)
        };
        let mut assigned = [0u8; 3];
        for (horn, beast) in horns.into_iter().enumerate() {
            if has(beast) && level >= BATTLEHORN_LEVELS[horn] && !assigned.contains(&(beast as u8))
            {
                assigned[horn] = beast as u8;
            }
        }
        self.player_data.unlock.battlehorns.data = assigned.to_vec();
        self.tell_the_server_of_beasts().await;
        self.send_battlehorns().await;
    }

    fn battlehorns(&self) -> [u8; 3] {
        let saved = &self.player_data.unlock.battlehorns.data;
        std::array::from_fn(|horn| saved.get(horn).copied().unwrap_or(0))
    }

    /// ActorControlSelf 1545 with the horns.
    async fn send_battlehorns(&mut self) {
        let [first, second, third] = self.battlehorns().map(u32::from);
        self.actor_control_self(ActorControlCategory::Battlehorns {
            first,
            second,
            third,
        })
        .await;
    }

    async fn tell_the_server_of_beasts(&mut self) {
        let bestiary = Bestiary {
            learned: self.player_data.unlock.beasts.data.clone(),
            horns: self.battlehorns(),
        };
        self.handle
            .send(ToServer::SetBestiary(
                self.player_data.character.actor_id,
                bestiary,
            ))
            .await;
    }

    /// At login: the horns, as retail sent every character (`[0, 0, 0]` for those with none, a Beastmaster with only the Cu
    /// Sith among them: Bob's Chronofoil captures 65d51be7, 44b21690, 7cf9b2be, ae9f13ce and 2e60b331.) The list of beasts
    /// isn't sent then: the client asks for it as the Master's Bestiary opens.
    pub async fn send_battlehorns_at_login(&mut self) {
        self.tell_the_server_of_beasts().await;
        self.send_battlehorns().await;
    }
}

impl ZoneConnection {
    /// Whether this character has cleared an InstanceContent (the cleared bitmasks, indexed as the unlocked ones:
    /// dungeons from 1, guildhests from 10001, trials from 20001, raids from 30001.) Other kinds never count as cleared.
    pub fn has_cleared_content(&self, content: u16) -> bool {
        let kind = self.game_data.lock().find_type_for_content(content);
        let content_data = &self.player_data.content;
        match kind {
            Some(kawari::common::InstanceContentType::Dungeon) => content
                .checked_sub(1)
                .is_some_and(|i| content_data.cleared_dungeons.contains(i as u32)),
            Some(kawari::common::InstanceContentType::Guildhests) => content
                .checked_sub(10001)
                .is_some_and(|i| content_data.cleared_guildhests.contains(i as u32)),
            Some(kawari::common::InstanceContentType::Trial) => content
                .checked_sub(20001)
                .is_some_and(|i| content_data.cleared_trials.contains(i as u32)),
            Some(kawari::common::InstanceContentType::Raid) => content
                .checked_sub(30001)
                .is_some_and(|i| content_data.cleared_raids.contains(i as u32)),
            _ => false,
        }
    }

    /// Records an InstanceContent as cleared (see `has_cleared_content`.)
    pub fn set_content_cleared(&mut self, content: u16) {
        let kind = self.game_data.lock().find_type_for_content(content);
        let content_data = &mut self.player_data.content;
        match kind {
            Some(kawari::common::InstanceContentType::Dungeon) if content >= 1 => {
                content_data.cleared_dungeons.set(content as u32 - 1)
            }
            Some(kawari::common::InstanceContentType::Guildhests) if content >= 10001 => {
                content_data.cleared_guildhests.set(content as u32 - 10001)
            }
            Some(kawari::common::InstanceContentType::Trial) if content >= 20001 => {
                content_data.cleared_trials.set(content as u32 - 20001)
            }
            Some(kawari::common::InstanceContentType::Raid) if content >= 30001 => {
                content_data.cleared_raids.set(content as u32 - 30001)
            }
            _ => {}
        }
    }

    /// Whether this character has unlocked an InstanceContent (the bitmasks `unlock_content` sets, with its offsets:
    /// dungeons from 1, guildhests from 10001, trials from 20001, raids from 30001.) Other kinds count as unlocked.
    pub fn has_unlocked_content(&self, game_data: &mut crate::GameData, content: u16) -> bool {
        let content_data = &self.player_data.content;
        match game_data.find_type_for_content(content) {
            Some(kawari::common::InstanceContentType::Dungeon) => content
                .checked_sub(1)
                .is_some_and(|i| content_data.unlocked_dungeons.contains(i as u32)),
            Some(kawari::common::InstanceContentType::Guildhests) => content
                .checked_sub(10001)
                .is_some_and(|i| content_data.unlocked_guildhests.contains(i as u32)),
            Some(kawari::common::InstanceContentType::Trial) => content
                .checked_sub(20001)
                .is_some_and(|i| content_data.unlocked_trials.contains(i as u32)),
            Some(kawari::common::InstanceContentType::Raid) => content
                .checked_sub(30001)
                .is_some_and(|i| content_data.unlocked_raids.contains(i as u32)),
            _ => true,
        }
    }

    /// A duty for a roulette among those this character (who queues, so the party's leader) has unlocked and is high
    /// enough for on their current class; None if there are none.
    pub fn pick_roulette_duty(
        &self,
        game_data: &mut crate::GameData,
        roulette: crate::Roulette,
        limited_leveling: bool,
    ) -> Option<u16> {
        let level = self.current_level(game_data) as u8;
        // Limited Leveling Roulette: the party's levels, the player's own first (`duty_finder::limited_leveling_allows`.)
        let mut party_levels = vec![level];
        party_levels.extend(self.bot_party_levels.iter().copied());
        let limited = limited_leveling && matches!(roulette, crate::Roulette::Leveling);
        // Retail only rolls duties the party has unlocked and is high enough for (Bob, 2026-10-24: Kawari rolled any.)
        let allowed: Vec<u16> = game_data
            .roulette_duties(roulette)
            .into_iter()
            .filter(|(_, content, required)| {
                *required <= level
                    && content.is_none_or(|c| self.has_unlocked_content(game_data, c))
                    && (!limited
                        || crate::server::duty_finder::limited_leveling_allows(
                            *required,
                            &party_levels,
                        ))
            })
            .map(|(id, _, _)| id as u16)
            .collect();
        fastrand::choice(allowed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bitmask::Bitmask;

    /// The Cu Sith (XBMPet row 1) is the list's first bit, as retail's `01 00…` after the gourd (capture 811cb228), and a
    /// character saved before the list existed has none.
    #[test]
    fn the_beast_list() {
        assert_eq!(beast_list(&[]), [0; BEASTS_BITMASK_SIZE]);
        let mut saved = Bitmask::<BEASTS_BITMASK_SIZE>::default();
        saved.set(1 - 1);
        let mut expected = [0; BEASTS_BITMASK_SIZE];
        expected[0] = 1;
        assert_eq!(beast_list(&saved.data), expected);
    }
}

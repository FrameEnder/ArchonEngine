//! What an item's use brings about, once its action's effect has played: a coffer's pieces, what an item teaches, an
//! MGP Voucher's MGP. Retail's came a set time after the ActionEffect (`ItemUse::takes`), so they wait on the connection
//! (`ZoneConnection::item_uses_due`) for the main loop.

use std::time::{Duration, Instant};

use kawari::{
    common::{ContainerType, ERR_INVENTORY_ADD_FAILED, ItemOperationKind},
    ipc::zone::{ActorControlCategory, ServerZoneIpcData, ServerZoneIpcSegment},
};

use crate::{
    ItemInfoQuery, ZoneConnection,
    bitmask::Bitmask,
    coffers::{self, Coffer},
    inventory::Item,
};

/// LogMessage 789: the item went into the bags (retail's after a piece of gear, not after materials.)
const LOG_MESSAGE_INTO_BAGS: u32 = 789;
/// 788: it went into the armoury chest.
const LOG_MESSAGE_INTO_ARMOURY: u32 = 788;
/// 1950: the coffer can't be used, one of its pieces is unique and they have it (the coffer and the piece.)
const LOG_MESSAGE_ALREADY_CARRIED: u32 = 1950;
/// 1951: nothing in the coffer is the class's.
const LOG_MESSAGE_NOTHING_FOR_CLASS: u32 = 1951;
/// 1952: the coffer isn't for here (settlements and non-instanced areas only.)
const LOG_MESSAGE_NOT_HERE: u32 = 1952;
/// A high-quality item's ID in a log line is 1,000,000 more.
const HQ_ITEM: u32 = 1_000_000;
const ITEM_FLAG_HQ: u8 = 1;

/// An item used, waiting for its result.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemUse {
    /// A coffer (`coffers.rs`.)
    Coffer { item: u32 },
    /// Something learned: one of `ZoneConnection::learn_from_item`'s kinds.
    Learn { kind: String, id: u32, item: u32 },
    /// An MGP Voucher.
    MgpVoucher { item: u32, mgp: u32 },
    /// A Company Seal Voucher.
    SealVoucher { item: u32, seals: u32 },
    /// An aetheryte ticket, and where it goes.
    Ticket {
        item: u32,
        territory: u16,
        pop_range: u32,
    },
}

impl ItemUse {
    /// How long after the ActionEffect retail's came: a coffer's 1.65 to 1.70 s (36 kinds), the others' 0.62 to 0.67 s
    /// (69 minions, mounts, rolls, cards, emotes, framer's kits and so on; two vouchers), an aetheryte ticket's 1.07
    /// (85), across Bob's and Connor's Chronofoil captures.
    fn takes(&self) -> Duration {
        match self {
            ItemUse::Coffer { .. } => Duration::from_millis(1650),
            ItemUse::Learn { .. } | ItemUse::MgpVoucher { .. } | ItemUse::SealVoucher { .. } => {
                Duration::from_millis(620)
            }
            ItemUse::Ticket { .. } => Duration::from_millis(1070),
        }
    }
}

/// The operation that ends the InventoryTransaction of an item that taught something: one for each sort of thing
/// (retail's, every such use of six versions, counted from the first item operation.)
fn learned_with(kind: &str) -> ItemOperationKind {
    match kind {
        "triple_triad_card" => ItemOperationKind::LearnCard,
        "orchestrion" => ItemOperationKind::LearnOrchestrion,
        "framers_kit" => ItemOperationKind::LearnFramersKit,
        "glasses" => ItemOperationKind::LearnFacewear,
        "beast" => ItemOperationKind::LearnBeast,
        _ => ItemOperationKind::UseItem,
    }
}

/// ActorControlSelf 337 for a secret recipe book: the byte of the mask and the bit in it (retail's `[9, 16]` for row
/// 76, Bob's Chronofoil capture 281f92fb.)
fn recipe_book_bit(book: u32) -> (u32, u32) {
    (book / 8, 1 << (book % 8))
}

fn has<const N: usize>(mask: &Bitmask<N>, id: u32) -> bool {
    (id as usize / 8) < mask.data.len() && mask.contains(id)
}

impl ZoneConnection {
    /// An item was used; its result comes when retail's does.
    pub fn use_item(&mut self, used: ItemUse) {
        self.item_uses_due
            .push_back((Instant::now() + used.takes(), used));
    }

    /// When the next used item's result is due.
    pub fn next_item_use(&self) -> Option<Instant> {
        self.item_uses_due.iter().map(|(at, _)| *at).min()
    }

    /// The results that are due.
    pub async fn finish_item_uses(&mut self) {
        let now = Instant::now();
        while let Some(index) = self.item_uses_due.iter().position(|(at, _)| *at <= now) {
            let Some((_, used)) = self.item_uses_due.remove(index) else {
                return;
            };
            match used {
                ItemUse::Coffer { item } => self.open_coffer(item).await,
                ItemUse::Learn { kind, id, item } => self.learn_from_item(&kind, id, item).await,
                ItemUse::MgpVoucher { item, mgp } => self.redeem_mgp_voucher(item, mgp).await,
                ItemUse::SealVoucher { item, seals } => self.redeem_seal_voucher(item, seals).await,
                ItemUse::Ticket {
                    item,
                    territory,
                    pop_range,
                } => self.teleport_by_ticket(item, territory, pop_range).await,
            }
        }
    }

    /// Uses up one of an item as retail does where it taught something (or was an aetheryte ticket): its slot, an
    /// InventoryTransaction (Update with what's left of the stack, Discard with 1 when it was the last) and its finish,
    /// with the operation it all was.
    pub async fn use_up_with_transaction(&mut self, item: u32, finish: ItemOperationKind) {
        let Some((container, slot)) = self.player_data.inventory.use_up_one_at(item) else {
            return;
        };
        self.tell_used_up(item, container, slot, finish).await;
    }

    /// An item gone with its effect (`player:use_up_item`), whose ActionEffect follows: the same packets, before it.
    pub async fn use_up_with_effect(
        &mut self,
        item: u32,
        high_quality: bool,
        page: u16,
        slot: u16,
    ) {
        let Some((container, slot)) =
            self.player_data
                .inventory
                .use_up_one_from(item, high_quality, page, slot)
        else {
            tracing::warn!("Item {item} used, but there's none in the bags");
            return;
        };
        self.tell_used_up(item, container, slot, ItemOperationKind::UseItem)
            .await;
    }

    async fn tell_used_up(
        &mut self,
        item: u32,
        container: ContainerType,
        slot: u16,
        finish: ItemOperationKind,
    ) {
        let left = self
            .player_data
            .inventory
            .get_item(container, slot)
            .map(|item| item.quantity.max(0) as u32)
            .unwrap_or_default();
        self.send_inventory_slot(container, slot).await;
        let ipc = ServerZoneIpcSegment::new(ServerZoneIpcData::InventoryTransaction {
            sequence: self.player_data.item_sequence,
            operation_type: if left > 0 {
                ItemOperationKind::Update
            } else {
                ItemOperationKind::Discard
            },
            src_actor_id: self.player_data.character.actor_id,
            src_storage_id: container,
            src_container_index: slot,
            src_stack: left.max(1),
            src_item_id: item,
            dst_actor_id: Default::default(),
            dst_storage_id: ContainerType::DiscardingItemSentinel,
            dst_storage_high: 0xFFFF,
            dst_container_index: u16::MAX,
            dst_stack: 0,
            dst_item_id: 0,
        });
        self.send_ipc_self(ipc).await;
        self.send_inventory_transaction_finish(finish, 2).await;
    }

    async fn log_message_of(&mut self, log_message: u32, param1: u32, param2: u32) {
        self.actor_control_self(ActorControlCategory::LogMessagePlayer {
            log_message,
            param1,
            param2,
            param3: 0,
            param4: 0,
            param5: 0,
        })
        .await;
    }

    /// The pieces of a coffer the current class or job can wear (each item's ClassJobCategory.)
    fn pieces_for_class(&self, pieces: Vec<u32>) -> Vec<u32> {
        let class_job = self.player_data.classjob.current_class as u8;
        let mut game_data = self.game_data.lock();
        pieces
            .into_iter()
            .filter(|piece| {
                let Some(info) = game_data.get_item_info(ItemInfoQuery::ById(*piece)) else {
                    return false;
                };
                game_data
                    .get_applicable_classjobs(info.classjob_category as u16)
                    .contains(&class_job)
            })
            .collect()
    }

    /// A coffer opened (`coffers.rs` has what it holds.) As retail's went (some 60 openings in Bob's and Connor's
    /// Chronofoil captures): ActorControlSelf 527 for each thing (`[1232, 0, item]`, or `[1233, 0, item, quantity]` for
    /// several; a high-quality one as its ID plus 1,000,000), the coffer's slot, then for each the ack
    /// (0xFFFFFFFF, 6), its slot and, for gear, LogMessage 789 or 788. Where it can't be opened nothing's used up and a
    /// log line says why: 1951 with nothing for the class (df31880a), 1950 with a unique piece already carried
    /// (216f28eb: Paladin's Ancient Arms, six tries.) 1952 in a duty is by the line's own text; no retail use.
    async fn open_coffer(&mut self, coffer_id: u32) {
        const OBTAINED: u32 = 527;
        const OBTAINED_ONE: u32 = 1232;
        const OBTAINED_SEVERAL: u32 = 1233;
        if self.player_data.inventory.count_in_bags(coffer_id) == 0 {
            tracing::warn!("Coffer {coffer_id} opened, but there's none in the bags");
            return;
        }
        if self.content_finder_condition_id != 0 || self.content_handler_id.is_some() {
            tracing::info!("Coffer {coffer_id} not opened: in instanced content");
            self.log_message_of(LOG_MESSAGE_NOT_HERE, coffer_id, 0)
                .await;
            return;
        }
        let high_quality = coffers::gives_high_quality(coffer_id);
        let given: Vec<(u32, u32, bool)> = match coffers::coffer(coffer_id) {
            Some(Coffer::ByClass(pieces)) => self
                .pieces_for_class(pieces)
                .into_iter()
                .map(|piece| (piece, 1, high_quality))
                .collect(),
            Some(Coffer::Everything(pieces)) => pieces
                .into_iter()
                .map(|piece| (piece, 1, high_quality))
                .collect(),
            Some(Coffer::OneOf(loot)) => coffers::draw(&loot, |below| fastrand::u32(..below))
                .into_iter()
                .collect(),
            None => {
                self.send_notice(&format!("What coffer {coffer_id} holds isn't known."))
                    .await;
                return;
            }
        };
        if given.is_empty() {
            tracing::info!("Coffer {coffer_id} holds nothing for the class");
            self.log_message_of(LOG_MESSAGE_NOTHING_FOR_CLASS, coffer_id, 0)
                .await;
            return;
        }
        let mut items = Vec::new();
        let mut carried = None;
        {
            let mut game_data = self.game_data.lock();
            for (id, quantity, high_quality) in &given {
                let Some(info) = game_data.get_item_info(ItemInfoQuery::ById(*id)) else {
                    tracing::warn!("Coffer {coffer_id}: item {id} isn't in the game's data");
                    continue;
                };
                if game_data.item_is_unique(*id) && self.player_data.inventory.count_owned(*id) > 0
                {
                    carried = carried.or(Some(*id));
                }
                let is_gear = info.equip_category != Default::default();
                let mut item = Item::new(&info, *quantity as i32);
                if *high_quality {
                    item.item_flags |= ITEM_FLAG_HQ;
                }
                items.push((item, is_gear));
            }
        }
        if let Some(carried) = carried {
            self.log_message_of(LOG_MESSAGE_ALREADY_CARRIED, coffer_id, carried)
                .await;
            return;
        }
        // Room for every piece, tried on a copy first (the coffer's own slot isn't freed until it's opened.)
        let mut trial = self.player_data.inventory.clone();
        if !items
            .iter()
            .all(|(item, _)| trial.add_obtained_item(item.clone()))
        {
            self.send_notice(ERR_INVENTORY_ADD_FAILED).await;
            return;
        }
        tracing::info!("Coffer {coffer_id} opened: {given:?}");
        let shown = |item: &Item| {
            item.item_id
                + if item.item_flags & ITEM_FLAG_HQ != 0 {
                    HQ_ITEM
                } else {
                    0
                }
        };
        for (item, _) in &items {
            let several = item.quantity > 1;
            self.actor_control_self(ActorControlCategory::Unknown {
                category: OBTAINED,
                param1: if several {
                    OBTAINED_SEVERAL
                } else {
                    OBTAINED_ONE
                },
                param2: 0,
                param3: shown(item),
                param4: if several { item.quantity as u32 } else { 0 },
                param5: 0,
            })
            .await;
        }
        self.item_used_up(coffer_id).await;
        for (item, is_gear) in items {
            let id = shown(&item);
            let Some((container, slot)) = self.player_data.inventory.add_obtained_item_at(item)
            else {
                self.send_notice(ERR_INVENTORY_ADD_FAILED).await;
                continue;
            };
            self.send_inventory_ack(u32::MAX).await;
            self.send_inventory_slot(container, slot).await;
            if is_gear {
                let line = match container {
                    ContainerType::Inventory0
                    | ContainerType::Inventory1
                    | ContainerType::Inventory2
                    | ContainerType::Inventory3 => LOG_MESSAGE_INTO_BAGS,
                    _ => LOG_MESSAGE_INTO_ARMOURY,
                };
                self.log_message_of(line, id, 0).await;
            }
        }
    }

    /// A Company Seal Voucher (ItemAction 41120, the seals in Data[0]): its seals for the company the player's in, up to
    /// what their rank holds. With no company, or no room for any, it's kept. Retail's use wasn't recorded: that it goes
    /// as an MGP Voucher does, with a quest's seals' log line, is a guess.
    async fn redeem_seal_voucher(&mut self, item: u32, seals: u32) {
        let company = self.player_data.grand_company.active_company as u32;
        if company == 0 || self.player_data.inventory.count_in_bags(item) == 0 {
            tracing::info!("Seal voucher {item} not redeemed (Grand Company {company})");
            return;
        }
        self.item_used_up(item).await;
        self.give_company_seals(company, seals).await;
    }

    /// Whether what an item teaches is known already. `None` for something that isn't there to learn.
    fn already_learned(&self, kind: &str, id: u32) -> Option<bool> {
        let unlock = &self.player_data.unlock;
        Some(match kind {
            "minion" => has(&unlock.minions, id),
            "mount" => has(
                &unlock.mounts,
                self.game_data
                    .lock()
                    .find_mount_order(id)
                    .filter(|order| *order >= 0)? as u32,
            ),
            "unlock" => has(&unlock.unlocks, id),
            "buddy_equip" => has(&self.player_data.companion.unlocked_equip, id),
            "triple_triad_card" => has(&unlock.triple_triad_cards, id),
            "ornament" => has(
                &unlock.ornaments,
                self.game_data.lock().find_ornament_order(id)?,
            ),
            "orchestrion" => has(&unlock.orchestrion_rolls, id),
            "glasses" => has(
                &unlock.glasses_styles,
                self.game_data.lock().get_glasses_style(id)?,
            ),
            // (Bit N is row N + 1; row 0 is no beast.)
            "beast" => has(&unlock.beasts, id.checked_sub(1)?),
            "recipe_book" => id == 0 || has(&unlock.secret_recipe_books, id),
            "achievement" => self.has_achievement(id),
            "framers_kit" => id == 0 || has(&unlock.framers_kits, id),
            _ => {
                tracing::warn!("An item teaches something unknown ({kind} {id})");
                return None;
            }
        })
    }

    /// Learns what an item teaches and uses one up, as using it does on retail. `kind` comes from `items/Items.lua`,
    /// which names the ItemAction types the client's own check (UIState::IsItemActionUnlocked, `0x868890`) knows:
    /// "minion" (853, Data[0]), "buddy_equip" (1013), "mount" (1322), "recipe_book" (2136, a SecretRecipeBook row),
    /// "unlock" (2633 and 43141: an unlock link, which is what emotes, hairstyles and many other items teach),
    /// "triple_triad_card" (3357, the item's AdditionalData), "ornament" (20086, an Ornament row), "orchestrion"
    /// (25183), "framers_kit" (29459), "glasses" (37312, a Glasses row) and "beast" (50454); and "achievement" (18083, a
    /// certification's.) Already known: nothing
    /// happens and the item is kept (the client normally won't let it be used then.)
    ///
    /// Retail's order: what tells the client, a card's log line, the item (`use_up_with_transaction`), then an unlock
    /// link's 946 with the item, or an ornament's log line.
    async fn learn_from_item(&mut self, kind: &str, id: u32, item_id: u32) {
        /// "… card has been claimed and added to your card list."
        const LOG_MESSAGE_CARD_CLAIMED: u32 = 4744;
        /// "You acquire the … personal effect" (the Ornament row.)
        const LOG_MESSAGE_ORNAMENT_ACQUIRED: u32 = 5701;
        /// "You learn … master … recipes": the class and how many the book has (retail's `[12, 49]` for Master
        /// Leatherworker VIII, whose recipes are 49.)
        const LOG_MESSAGE_RECIPES_LEARNED: u32 = 1228;

        if self.player_data.inventory.count_in_bags(item_id) == 0 {
            tracing::warn!("Item {item_id} used, but there's none in the bags");
            return;
        }
        match self.already_learned(kind, id) {
            Some(false) => {}
            known => {
                tracing::info!("Item {item_id} teaches nothing: {kind} {id} (known: {known:?})");
                return;
            }
        }

        tracing::info!("Item {item_id} teaches {kind} {id}");
        match kind {
            "minion" => self.toggle_minion(id).await,
            "mount" => {
                let order = self.game_data.lock().find_mount_order(id).unwrap_or(0) as u32;
                self.player_data.unlock.mounts.set(order);
                self.actor_control_self(ActorControlCategory::ToggleMountUnlock {
                    order,
                    id,
                    unlocked: true,
                })
                .await;
            }
            "unlock" => {
                self.player_data.unlock.unlocks.set(id);
                self.actor_control_self(ActorControlCategory::ToggleUnlock { id, unlocked: true })
                    .await;
            }
            "buddy_equip" => self.unlock_buddy_equip(id).await,
            "triple_triad_card" => {
                self.toggle_triple_triad_card(id).await;
                self.log_message_of(LOG_MESSAGE_CARD_CLAIMED, id, 0).await;
            }
            "ornament" => self.toggle_ornament(id).await,
            "orchestrion" => self.toggle_orchestrion(id).await,
            "glasses" => {
                let style = self.game_data.lock().get_glasses_style(id).unwrap_or(0);
                self.toggle_glasses_style(style).await;
            }
            "achievement" => self.complete_achievement(id, true).await,
            "beast" => {
                self.learn_beast(id, kawari::common::ObjectId::default())
                    .await;
            }
            "recipe_book" => {
                self.player_data.unlock.secret_recipe_books.set(id);
                let (byte, bit) = recipe_book_bit(id);
                self.actor_control_self(ActorControlCategory::SecretRecipeBookUnlock { byte, bit })
                    .await;
                let recipes = self.game_data.lock().recipes_in_book(id);
                if let Some((class_job, count)) = recipes {
                    self.send_event_log_message(
                        LOG_MESSAGE_RECIPES_LEARNED,
                        vec![class_job, count],
                    )
                    .await;
                }
            }
            "framers_kit" => {
                self.player_data.unlock.framers_kits.set(id);
                self.actor_control_self(ActorControlCategory::FramersKitUnlock {
                    id,
                    unlocked: true,
                    item_id,
                })
                .await;
            }
            _ => {}
        }

        self.use_up_with_transaction(item_id, learned_with(kind))
            .await;
        match kind {
            "unlock" => {
                self.actor_control_self(ActorControlCategory::LearnedFromItem { item_id })
                    .await;
            }
            "ornament" => {
                self.log_message_of(LOG_MESSAGE_ORNAMENT_ACQUIRED, id, 0)
                    .await;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What ended each item's transaction on retail's 2026.11.25 (where the first item operation was 615.)
    #[test]
    fn a_lesson_s_transaction_ends_with_its_own_operation() {
        let first = kawari::common::BASE_INVENTORY_ACTION;
        for (kind, retails) in [
            ("minion", 741),
            ("mount", 741),
            ("unlock", 741),
            ("buddy_equip", 741),
            ("orchestrion", 729),
            ("glasses", 801),
            ("beast", 823),
        ] {
            assert_eq!(learned_with(kind) as u32 - first, retails - 615, "{kind}");
        }
        // 2026.10.16's framer's kits and 2026.09.15's cards, recipe book and ornament (first operations 234 and 508.)
        assert_eq!(learned_with("framers_kit") as u32 - first, 410 - 234);
        assert_eq!(learned_with("triple_triad_card") as u32 - first, 602 - 508);
        assert_eq!(learned_with("recipe_book") as u32 - first, 634 - 508);
        assert_eq!(learned_with("ornament") as u32 - first, 634 - 508);
        assert_eq!(ItemOperationKind::AetheryteTicket as u32 - first, 742 - 615);
    }

    /// Master Leatherworker VIII (29488, SecretRecipeBook 76): retail's `[9, 16]`, and the mask's byte 9.
    #[test]
    fn a_recipe_book_s_bit() {
        assert_eq!(recipe_book_bit(76), (9, 16));
        let mut mask: Bitmask<14> = Default::default();
        mask.set(76);
        assert!(has(&mask, 76) && !has(&mask, 75));
        assert_eq!(mask.data[9], 16);
        assert!(!has(&mask, 5000));
    }

    /// A coffer's result comes later than a lesson's, as retail's do.
    #[test]
    fn results_come_when_retails_did() {
        let coffer = ItemUse::Coffer { item: 20620 }.takes();
        let lesson = ItemUse::Learn {
            kind: "minion".to_string(),
            id: 15,
            item: 6176,
        }
        .takes();
        assert_eq!((coffer.as_millis(), lesson.as_millis()), (1650, 620));
    }

    /// Each lesson in `items/Items.lua` is one this knows, with the ID where the client's own check has it.
    #[test]
    fn the_script_s_lessons() {
        let script = std::fs::read_to_string("../../resources/scripts/items/Items.lua").unwrap();
        let lua = mlua::Lua::new();
        lua.load(&script).exec().unwrap();
        for (item, action, data, additional, expected) in [
            // A Beastmaster's gourd (Bob's Chronofoil capture 811cb228.)
            (49805, 50454, 1, 0, ("beast", 1)),
            // Retail's framer's kit (612b5f0f: ActorControlSelf 942 `[119, 1, 41377]`) and recipe book (281f92fb.)
            (41377, 29459, 0, 119, ("framers_kit", 119)),
            (29488, 2136, 76, 0, ("recipe_book", 76)),
            (41466, 20086, 36, 0, ("ornament", 36)),
        ] {
            let taught: (String, u32, u32) = lua
                .load(format!(
                    "local taught
                     runAction = function() return {{}} end
                     local player = {{ learn_from_item = function(_, kind, id, item)
                         taught = {{ kind, id, item }} end }}
                     dispatchItem(player, {item}, {action}, {{ {data}, 0, 0, 0 }}, {additional}, true, false)
                     return taught[1], taught[2], taught[3]"
                ))
                .eval()
                .unwrap();
            assert_eq!(taught, (expected.0.to_string(), expected.1, item));
        }
    }

    /// Retail's Cordial, food, confetti, Gysahl Greens and potion were used up with their effects; a lesson, a coffer or
    /// a ticket isn't by the script (its result uses it up), and what isn't handled is kept.
    #[test]
    fn what_the_script_uses_up() {
        let script = std::fs::read_to_string("../../resources/scripts/items/Items.lua").unwrap();
        let lua = mlua::Lua::new();
        lua.load(&script).exec().unwrap();
        for (action, misc, used_up) in [
            (1055, false, true),
            (844, false, true),
            (846, false, true),
            (847, false, true),
            (944, true, true),
            (851, false, true),
            (853, false, false),
            (4647, true, false),
            (9994, false, false),
            (2894, false, false),
            (25174, true, false),
            (19743, true, false),
        ] {
            let used: bool = lua
                .load(format!(
                    "local used = false
                     runAction = function() return {{}} end
                     local player = setmetatable({{ max_hp = 100, max_mp = 100,
                         use_up_item = function() used = true end }},
                         {{ __index = function() return function() end end }})
                     dispatchItem(player, 1, {action}, {{ 1, 1, 1, 1, 1 }}, 0, {misc}, false)
                     return used"
                ))
                .eval()
                .unwrap();
            assert_eq!(used, used_up, "action {action}");
        }
    }

    /// Coffers of both actions are opened by the server (Bob, 2026-12-28: 20620 twice, "isn't known yet".)
    #[test]
    fn the_script_opens_every_coffer() {
        let script = std::fs::read_to_string("../../resources/scripts/items/Items.lua").unwrap();
        let lua = mlua::Lua::new();
        lua.load(&script).exec().unwrap();
        for (item, action) in [(20620, 4647), (38471, 29153)] {
            let (file, arg): (String, u32) = lua
                .load(format!(
                    "runAction = function(file, arg) return file, arg end
                     return dispatchItem({{}}, {item}, {action}, {{ 0, 0, 0, 0 }}, 0, true, false)"
                ))
                .eval()
                .unwrap();
            assert_eq!((file.as_str(), arg), ("items/Coffer.lua", item));
        }
    }
}

# Items that teach things

Mounts, minions, emotes, hairstyles, orchestrion rolls, facewear, barding, fashion accessories and Triple Triad cards
are all items whose use teaches something. What an item does is its **ItemAction** (Item sheet `ItemAction`, then
ItemAction's `Type` and `Data`). `resources/scripts/items/Items.lua` (`dispatchItem`) decides by Type.

## What each Type teaches

The types are the ones the client's own "already learned" check knows (UIState::IsItemActionUnlocked, `0xC49990`,
whose switch is at `0x868890`), with the ID where the client reads it:

| ItemAction Type | Teaches | ID from | Server keeps it in |
|---|---|---|---|
| 853 | Minion | Data[0] | `unlock.minions` |
| 1013 | Barding (BuddyEquip) | Data[0] | `companion.unlocked_equip` |
| 1322 | Mount | Data[0] (stored by the Mount's `Order`) | `unlock.mounts` |
| 2633, 43141 | An **unlock link**: emotes, hairstyles, and many others | Data[0] | `unlock.unlocks` |
| 3357 | Triple Triad card | the item's AdditionalData | `unlock.triple_triad_cards` |
| 20086 | Fashion accessory (Ornament) | Data[0] (stored by the Ornament's `Order`, since 2026-12-28) | `unlock.ornaments` |
| 25183 | Orchestrion roll | the item's AdditionalData | `unlock.orchestrion_rolls` |
| 37312 | Facewear (a Glasses row; its `Style` is what's unlocked) | the item's AdditionalData | `unlock.glasses_styles` |
| 50454 | A Beastmaster's beast (an XBMPet row) | Data[0] | `unlock.beasts` (row N is bit N - 1) |
| 2136 | Secret recipe book (a SecretRecipeBook row) | Data[0] | `unlock.secret_recipe_books` |
| 29459 | Framer's kit | the item's AdditionalData | `unlock.framers_kits` |
| 18083 | An achievement (the Ishgardian Restoration's writs, contests' certifications; by their descriptions, no retail use) | Data[0] | `unlock.achievements` |
| 4107 | Folklore tome (a GatheringSubCategory row) | Data[0] | not kept yet ([Known Issues](known-issues.md#items)) |

## Items newer than the last action

An item's use reaches `execute_action` with the item's ID as the request's action, and that looked the ID up in
the Action sheet for its combo (`GameData::get_combo_action`, an `unwrap`). Older items' IDs happen to be actions'
too; an item past the sheet's last action (the 7.5x event's: the Keybound Coffer 52450, an emote's item 52291) has
no row, and **every use took the world's tick down** ("The world server panicked handling the tick", `gamedata.rs`),
leaving the cast bar and nothing after it (Bob, 2026-11-15: the coffer "completely non-functional", the emote not
learned). The lookups return nothing for a missing row now, and the combo is asked only for actions. Retail's use of
52291 (ItemAction 2633): ActorControlSelf 41 `[641, 1]`, the slot emptied, the InventoryTransaction and
ActorControlSelf 946 with the item.

## Using one

An item's use is an ActionRequest of type Item whose last number is where it was used from (the bags' page in the low
half, the slot in the high), and a high-quality one's ID is 1,000,000 more. What retail does then, from every item used in
Bob's and Connor's Chronofoil captures (2026-06-18 to 2026-12-27), and since 2026-12-28 this server:

1. **Its recast**, where it has one: ActorControlSelf 17 `[group, action, hundredths of a second]`. The action is its
   ItemAction's own, the group that Action row's CooldownGroup less 1, the time the Item row's Cooldowns, a tenth shorter
   for a high-quality one: a HQ Cordial's `[68, 1055, 21600]`, the Eternity Ring's `[60, 2894, 180000]`, a Sustaining
   Potion's `[59, 8667, 1500]`, confetti's `[58, 944, 600]` (`GameData::item_recast`). The server doesn't refuse an early
   use itself.
2. **The item gone, before its effect**, when the effect is all there is to it (food, potions, a Cordial, confetti,
   Gysahl Greens): the slot, an InventoryTransaction (Update with what's left, Discard with 1 for the last) and its finish
   (the first item operation + 126), all ahead of the ActionEffect. `items/Items.lua` says which with
   `player:use_up_item()`; `ZoneConnection::use_up_with_effect` takes it from the slot it was used from. **Until
   2026-12-28 only the greens were used up**: food, potions, ethers, elixirs, antidotes and fireworks lasted for ever.
3. **The ActionEffect.**
4. **What it brings about, later**, for the rest: a lesson or an MGP Voucher 0.62 s after the effect, an aetheryte
   ticket 1.07 s, a coffer 1.65 s. These wait on the connection (`zone_connection/item_use.rs`: `ItemUse`, `use_item`, and
   the main loop's `finish_item_uses`), and use the item up themselves.

**A lesson** (`learn_from_item`): what tells the client of it (ToggleMountUnlock, ToggleUnlock, ToggleMinionUnlock…), a
card's log line (4744 with the card), the slot, the InventoryTransaction and its finish, then for an unlock link
ActorControlSelf **946** `[item]`, for an accessory the log line 5701 with its Ornament row. The finish names what it was,
as far from the first item operation in every version since June: a card + 94, a roll + 114, a framer's kit + 176,
facewear + 186, a Beastmaster's gourd + 208, a ticket + 127, all others + 126. If it's known already nothing happens and
the item is kept.

* **Fashion accessories** go by the Ornament sheet's **Order**, as mounts do: retail's ActorControlSelf 938 had 34 for row
  36, 52 for 55 and 15 for 16, and the client reads PlayerSetup's mask so. The server used the row, so an item taught
  another accessory. Using the item again teaches the right one.
* **A secret recipe book**: ActorControlSelf **337** `[byte, bit]` of the 14-byte mask (`[9, 16]` for row 76) and
  EventLogMessage 1228 `[class, how many recipes it has]` (`[12, 49]`: Master Leatherworker VIII's 49), counted from the
  Recipe sheet.
* **A framer's kit**: ActorControlSelf **942** `[kit, 1, item]`. The kit is the item's AdditionalData and its bit in
  PlayerSetup's 44-byte mask: Bob's next logins after three kits (119 to 121) had just those bits.

**A Cordial** (1055): the GP in Data[0] (DataHQ[0] for a high-quality one), shown by the ActionEffect's kind **13**. Any
item's high-quality copy takes its numbers from the ItemAction's DataHQ now: a HQ Potion heals 40 % up to 200, not 32 % up
to 160. Elixirs heal their share of the maximum up to their cap (they gave the cap, and 6 or 8 MP).

**An MGP Voucher** (3800): its slot, the MGP's, then ActorControlSelf 527 `[4765, 0, MGP]`.

From the sheets and descriptions only, no retail use: **Phoenix Down** (43336, a revive as Raise's), the **status
potions** (841: the status and seconds their descriptions give, up to the level they name; the Poison only shows),
**Company Seal Vouchers** (41120) and certifications (18083).

Item acknowledgements (InventoryActionAck): **6** for what the server does itself (context -1), **7** for the client's own
operation: 4,005 of 4,005 and 1,069 of 1,069. Quests' seals, an event's items, a duty's coffer, achievements' items and
materia went out with 7 until 2026-12-28 (`send_inventory_ack`).

Tests: `item_use.rs` (`what_the_script_uses_up`, `the_script_s_lessons`, `a_lesson_s_transaction_ends_with_its_own_operation`,
…), `retail_s_item_recasts`, `an_item_is_used_up_where_it_was_used`, `learned_from_items_as_retail`,
`the_server_s_own_acks_are_retail_s`.

## Fashion accessories

Taking one out (an ActionRequest of type Ornament): the ActionEffect named action **20061**, lock 0.1, with effect kinds 61
and 27, and **0.62 s later** the condition UsingFashionAccessory (64) and ActorControl 940 `[Ornament row, 0]` from the
player, eight of eight. Putting it away is client trigger **109** or **110**: the condition cleared and 940 `[0, 0]` or
`[0, 1]`. It comes along from zone to zone and stays through a ride; a duty hides it, condition and all, and it's back
after. The server showed it at once without the condition, and never put it away (`action.rs`'s `ornament_arrives`,
`zone_connection/movement.rs`).

## Beasts

(Playing with them: [Beastmaster](beastmaster.md).)

A Beastmaster's beasts are the XBMPet sheet's rows from 1 (its first column is the Pet row: the Cu Sith is row 1, Pet
47). The server keeps them in `unlock.beasts` and tells the client with the packet `Beasts` (704 on 2026.11.25, 16
bytes: bit N is row N + 1). From Bob's Chronofoil capture 811cb228 (2026-12-26):

* Strangers in the Wood (5490) unlocking the class sent it empty, after SetLevel and PlayerStats
  (`unlock_quest_classjob`).
* The Cu Sith Gourd (49805, ItemAction type 50454, Data `[1, …]`), a 2 s cast: 0.62 s after its ActionEffect,
  **ActorControl 1547** `[0xE0000000, 47, 1]` from the player (another player's was seen in capture ea704111, so it goes
  to everyone around), the gourd's slot emptied, and the InventoryTransaction. 0.03 s later the client sent
  **client trigger 2421** with nothing in it, and got `Beasts` with the first bit set.

**A character made before `beasts` was added learned nothing** (Bob's mark of 2026-12-29: "entry NO 1 should have been filled with
the Cu Sith"): the column began as `[]`, a mask with no room in it, so the gourd was used up, the client told, and the list that
followed empty; asking whether they had a beast, as a capture does, would have panicked. Every mask read from the database now has
its size (`bitmask.rs`; the recipe books, framer's kits, Battlehorns and achievements were the same). The migration
`update-2026-12-29-2_gourds` gives the Cu Sith to who used a gourd up: 5490 done, no beasts, no gourd in the bags. Tests
`a_mask_saved_before_it_had_a_size_has_it`, `the_gourds_that_taught_nothing`.

`learn_from_item`'s kind "beast" does this (`learn_beast`, `send_beasts` in `zone_connection/unlock.rs`). Tests:
`the_beast_list`, `the_script_s_lessons`, `the_beasts_as_retail_sent_them`, `read_request_beasts`.

## Casting an item

An item is cast through its ItemAction's own action: ItemAction `Type` is an Action row, whose Cast100ms is the cast
and whose ID the cast bar (ActorCast's spell ID) shows (`server/action.rs`). Retail's Vesper Bay Aetheryte Ticket (item
30362, ItemAction type 9994) cast 9994 for 5 s, then its ActionEffect named the item with animation 9994 (Bob's
Chronofoil capture b8432613, five uses). The server used to look the item's own ID up as an Action row, which is some
unrelated action's.

## Aetheryte tickets

ItemAction type **9994** (`items/TeleportTicket.lua`): after the cast, one ticket is used up (its slot sent again) and the
player teleports (`player:teleport_by_ticket(item, territory, pop range)`): PrepareZoning with warp type **6**
(`WarpType::Ticket`, hidden and faded as a teleport, flags 0x0A), into the territory at the pop range, and the
landing's ZoneIn carries a teleport's 110. Where each ticket goes is retail's landing, by item: the Vesper Bay ticket
went to Western Thanalan (140), pop range 8366917 (ZoneInit's, just outside Vesper Bay's gates) all five times. Other
tickets say in chat that where they go isn't known. The ticket goes and the zoning starts 1.07 s after the effect, with
an InventoryTransaction, as in all 85 of retail's uses.

## Coffers

673 items open into others: ItemAction 388 and 2462 (action **4647**: gear coffers, attire coffers, ward potions, gift
boxes) and 1085 (action **29153**: sets of arms, attire and accessories). What each holds isn't in the client's data (its
AdditionalData links to no sheet), so it's a table, **`resources/data/coffers.json`**, read by
`servers/world/src/coffers.rs`; `items/Coffer.lua` only hands the item over (`player:open_coffer(item)`). Bob asked for
"every coffer period" on 2026-12-05; until 2026-12-28 there were 20, and the job quests' (the Samurai's 20620 among them)
said "What coffer 20620 holds isn't known yet".

**Where it's from.** LuminaSupplemental.Excel's `ItemSupplement.csv` (Critical-Impact, GPLv3) and ffxiv-teamcraft's
`loot-sources.json` (MIT): facts of what comes out of what, kept as item IDs. Read against each other (208 of the 4647s
agree; the rest are weapons added for later jobs, belts that are gone, and some in one only), against the Item sheet (one
piece a slot for each class, the item level in the coffer's own name), and against the 36 kinds opened in the captures,
every one of which gave what the table has. It matched every entry of the old one, made from the wiki. By the
description, a coffer is one of:

| Kind | How many | Gives |
|---|---|---|
| `by_class` ("determined by" the class) | 374 | every piece the current class or job can wear (its ClassJobCategory): a gladiator the sword and the shield; a conjurer the wand and the shield conjurers can hold (retail's 31332, 31335, 31336) |
| `everything` | 292 | all of it, to whoever opens it |
| `one_of` | 7 | one thing by its weight, how often it came in LuminaSupplemental's count (the Keybound Coffer 52450, whose 41708 comes in threes; the Wrapped Gifts and the like) |

`high_quality` is the coffers whose pieces are HQ: the level 71 to 100 dungeon gear's, three runs of IDs (26824 to 26878,
35666 to 35715, 43476 to 43525). Retail's 26868 and 26872, both of the first, were; the rest are taken to be alike.

**How it goes** (`open_coffer` in `zone_connection/item_use.rs`): the cast (the Item sheet's CastTimeSeconds, 2.0 s), the
ActionEffect half a second before the bar's end, and **1.65 s after that** ActorControlSelf 527 for each piece (`[1232, 0,
item]`; `[1233, 0, item, quantity]` for several; HQ as the ID plus 1,000,000), the coffer's slot, then for each the ack
(-1, 6), its slot and, for gear only, LogMessage **789** (into the bags) or **788** (into the armoury chest; this server
puts it in the bags).

**When it can't be opened** it's kept, with a log line at the same moment: **1951** `[coffer]`, nothing in it is the class's
(capture df31880a: a samurai and a red mage with 31701 and 31696); **1950** `[coffer, piece]`, a unique piece they have
already (216f28eb: Paladin's Ancient Arms, six tries); 1952 `[coffer]` in a duty, by that line's own words (no retail
try). With no room for all of it, the server's own notice.

Not known: 22357 (nobody lists it; it says so in chat).

## Selling to NPCs, wear and repair

* **Sell price** (`ItemRow::sell_price`): PriceLow, and for materia (ItemUICategory 58) a tenth more rounded up in
  integers (PriceLow 90 sells for 99): exact for all 53 sales in Bob's Chronofoil captures. HQ wasn't seen.
* **Wear:** dying takes 600 (2 %) off the condition of everything the player wears (not the soul crystal), as retail
  right after the death (374 items in the captures). Syntheses, gathers and completed content wear and bond gear too:
  [Spiritbond, Condition and Materia Extraction](spiritbond.md).
* **Repair** ([Mender](mender.md); self-repair in [Spiritbond](spiritbond.md)): retail's NPC repair costs `ceil(ItemRepairPrice[equip level] × (30000 − condition) / 30000)`
  per item (7 of 7 repairs exact): client trigger 1602 repairs what's worn, 1601 an armoury page; answered with each
  slot, ActorControlSelf 517 (LogMessage 1388, the number of items), the gil, then the transactions.

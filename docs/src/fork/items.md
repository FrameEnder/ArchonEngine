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
| 20086 | Fashion accessory (Ornament) | Data[0] | `unlock.ornaments` |
| 25183 | Orchestrion roll | the item's AdditionalData | `unlock.orchestrion_rolls` |
| 37312 | Facewear (a Glasses row; its `Style` is what's unlocked) | the item's AdditionalData | `unlock.glasses_styles` |
| 50454 | A Beastmaster's beast (an XBMPet row) | Data[0] | `unlock.beasts` (row N is bit N - 1) |
| 2136, 4107 | Secret recipe book, folklore tome | Data[0] | not kept yet |

## Items newer than the last action

An item's use reaches `execute_action` with the item's ID as the request's action, and that looked the ID up in
the Action sheet for its combo (`GameData::get_combo_action`, an `unwrap`). Older items' IDs happen to be actions'
too; an item past the sheet's last action (the 7.5x event's: the Keybound Coffer 52450, an emote's item 52291) has
no row, and **every use took the world's tick down** ("The world server panicked handling the tick", `gamedata.rs`),
leaving the cast bar and nothing after it (Bob, 2026-11-15: the coffer "completely non-functional", the emote not
learned). The lookups return nothing for a missing row now, and the combo is asked only for actions. Retail's use of
52291 (ItemAction 2633): ActorControlSelf 41 `[641, 1]`, the slot emptied, the InventoryTransaction and
ActorControlSelf 946 with the item.

Coffers that hold one thing out of many (the Keybound Coffer) are in `items/Coffer.lua`'s `LOOT_COFFERS`: rows of
item, quantity, high quality and how often it came (`player:open_loot_coffer`, [Events](events.md)).

## Using one

`Items.lua` calls `player:learn_from_item(kind, id, item_id)` (LuaTask::LearnFromItem); the connection
(`zone_connection/unlock.rs`, `learn_from_item`) checks it isn't known already, unlocks it with the same actor control
the GM commands use (ToggleMountUnlock, ToggleUnlock, ToggleMinionUnlock…), and **uses up one of the item** from the
bags (`Inventory::use_up_one`), as retail does. If it's already known nothing happens and the item is kept.

Before this, only minions and orchestrion rolls were handled, by toggling (using the item again un-learned it) and
without using the item up; mounts, unlock links, cards, accessories, barding and facewear did nothing.

## Beasts

A Beastmaster's beasts are the XBMPet sheet's rows from 1 (its first column is the Pet row: the Cu Sith is row 1, Pet
47). The server keeps them in `unlock.beasts` and tells the client with the packet `Beasts` (704 on 2026.11.25, 16
bytes: bit N is row N + 1). From Bob's Chronofoil capture 811cb228 (2026-12-26):

* Strangers in the Wood (5490) unlocking the class sent it empty, after SetLevel and PlayerStats
  (`unlock_quest_classjob`).
* The Cu Sith Gourd (49805, ItemAction type 50454, Data `[1, …]`), a 2 s cast: 0.62 s after its ActionEffect,
  **ActorControl 1547** `[0xE0000000, 47, 1]` from the player (another player's was seen in capture ea704111, so it goes
  to everyone around), the gourd's slot emptied, and the InventoryTransaction. 0.03 s later the client sent
  **client trigger 2421** with nothing in it, and got `Beasts` with the first bit set.

`learn_from_item`'s kind "beast" does this (`learn_beast`, `send_beasts` in `zone_connection/unlock.rs`), straight after
the effect as every item that teaches here, and without the InventoryTransaction. Tests: `the_beast_list`,
`a_gourd_teaches_its_beast`, `the_beasts_as_retail_sent_them`, `read_request_beasts`.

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
tickets say in chat that where they go isn't known. Retail also sent an InventoryTransaction for the ticket; Kawari
sends the slot only.

## Gear coffers

**A job quest's attire coffer** holds the same for whoever opens it (`FIXED_COFFERS` in `items/Coffer.lua`;
`player:open_coffer`'s third argument, since 2026-11-18). The Cleric's Attire Coffer (20648, Heart of the Forest's
reward): Connor's Chronofoil capture e834e436 has a White Mage open it, action 4647 as every gear coffer's, and
1.65 s after its ActionEffect five ActorControlSelf 527 `[1232, 0, item]`, the coffer's slot emptied, and items
6074 to 6078 into the Armoury Chest's head, body, hands, legs and feet (containers 3201, 3202, 3203, 3205, 3206),
each with LogMessage 788 (the Level 18 Weapon Coffer's pieces came with 789: not looked into, 789 is sent). The
script had no entry for it, so Bob's gave nothing (2026-11-18). The Beast Herder's coffer (52649, from Strangers in the
Wood: 50727 to 50731) and the True Blue Attire's (24587, from Out of the Blue: 24582 to 24586) went the same in Bob's
capture 811cb228 (2026-12-26), 1.65 s after the effect, each piece with 789. The other jobs' coffers aren't in a
capture.
Test `an_attire_coffer_gives_its_set_to_whoever_opens_it`.

Every gear coffer (the "Level N Weapon Coffer"s, the raid and tome coffers, also the ward potions) has ItemAction
**388**, whose action is **4647** (ItemAction 2462 has it too); `items/Items.lua` sends action 4647 to
`items/Coffer.lua`. What a coffer holds isn't in the client: its AdditionalData (1000238 for the Level 18 Weapon
Coffer, 1000239… for the next ones) links to no sheet, so the contents are a table in the script, by coffer: sets of
item IDs, one per class, the first piece deciding (its ClassJobCategory includes the current class or job: a
paladin gets the gladiator's set), a gladiator's sword coming with its shield. `player:open_coffer(coffer, sets)`
(`ZoneConnection::open_coffer`) uses the coffer up and gives the set in retail's order (Bob's Chronofoil capture
c99fe374 of 2026-10-28, Dags, a gladiator, opening the Level 18 Weapon Coffer: the Carnage Sword and the Iron Lantern
Shield, the gladiator's set the script has): ActorControlSelf **527** (1232, 0, the item) for each piece, then the
coffer's slot emptied, then for each piece the ack (0xFFFFFFFF, 6), its slot and LogMessage 789 (the "obtained"
pop-up); retail sent no log line of its own (no EventLogMessage 750). Before all that, retail's coffer cast: ActorCast
(spell 4647, type Item, the coffer as the action, 2.0 s) and the Casting condition, its ActionEffect half a second
before the bar's end, and the pieces 1.65 s after that (1.1 s after the bar). Kawari cast nothing, since the bar came
from action 4647's own cast time (none), and gave the pieces at once (Bob's bundle 20261110-091329, "coffer gave item
before progress bar completed"): since 2026-11-10 an item casts for the Item sheet's CastTimeSeconds when it has any
(`GameData::item_cast_time_ms`, `server/action.rs`), the action's otherwise, and the pieces come as the bar ends. It does nothing, keeping the coffer, in
instanced content (the item's description says it can't be opened there), when the class has no set, or when the
bags can't hold the set. A coffer not in the table says so in chat.

A second opening on retail (Bob's Chronofoil capture abdc2c14 of 2026-12-05: a White Mage, the Level 50 Weapon Coffer
(IL 70), 31691): the cast, the ActionEffect 1.48 s on, and 1.64 s after it ActorControlSelf 527 `[1232, 0, 2048]`, the
coffer's slot emptied, the ack, the staff's slot (item 2048, the table's conjurer's) and ActorControlSelf 517
`[789, 2048]`: the same packets and times as the first, and the wiki's contents for that class.

Filled in, from the FFXIV Console Games Wiki's pages (every "Level N Weapon Coffer" since 2026-10-30; until then
only the Level 18 and 24 ones were, and the Level 21 one said in chat that its contents weren't known: Bob's bundle
20261030-201929). Each wiki name matched exactly one item in the Item sheet, of the class its place in the list says. The
level 50 coffers have the scholar's book apart from the arcanist's and summoner's (ClassJobCategory ACN SMN, then SCH):

| Coffer | Item | From | Sets |
|---|---|---|---|
| Level 18 Weapon Coffer | 31329 | Life, Materia and Everything | 1611 + 2241 (GLA), 1758, 1827, 1688, 8662, 1897, 2111, 2149, 2002 |
| Level 21 Weapon Coffer | 31330 | Microbrewing | 1614 + 2242 (GLA), 1764, 1833, 1694, 8663, 1899, 2116, 2151, 2010 |
| Level 24 Weapon Coffer | 31331 | Meeting with the Resistance | 1625 + 2246 (GLA), 1766, 1836, 1697, 9193, 1905, 2118, 2156, 2011 |
| Level 28 Weapon Coffer | 31332 | Skeletons in Her Closet | 1627 + 2250 (GLA), 1769, 1838, 1699, 8664, 1908, 2069, 2160, 1967 |
| Level 34 Weapon Coffer | 31333 | You Can't Take It with You | 1637 + 2260 (GLA), 1778, 1847, 1708, 8665, 1917, 2123, 2166, 2023 |
| Level 36 Weapon Coffer | 31334 | Road to Redemption | 1639 + 2262 (GLA), 1781, 1850, 1711, 8666, 1920, 2078, 2169, 2026 |
| Level 40 Weapon Coffer | 31335 | By the Lights of Ishgard | 1650 + 2270 (GLA), 1786, 1855, 1716, 9209, 1925, 2083, 2174, 1974 |
| Level 45 Weapon Coffer | 31336 | Fool Me Twice | 1659 + 2287 (GLA), 1796, 1867, 1728, 8667, 1937, 2094, 2185, 1981 |
| Level 49 Weapon Coffer | 31337 | A Hero in Need | 1663 + 2296 (GLA), 1803, 1872, 1733, 8668, 1942, 2133, 2189, 2044 |
| Level 50 Weapon Coffer (IL 70) | 31691 | It's Possibly a Primal | 1666 + 2302 (GLA), 1806, 1875, 1736, 9225, 1945, 2136, 2193 (ACN SMN), 2048, 2194 (SCH) |
| Level 50 Weapon Coffer (IL 90) | 31696 | When Yugiri Met the Fraternity | 1679 + 2311 (GLA), 1818, 1888, 1748, 9241, 1957, 2141, 2217 (ACN SMN), 2054, 2218 (SCH) |
| Level 50 Weapon Coffer (IL 110) | 31701 | The Reason Roaille | 7351 + 7350 (GLA), 7353, 7354, 7352, 9247, 7355, 7357, 7358 (ACN SMN), 7356, 7359 (SCH) |
| Mogpon Coffer (IL 75) | 36138 | Thornmarch (Hard)'s coffer | 1672 (GLA, no shield), 1812, 10446 (DRK), 1881, 1742, 20368 (SAM), 9229, 1951, 10508 (MCH), 2137, 2207, 20369 (RDM), 14890 (CNJ: the two-handed one, not the wand 1992), 2208 (SCH), 10570 (AST) |

The order in each row is the script's: GLA, MRD, LNC, PGL, ROG, ARC, THM, ACN, CNJ (and SCH). The jobs that came
later (DRK, MCH, AST and on) have nothing in them, as the wiki lists them, so the coffer says so and stays.

## Selling to NPCs, wear and repair

* **Sell price** (`ItemRow::sell_price`): PriceLow, and for materia (ItemUICategory 58) a tenth more rounded up in
  integers (PriceLow 90 sells for 99): exact for all 53 sales in Bob's Chronofoil captures. HQ wasn't seen.
* **Wear:** dying takes 600 (2 %) off the condition of everything the player wears (not the soul crystal), as retail
  right after the death (374 items in the captures). Syntheses, gathers and completed content wear and bond gear too:
  [Spiritbond, Condition and Materia Extraction](spiritbond.md).
* **Repair** ([Mender](mender.md); self-repair in [Spiritbond](spiritbond.md)): retail's NPC repair costs `ceil(ItemRepairPrice[equip level] × (30000 − condition) / 30000)`
  per item (7 of 7 repairs exact): client trigger 1602 repairs what's worn, 1601 an armoury page; answered with each
  slot, ActorControlSelf 517 (LogMessage 1388, the number of items), the gil, then the transactions.

# Fork opcodes

Opcodes change with every game patch. Upstream keeps theirs in `resources/data/opcodes.yml`; the fork keeps the ones
it found itself in **`resources/data/fork_opcodes.yml`**, so upstream's patch updates merge without conflicts. See also
upstream's [Updating](../updating.md) page (its Opcodes page was folded away in its documentation of 2026-11).

## How it works

* **Build** (`core` build script): fork entries are merged into the same generated enums
  (`ClientZoneIpcType`, `ServerZoneIpcType`…). Each entry has `name`, `comment`, `size` (data only), `opcode`,
  `found_on` (game version), `how_to_find`, and optional `find` rules.
* An entry whose `found_on` isn't `SUPPORTED_GAME_VERSION` (`constants.yml`) or that has no opcode is **outstanding**:
  the build warns and gives it a placeholder opcode the game never uses, so it can't be mistaken for another packet.
* If upstream adds the same name, upstream's wins and the build says the fork entry can go.
* **Startup scan** (`servers/world/src/fork_opcodes.rs`, `exe_scan`): when `ffxivgame.ver` matches the supported
  version, the server reads `ffxiv_dx11.exe` from the game folder and runs each entry's finders:
  * `immediate`: search a byte `pattern` (`??` = any byte); the opcode is the `width`-byte number at `offset`. With
    `with: <name>`, only matches inside a function that also writes that packet's known opcode count.
  * `handler`: the pattern is in the client's handler for the packet; the opcode is the dispatcher case that leads
    there. Packets that share one handler (several sizes of one packet) can only be *confirmed* this way.
  * An outstanding opcode that's found is used immediately and the log says what to save in the YAML. A known one is
    checked, so a finder that stops working is noticed before the opcode is needed. A result that is already another
    packet's opcode is refused.
* **Remapping** (`packet::remap`): the enums keep the placeholder; incoming packets with the real opcode are read as
  the fork packet, outgoing ones are sent with the real opcode (also used for the scrambler keys).
* In game, `!forkopcodes` lists them; when an unknown client packet has an outstanding entry's size, the log says which
  it probably is.

Since upstream's 7.58h1 (2026.11.25, merged on `upstream-sync` on 2026-12-02) every entry is found on 2026.11.25 (see
[Finding them on 7.58h1](#finding-them-on-758h1) below); 7.58's are under "Earlier" in the table, and saved for
reading Bob's 7.58 captures (`questkit chronofoil --save-opcodes`, `data/chronofoil_opcodes.json`). Before that, on
7.58 (2026.11.03, merged on 2026-11-11), every entry was found on 2026.11.03
([Finding them on 7.58](#finding-them-on-758)); and before that, on 7.57h1 (2026.10.16, merged on `upstream-7.57h1`, in `master` since 2026-10-21), every entry was found on
2026.10.16 ([Finding them on 7.57h1](#finding-them-on-757h1)). 42 of the 51 have finders (2026-10-30; 38 of 47 on 2026-10-29, 35 of 39 on 2026-10-26, 14 before 2026-10-25), so the startup scan checks them on each start and re-finds them
after the next patch, and every one is in the shipped fingerprints. The four without can't have one: their code is
the same as other packets' (RequestPlayerRetainerInfo, a request without arguments; GatheringPointPhase; the two
ItemMarketBoards, which share a handler); after a patch only the fingerprints find them (the ItemMarketBoards as a
pair of candidates). Of the five added since, EventResume16 and LotteryDailyBoard can't have one either (`suggest-finders`
finds their code isn't unique); EventYieldText16, EventYieldText24 and CompanionName have none yet, though `suggest-finders`
writes one for each on 2026.10.16. The chocobo porters' three (2026-10-30) have theirs, written by `suggest-finders`;
ChocoboTaxiStart's handler reads three u32s (0, 4, 8), so its last 8 bytes aren't all padding, though retail's third
u32 was 0 in all nine rides.

## Current entries (game 2026.11.25, patch 7.58h1)

| Name | Direction | Opcode | Earlier | Size | What it is |
|---|---|---|---|---|---|
| EventYieldText16 | client → server | 884 | 945 (10.16), 947 (11.03) | 16 | An event's text answer of up to 9 bytes: the handler, scene, yield ID, then the text from byte 7 (a chocobo's name; Bob's Chronofoil capture 0845b9a2). See [Grand Companies](grand-company.md#my-little-chocobo). |
| EventYieldText24 | client → server | 386 | 137 (10.16), 776 (11.03) | 24 | The same for 10 to 17 bytes (capture bab8c255). |
| CompanionName | server → client | 111 | 157 (10.16), 768 (11.03) | 40 | The chocobo's name as the server took it (0, then the name), right before the text answer's EventResume (both captures). |
| EventResume16 | server → client | 244 | 529 (10.16), 165 (11.03) | 72 | Resumes a scene with 9 to 16 parameters: Out on a Limb's and The Finer Miner's swings (Bob's Chronofoil capture deaf7e28). See [The Gold Saucer](gold-saucer.md#arcade-machines). |
| LotteryDailyBoard | server → client | 379 | 326 (10.16), 305 (11.03) | 136 | A Mini Cactpot ticket just bought: the day, the cell showing, the payouts (deaf7e28). See [The Gold Saucer](gold-saucer.md#the-mini-cactpot). |
| RideShootingScore | client → server | 488 | 796 (10.16), 310 (11.03) | 16 | Air Force One's score as the ride ends: 6, the score, 0-5, the silvers, bronzes and ruby bombs hit; sent again and again until leaving (Bob's Chronofoil captures deaf7e28 and 2c98f9e8). Finder. See [The Gold Saucer](gold-saucer.md#air-force-one). |
| RideShootingEnd | server → client | 781 | 318 (10.16), 138 (11.03) | 40 | Sent as Air Force One ends, before its result: the same 40 bytes both times, meaning unknown (the same captures). Finder. |
| ForcedMoveTowards | server → client | 433 | 132 (10.16), 304 (11.03) | 8 | Walks the player towards an actor whatever they do (a Seduced status): the speed (a byte, the client keeps it as a float), then the actor; until ForcedMoveEnd. Retail's `[4, the boss]` to each player Lady Amandine's Beguiling Mist hit (Bob's Chronofoil captures of Haukke Manor, 2026-11-02 and -03). Its handler (0xB4E260 on 10.16) sets the client's movement controller (0x631B80). Finder. See [Combat](combat.md). |
| ForcedMoveEnd | server → client | 280 | 166 (10.16), 835 (11.03) | 8 | Ends ForcedMoveTowards (8 bytes of 0, 3.0 s after it on retail); its handler (0xB4E320) resets the movement controller and gives the player back their controls. Finder. |
| EventNotice2 | server → client | 440 | 386 (10.06), 834 (10.16), 633 (11.03) | 16 | A quest/event notice with 0–2 arguments: the progress pop-up. Finder (confirms only, see below); 10.16's from a retail capture; 11.03's 633 retail's too (Bob's Kawari Recorder export of 2026-11-12, 108 notices). 7.58h1's 440 is retail's (Bob's Chronofoil capture 94c18fec, 2026-12-02: 49 notices of 0 to 2 arguments); the fork's pick before it was 239, of the five (239, 440, 446, 576, 876). |
| EventNotice4 | server → client | 446 | 210 (10.06), 467 (10.16), 921 (11.03) | 24 | The same with 3–4 arguments. Finder (confirms only); 10.16's from a retail capture; 11.03's 921 retail's too (the same export, 10 notices of 3 arguments). 7.58h1's 446 is retail's (capture 94c18fec: 4 notices of 3 arguments); the pick before it was 440, retail's EventNotice2. |
| KeyboundGauge | server → client | 385 | 330 (10.16), 436 (11.03) | 24 | Keybound Brawler's bonus gauge: whether it's held, its value, the server's time in ms (Connor's Chronofoil captures of 7.57, 223 runs). 7.58's 436 by its place in the client's second dispatcher (below), 7.58h1's by the fingerprints recorded with it; no finder. See [Events](events.md#the-duty). |
| KeyboundSetup | server → client | 335 | 503 (10.16), 413 (11.03) | 48 | Keybound Brawler's set-up, the answer to the client's director trigger as it loads: the empty places, three constants, the run's number, the barrier's HP, the server's time (the same captures). The same way; no finder. |
| KeyboundOver | server → client | 980 | 820 (10.16), 243 (11.03) | 8 | Keybound Brawler's last packet to a player: 8 zero bytes after the way out's scene ends, before the zone change (the same captures, once a run). The same way; no finder. |
| KeyboundResult | server → client | 674 | 173 (10.16), 961 (11.03) | 240 | Keybound Brawler's result: what was won and the four players' places, scores and IDs (the same captures). The same way; no finder. |
| SetAdventurerPlatePortrait | client → server | 687 | 107 (10.06), 431 (10.16), 557 (11.03) | 56 | The client sets its adventurer plate's portrait. Finder: the sender writing the opcode and the 72-byte size. |
| UpdateAdventurerPlate | client → server | 502 | 795 (10.06), 350 (10.16), 448 (11.03) | 200 | The client saves its adventurer plate (CharaCardData). Finder: the sender writing the opcode, then the 216-byte size. See [Adventurer Plate](character-windows.md#adventurer-plate). |
| MarketBoardOpened | client → server | 400 | 156 (09.15), 683 (10.06), 319 (10.16), 839 (11.03) | 8 | The marketboard window opened; answered with an empty search result. Seen in Bob's 2026-10-20 bundle as the window opened. Finder. |
| RequestPlayerRetainerInfo | client → server | 271 | 580 (09.15), 818 (10.06), 348 (10.16), 650 (11.03) | 8 | Asks for the character's retainers as a retainer's sale list opens. See [Retainers](retainers.md). |
| RequestRetainerSaleHistory | client → server | 360 | 243 (09.15), 274 (10.06), 372 (10.16), 594 (11.03) | 8 | Asks for a retainer's sale history (their ID). Finder (written by `suggest-finders`; it reads 274 on 10.06). |
| SetRetainerAppearance | client → server | 869 | 670 (10.06), 463 (10.16), 652 (11.03) | 32 | The new retainer's voice and CustomizeData from the vocate's editor. Finder. |
| RetainerStateNotice | server → client | 702 | 897 (09.15), 144 (10.06), 987 (10.16), 571 (11.03) | 8 | Before every RetainerState and after a retainer's containers. Finder (written by `suggest-finders`; it reads 144 on 10.06). |
| RetainerState | server → client | 146 | 908 (09.15), 249 (10.06), 735 (10.16), 664 (11.03) | 56 | A retainer called (4), sent away (3) or hired (1). Finder (written by `suggest-finders`; it reads 249 on 10.06). |
| PlayerRetainerInfo | server → client | 739 | 599 (09.15), 712 (10.06), 715 (10.16), 539 (11.03) | 480 | The character's retainers for the marketboard. Finder (written by `suggest-finders`; it reads 712 on 10.06). |
| ItemMarketBoardInfo | server → client | 913 | 313 (09.15), 387 (10.06), 471 (10.16), 762 (11.03) | 32 | The asking price of an item a retainer has on the market. |
| ItemMarketBoardSummary | server → client | 152 | 442 (09.15), 303 (10.06), 290 (10.16), 636 (11.03) | 8 | How many items a retainer has on the market. |
| RetainerSaleHistory | server → client | 682 | 161 (09.15), 832 (10.06), 551 (10.16), 517 (11.03) | 1048 | A retainer's sale history. Finder (written by `suggest-finders`; it reads 832 on 10.06). |
| LootMessage | server → client | 773 | 351 (09.15), 190 (10.06), 154 (10.16), 618 (11.03) | 32 | Loot: kind 3 an item obtained directly (an enemy's drop), 9 gil, 0/1 need/greed rolls and winners. See [Combat](combat.md#defeating-enemies). Finder (written by `suggest-finders`; it reads 190 on 10.06). |
| LootRoll | client → server | 157 | 766 (10.16), 186 (11.03) | 16 | Need, Greed or Pass on a coffer's item: the coffer, the slot, 1/2/5. From Bob's Sastasha capture (2026-10-22). See [Coffers and Loot](loot.md). Finder (written by `suggest-finders`; it reads 231 on 10.06). |
| LootList | server → client | 896 | 272 (10.16), 372 (11.03) | 88 | An opened coffer's items and the time to roll. Same capture. Finder (written by `suggest-finders`; it reads 271 on 10.06). |
| LootItem | server → client | 257 | 975 (10.16), 298 (11.03) | 56 | One of a coffer's items: slot, unique, time left. Same capture. Finder (written by `suggest-finders`; it reads 334 on 10.06). |
| LootRollResult | server → client | 230 | 462 (10.16), 254 (11.03) | 16 | The answer to LootRoll: rolled (and the roll), passed or refused. Same capture. Finder (written by `suggest-finders`; it reads 285 on 10.06). |
| DutySupportContent | server → client | 794 | 701 (10.16), 203 (11.03) | 8 | The answer to ClientTrigger 2650 (a duty's entrance asking for its Duty Support window): the DawnContent, then 0. From Bob's capture of 2026-10-23 (Sastasha's entrance: 200, 0). See [Party NPCs](party-npcs.md#registering). Finder (written by `suggest-finders`; it reads 976 on 10.06). |
| GatheringPointPhases | server → client | 222 | 467 (06.18), 250 (09.01), 314 (09.15), 533 (10.06), 309 (10.16), 534 (11.03) | 160 | The gathering points' phase table, once at login: which position of each point the client shows. From Bob's captures (every login) and its handler in the 10.16 client. Finder: its handler. See [Gathering](gathering.md#where-the-points-are). |
| GatheringPointPhase | server → client | 595 | 845 (10.16), 922 (11.03) | 8 | One phase slot changes (slot, phase): a used-up point comes back at another position. From its handler in the 10.16 client and Bob's capture of 2026-10-24 (with ActorControlSelf 109 as a third point is used up). No finder (its handler's code is the same as two others'). See [Gathering](gathering.md#integrity-and-moving-on). |
| GatheringChainCount | server → client | 425 | 618 (10.16), 909 (11.03) | 8 | The gathering chain at a node (u32): after each gather from the second in a row, and 0 as the window closes. From Bob's capture of 2026-10-24. Finder: its handler. See [Gathering](gathering.md#at-the-node). |
| CraftingActionPreviews | server → client | 824 | 347 (10.16), 686 (11.03) | 424 | What each crafting action would do now (21 entries: action, efficiencies, progress, quality, state), before the Synthesis window opens and with every step. Same capture. Finder: its handler. See [Crafting](crafting.md#craftingactionpreviews). |
| RecordCraftingLog | server → client | 857 | 520 (10.16), 606 (11.03) | 8 | A recipe made for the first time: one byte of the completed recipes bitmask (u16 index, u8 new value). From Bob's capture of 2026-10-24 (recipe 3812: `[476, 0x08]`). Finder: its handler (2026-10-26). See [Crafting](crafting.md#the-crafting-log). |
| GlamourDresser | server → client | 374 | 436 (10.16), 642 (11.03) | 2408 | One page of the glamour dresser (page, 400 items, their stains), twice as it opens. From Bob's capture of 2026-10-24 (the Hourglass) and its dispatcher case in the 10.16 client (vtable entry 0x1348). Finder (written by `suggest-finders`; it reads 202 on 10.06). See [Glamour](glamour.md). |
| GlamourPlates | server → client | 492 | 400 (10.16), 346 (11.03) | 1440 | The 20 glamour plates. Same capture (vtable entry 0x1350). Finder (written by `suggest-finders`; it reads 649 on 10.06). |
| GlamourPlateUpdated | server → client | 923 | 621 (10.16), 265 (11.03) | 80 | One plate after it was saved. Same capture (vtable entry 0x1358). Finder (written by `suggest-finders`; it reads 868 on 10.06). |
| SaveGlamourPlate | client → server | 495 | 156 (10.16), 171 (11.03) | 248 | A glamour plate saved at the dresser. Same capture. Finder (written by `suggest-finders`; it reads 716 on 10.06). |
| EquipGearsetGlamour | client → server | 489 | 605 (10.16), 755 (11.03) | 128 | Equipping a gearset: EquipGearset's layout with the linked plate's number (from 1, 0 for none) at byte 60, then 56 bytes; the plain EquipGearset (upstream's) carries the plate at byte 60 too. From Bob's Chronofoil captures of 2026-10-24. Finder (written by `suggest-finders`; it reads 265 on 10.06). See [Glamour](glamour.md#applying-a-plate). |
| ArmoireContents | server → client | 770 | 772 (10.16), 860 (11.03) | 136 | The armoire's bitmask (ClientTrigger 423). Same capture (vtable entry 0xEB8). Finder (written by `suggest-finders`; it reads 681 on 10.06). |
| ArmoireInfo | server → client | 694 | 445 (10.16), 833 (11.03) | 504 | Sent with it (ClientTrigger 427); 1 and zeros, meaning unknown. Same capture (vtable entry 0xEC0). Finder (written by `suggest-finders`; it reads 948 on 10.06). |
| LootResult | server → client | 782 | 807 (10.16), 439 (11.03) | 16 | Who won a coffer's item, with what roll (0xE0000000 when everyone passed). Same capture. Finder (written by `suggest-finders`; it reads 521 on 10.06). |
| ActionRequestGroundTargeted | client → server | 607 | 891 (09.15), 846 (10.06), 492 (10.16), 623 (11.03) | 24 | A ground-targeted action (Asylum...): the action, its type, the sequence, the rotation, where on the ground. Not yet seen on Kawari; the layout is from Bob's captures. Handled as an action on oneself for now. Finder. |
| Achievements | server → client | 921 | 991 (10.06), 985 (10.16), 994 (11.03) | 552 | The completed achievements and the last five, the reply to client trigger 1001. Finder: its handler (HandleAchievementsPacket). See [Achievements](character-windows.md). |
| StartEmoteEvent | client → server | 943 | 401 (10.16), 713 (11.03) | 16 | An emote a quest listens for: who it was used on (an NPC, or the player's own actor in the quest's area), the quest's event, the emote; the server starts the quest's Emote event (every quest emote in Bob's Chronofoil captures; 744's on the player, capture 9df4ff01). See [Quests](quests.md#emotes-on-an-npc). Finder. |
| ChallengeLogCategory | server → client | 496 | 395 (11.03) | 80 | One category of the Challenge Log, the answer to client trigger 310: the category, then 76 bytes (zeros for a new character). From Bob's Chronofoil capture 7a4214b7 (2026-11-17, seven of them). No finder; fingerprinted (the dispatcher's case 395, handler at 0xB4CFE0 in 7.58; 496 on 7.58h1). See [Character windows](character-windows.md#the-challenge-log-serversworldsrczone_connectionchallenge_logrs). |
| NpcTradeTaken | server → client | 695 | 412 (11.03), 452 (10.16), 352 (10.06), 888 (9.15), 884 (6.18) | 56 | Sent as a quest takes what a trade handed over: 0, 18, 48 zero bytes (every trade of every capture; the older numbers from it alone, 2026-12-27.) No finder; fingerprinted (case 412, handler at 0xB4A600 in 7.58; 695 on 7.58h1). See [Quests](quests.md#npc-trades). |
| FateStatus | server → client | 308 | 538 (11.03, by the notes of 2026-11-15) | 16 | What a FATE stands at, answering ClientTrigger 812 and sent to those in it with each of its enemies' Defeated: the Fate row, its progress, how many enemies it is to defeat ([FATEs](fates.md)). From Bob's Chronofoil capture 76e7c0c8. No finder; fingerprinted (the dispatcher's case 308, handler at 0xB35290 on 7.58h1) |
| FateTakingPart | server → client | 303 | | 16 | Sent with the Defeated of the first enemy of a FATE a player defeats, ahead of that kill's FateStatus: the Fate row, then zeros ([FATEs](fates.md)). From Bob's Chronofoil capture 76e7c0c8 (twice, once a run). No finder; fingerprinted (the dispatcher's case 303, handler at 0xB351B0 on 7.58h1) |
| NpcRush | server → client | 749 | | 16 | An NPC rushes somewhere: the way it faces, how many seconds it takes, 2, and where to. 0.63 s after the action whose effect (kind 33) takes it to its target ([Combat](combat.md#what-an-npcs-action-does-to-its-user-and-whom-it-holds)); its ActorMove follows 0.1 s after that time. From Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 (2026-12-25, six). No finder; fingerprinted on 7.58h1. |
| Beasts | server → client | 704 | | 16 | The beasts a Beastmaster has, a bit each: bit N is the XBMPet sheet's row N + 1 ([Beasts](items.md#beasts)). From Bob's Chronofoil capture 811cb228 (2026-12-26, twice). No finder; fingerprinted (the dispatcher's case 704, handler at 0xB51080 on 7.58h1). |
| QuestEffectStart | server → client | 944 | | 8 | A quest's effect on the player begins: its QuestEffect row, 0 ([Quests](quests.md#a-quests-effect-on-the-player)). From Bob's Chronofoil captures 0b3334f2 and 1e72789c (2026-12-29). No finder; fingerprinted. |
| QuestEffectEnd | server → client | 918 | | 8 | And is over: the same. No finder; fingerprinted. |
| ActionTimelineSync | server → client | 455 | | 64 | Several actors play an animation each, together: ten actors (0xE0000000 for none), an ActionTimeline row for each, sent from the first. From Bob's Chronofoil capture a65853e2 (2026-12-31, seventeen). No finder; fingerprinted. |
| ChocoboTaxiStart | server → client | 786 | 538 (10.16), 424 (11.03) | 16 | A chocobo porter's ride begins: the ChocoboTaxi row, its Location, 8 bytes of 0 (Bob's Chronofoil captures cc62ad94, 1fac2416, 2528a32d: nine rides). See [Travel](travel.md#chocobo-porters). |
| ChocoboTaxiCheckpoint | client → server | 634 | 534 (10.16), 679 (11.03) | 8 | A point of the porter's route passed: the ChocoboTaxi row, the point's number (the same captures). |
| UpdateMapMarkers2 | server → client | 598 | 145 (10.06), 533 (7.57h1) | 32 | The quest givers' map markers when there are one or two: the count, two icons, two layout IDs, two event IDs, a byte each ([Quests](quests.md#map-markers)). Named by Bob's Chronofoil capture 1277d60a (2026-12-02: 52 between ActorControlSelf 511 and 512); its case calls UpdateMapMarkers4 to 32's handler (0xB35170), and the fingerprint matches it alone. No finder. |
| HuntingLog | server → client | 898 | 385 (10.16), 980 (11.03) | 64 | One Hunting Log: its rank and index, the rank's kill counts, the targets and entries done, the ranks not yet looked at; twelve at login, one after each kill that counts (Bob's Chronofoil captures). Finder: its handler. See [Hunting Log](hunting-log.md). |
| ChocoboTaxiArrived | client → server | 487 | 518 (10.16), 779 (11.03) | 8 | The route's end: the last point's number, then 0 (the same captures). |

The client picks the event return packet by result count (2, 4, 8, 16…); EventReturnHandler16's finder looks for its
16 case writing the opcode and the 88-byte size, and uses `with: EventReturnHandler2` because the yield sender has
identical code. All notice sizes share one handler, so their finder only confirms them; a recording said which size is
which. The `EventNotice` packet (`core`) was checked byte for byte against retail.

## Finding them on 7.58h1

From Bob's 2026.11.25 `ffxiv_dx11.exe` (built 2026-11-24; sent 2026-12-02) and his 2026.11.03 one, with
`kawari-opcodescan`, capstone and the steps of [After a game patch](#after-a-game-patch):

* **The finders** read 42 of the 59, and the fingerprints (recorded on 11.03) gave the same 42 numbers, every one,
  and 11 more exactly: RequestPlayerRetainerInfo 271, EventYieldText16 884, EventYieldText24 386,
  EventReturnHandler128 842, GatheringPointPhase 595, CompanionName 111, KeyboundGauge 385, KeyboundSetup 335,
  KeyboundOver 980, KeyboundResult 674, ChallengeLogCategory 496 and NpcTradeTaken 695. EventReturnHandler16 (846) is
  the finder's alone, as before.
* **The functions that build the returns and the yields** are the same code in both executables, 0x1170 further on,
  with only the numbers changed: 29 opcode writes in a row line up one to one (0xb32610 to 0xb32f50 on 11.03, 0xb33780
  to 0xb340c0 on 11.25). That confirms the returns (256 → 846 with the 88-byte size, 806 → 842 with 536) and the text
  yields (947 → 884, 776 → 386), and gives every yield's opcode by its size: 872 (2 results), 700, 120, 105 (16), 301
  (32), 362 (64), 625 (128), 902 (255).
* **ItemMarketBoardInfo and Summary**: the function that tells them apart by the opcode is compiled another way on
  11.25 (0xb51d92: `cmp ax, 152; je`, then `cmp ax, 913`, where 11.03's had `sub ecx, 636; je; cmp ecx, 0x7e`). The
  first compare's branch reads 8 bytes (Summary, **152**), the second's 32 (Info, **913**), as on 11.03. The
  fingerprints gave the pair.
* **The notices and the resumes** are one case each again: 239, 440, 446, 576, 876 (the finder and the fingerprints
  both give the five), and 244, 263, 379, 407, 421, 544, 815, 900, of which upstream's EventResume2, 4 and 8 are 263,
  407 and 421. The client handles every member the same, so each fork packet has a member of its own and works
  whichever it is. **The notices are retail's since 2026-12-02**: Bob's first 7.58h1 capture (94c18fec, a Paladin
  through Limsa Lominsa's side quests and the Arcanist's) has the 16-byte notices as 440 (49: 15 with no argument, 4
  with one, 30 with two) and the 24-byte ones as 446 (4, three arguments each), where the fork had picked 239 and 440;
  until then its 16-byte notices read as EventNotice4 of the wrong size. EventResume16 (244) and LotteryDailyBoard
  (379) are still picks: a capture with a Mini Cactpot ticket and an arcade machine's swing would say. The same
  capture has ten more of the fork's packets at these numbers and sizes: StartEmoteEvent 943, GatheringPointPhases
  222, GatheringChainCount 425, NpcTradeTaken 695, ArmoireContents 770, LootMessage 773, HuntingLog 898, Achievements
  921, and 980 (KeyboundOver's 8 zero bytes, the open world's packet too, 84 times); and no packet of upstream's at a
  size other than its own but CrossRealmListingsRequest2 (64 bytes, as the client writes it).
* **Five of upstream's client opcodes are wrong on 11.25, and one it doesn't know is found.** Every client opcode in
  the two files was looked up in the executable as the game writes it (`tools/opcodescan/client_writes.py`: the
  opcode, then the size with the 16-byte header next to it): each is written with its own size except four, whose
  number is written for another packet, and one that 11.03 wrote and 11.25 writes nowhere.
  They're corrected in `fork_opcodes.yml` (`corrects:`), each from the same function on both executables:

  | Packet | Upstream's | Is | Why |
  |---|---|---|---|
  | UpdatePositionHandlerInstance | 417 (an 8-byte packet's) | **466** | The function after UpdatePositionHandler's (0x62aa7d on 11.03, writing 938) writes 466 with the 56-byte size at 0x62c549. With 417 no movement inside a duty reaches the server. |
  | ApplyFieldMarkerPreset | 681 (an 8-byte packet's) | **439** | 0xc0eacd on 11.03 (739), 0xc0fba9 on 11.25. |
  | EventYieldHandler32 | 362 (the yield of 64 results) | **301** | The yields' function: 0xb32b12 (901), 0xb33c82. |
  | EventYieldHandler16 | 222 (a 32-byte packet's; their placeholder 1222 without its 1) | **105** | The same function: 0xb32ad0 (849), 0xb33c40. |
  | EventYieldHandler128 | 1239 (their placeholder) | **625** | The same function: 0xb32bf1 (760), 0xb33d61. |
  | CreateLocalLinkshellRequest | 734 (no zone packet's: passed to a helper at 0x84bb00 that frames with a 12-byte header, where 11.03 happened to have 946 too) | **285** | It is an event's text answer of up to 32 bytes ([a retainer's name](retainers.md), a linkshell's), the last of the 29 writes above: 0xb32f50 on 11.03 (946, 48 bytes), 0xb340c0 on 11.25. With 734 a retainer couldn't be named. The fingerprints don't find it on either version (they look for upstream's 40-byte size). |

  The fingerprints, which know nothing of upstream's 11.25 file, gave 466, 439 and 301 as well. Upstream's
  EditSearchInfo is right now (792), so 7.58's correction is gone. Upstream's UnkSocialEvent (706, its placeholder 1706
  without the 1 too) is written by nothing; left.
  With the five corrected, 113 of the 122 client packets are written with their size, three with a longer one than
  upstream's layout has (CreateLocalLinkshellRequest 48 for 40, CrossRealmListingsRequest1 80 for 56 and 2 64 for 40,
  each as on 11.03), and six aren't written that way: ReadyCheckResponse (402) and TranslateFurniture (452) are the
  same function on both executables (0x960f44 → 0x962124, 0x1a48bca → 0x1a49aaa), PingSync below,
  UpdateAdventurerPlate by fingerprint, and upstream's two placeholders. ZoneJump (193), SendChatMessage (539) and
  EquipGearset (344), written by rbp, line up the same way (0x86100d → 0x8626ad, 0x1cfc751 → 0x1cfd851, 0x87b1b9 →
  0x87c85f).
* **Upstream's other opcodes agree**: of its 196 server packets the fingerprints know, 185 are matched to upstream's
  number exactly and 11 are among candidates with it, none to another; of its client packets 86 exactly, 13 not found
  (built another way, as on every version, CreateLocalLinkshellRequest among them), and the three above. Its eight new housing names (EstateProfile…) aren't
  in 11.03's fingerprints; the layouts check covers them.
* **Both ways**: with the fingerprints recorded again on 11.25 (243 server, 122 client packets), 11.25 → 11.03 gives
  **0 wrong** as well (table under [Every opcode after a game update](#every-opcode-after-a-game-update)).
* **By how the client reads them** (`compare_layouts.py`): with these opcodes all 357 packets' handlers and builders
  read as far into each packet on 11.25 as on 11.03, but for the five that one side didn't know (the two yields
  corrected, upstream's SetFreeCompanyGreeting and RequestFreeCompanyShortMessage, new to it, and PingSync, which the
  tool doesn't find on 11.25: its builder writes 134, upstream's, at 0x1d04009, where 11.03's wrote 872 at
  0x1d030d6).
* **`clientlogic.py`** reads the same rules from 11.25 as from 11.03 (`client_rules.rs` unchanged). The item operations
  count from ItemOperation's opcode + 1 by themselves (615 now); the scrambler's tables are upstream's.

### Taken over by upstream (2026-12-16)

Upstream's update of 2026-12-07 to 2026-12-14 (merged on `upstream-sync` on 2026-12-16, [Upstream Merges](upstream.md))
has these itself now, at the fork's numbers for 2026.11.25, so their entries are gone from `fork_opcodes.yml` (the
build said each could go) and their rows from the table above:

| Fork's entry | Upstream's | 2026.11.25 |
|---|---|---|
| EventReturnHandler16 | the same name | 846 |
| EventReturnHandler128 | the same name | 842 |
| MarketBoardPurchaseHandler | BuyMarketBoardItem (the fork's fields) | 337 |
| MarketBoardPurchase | BoughtMarketBoardItem (the fork's fields) | 363 |
| the corrections of EventYieldHandler16, 32 and 128 | upstream has 105, 301 and 625 | |
| the size correction of EventScene255 | upstream has 1048 | |

Their finders went with the entries; the fingerprints still know EventReturnHandler16 and 128. Upstream also found
that its **EventYieldHandler4 was the return of four** (453): the yield of four is 700 and of eight 120, as the fork
read them from the executable's yield function on 2026-12-02 without seeing that 453 was misnamed (both packets are
24 bytes, so the size check passed). The fingerprint of the code writing 453 is named EventReturnHandler4 now.
UnkMarketBoardRequest1 and 2 are upstream's ReuqestMarketBoardItem (sic) and RequestMarketBoardOffers.


### Sizes upstream has wrong (`corrects_size`)

An entry with `corrects_size` (the size upstream has) and `size` (retail's) changes only the size of upstream's
packet, while upstream still has the wrong one (`core/build.rs`; questkit's table follows, and applies `corrects`
too since 2026-12-02: until then a corrected packet kept its old number's name when a capture was read). From Bob's
Chronofoil capture a6893e03 (2026-12-02): **EventScene255** is 1048 bytes, not 1052 (the 4 bytes after the smaller
ones' parameters aren't there; Kawari wrote them, in any scene with more than 128 parameters), and
**StatusEffectListDouble** 744, not 720 (the eight-player trial's, one after each party member's StatusEffectList,
all zeros there; nothing here sends it). The same capture has upstream's **EventResume2 at 263** (two of 16 bytes),
the first of the resume group seen on 7.58h1.

### What each 7.58h1 number rests on

Bob, 2026-12-02, after the notices: "if you got such simple opcodes wrong I can only imagine the countless others".
The two notices weren't misread from the executable: it cannot tell them apart (five opcodes share one handler), the
entries said so, and a wrong member changes nothing in game, only how a retail capture reads. But the question is
fair, so every number was gone through again by what it rests on:

| What | How many | Rests on |
|---|---|---|
| Server opcodes with one possible answer | 226 of 243 | The fingerprints match one handler on 2026.11.25, and the match run backwards (11.25 → 11.03) gives the old number back: 0 wrong either way. |
| Server opcodes the executable can't tell apart | 17, in six groups | Retail's capture 94c18fec settles eight (EventNotice2 440, EventNotice4 446, InitResponse 851, PingSyncReply 798, InventoryTransaction 573, InventoryTransactionFinish 147, CurrencyCrystalInfo 380, UpdateItem 752: each seen at its size); ItemMarketBoardInfo and Summary by the sizes their branches read. **Left unconfirmed: upstream's EventResume2, 4 and 8, Mogpendium and SearchFellowshipsResults, and the fork's EventResume16 and LotteryDailyBoard**; the resumes and the board share a handler, so a wrong member still works. |
| Client opcodes | 113 of 122 | Written by the executable with their own size (`client_writes.py`). Three more with a longer size than upstream's layout, as on 11.03; ReadyCheckResponse, TranslateFurniture and PingSync read from their builders; UpdateAdventurerPlate by fingerprint; two are upstream's placeholders. |
| Seen on retail 7.58h1 | 123 packets | Every packet of capture 94c18fec that either file names (100 from the server, 23 from the client) is at the file's size, CrossRealmListingsRequest2 apart; 11 of them the fork's. |
| New in upstream's 7.58h1, no earlier fingerprint | 6 | SupportDeskNotification, EstateProfile, PlotAcquireInfo, PlotPriceInfo, UpdateMapMarkersForWardDivision, UpdateLandData: upstream's word alone (its housing packets). |

So what could still be wrong is the seven names in bold and the six housing packets; nothing else is a pick. The
fork's packets a capture hasn't shown yet (54 of 65: loot, retainers, the market board, glamour, the taxi, Keybound
Brawler) each have a single match in the executable.

## Finding them on 7.58

From Bob's 2026.11.03 `ffxiv_dx11.exe` (2026-11-11) and his 2026.10.16 one, with `kawari-opcodescan` and capstone:

* **The finders** read 42 of the 53, and the fingerprints (recorded on 10.16) gave the same 42 and 7 more:
  RequestPlayerRetainerInfo 650, EventYieldText16 947, EventYieldText24 776, GatheringPointPhase 922, CompanionName 768,
  EventReturnHandler128 806 (the finder narrows it to 760 or 806; the function that builds it, at 0xb33431 on both
  versions, wrote 866 on 10.16 and writes 806 now) and EventReturnHandler16 (finder only).
* **ItemMarketBoardInfo and Summary** share a case that hands the packet to a function comparing its opcode (0xb50df0):
  `sub ecx, 636; je` (Summary's branch), then `cmp ecx, 0x7e` (762), which reads 32 bytes, Info's size. On 10.16 the
  same function compared 290 (Summary), then 471 (Info). The fingerprints' second dispatchers don't read that
  `sub`-then-`cmp` form, so they gave the pair as candidates.
* **The notices and EventResume16/LotteryDailyBoard**: their cases are one block each (392, 584, 633, 866, 921 for the
  notices; 132, 165, 305, 457, 511, 603, 817, 945 for the resumes, of which upstream's EventResume2/4/8 are 511, 132
  and 603) that passes the client's code only the packet, never the opcode, so any member is handled the same. Each
  fork packet got its own member (EventNotice2 392, EventNotice4 584, EventResume16 165, LotteryDailyBoard 305); a
  retail recording on 7.58 would say which retail uses. Bob's Kawari Recorder export of 2026-11-12 did for the
  notices: 633 (0-2 arguments) and 921 (3), which the fork uses since. The same export has upstream's EventLogMessage2
  (478) from quests and directors as retail's on 7.58.
* **Checked by how the client reads them** (`tools/opcodescan/compare_layouts.py`, below): with these opcodes, every
  one of the 344 packets' handlers reads exactly as far into it as on 10.16 with 10.16's, upstream's and the fork's.
* **Upstream's EditSearchInfo** stayed on 7.57h1's 424, which nothing writes on 7.58: the function that builds the
  232-byte packet (0x96fa13 on 10.16, writing 424) writes 645 at 0x96fa93. It's corrected in `fork_opcodes.yml`
  (`corrects: 424`, see [After a game patch](#after-a-game-patch)) until upstream fixes it.
* **The matcher's 24**: the fingerprints of 10.16 put 24 of upstream's 7.58 server packets one function off (Config on
  Equip's opcode, Equip on FirstAttack's…). Their handlers are small functions that hand the client's packet code their
  own opcode and size (`mov r8d, 0x2da`; EnmityList's at 0x84b0e0), so they were alike but never the same from one
  version to the next, and the order (a new packet's handler, 494's, was put in among them) did the rest. Since
  2026-11-11 a number equal to a lone packet's own opcode is fingerprinted as "its opcode" (`OWN_OPCODE_FORMAT`): the
  same executables then give **0 wrong** both ways (below).

### By its place in the second dispatcher (2026-11-15)

Keybound Brawler's two packets (opcodes 330 and 173 in Connor's 7.57 captures, 10.16's executable) have no finder: each
is one case of the client's second server-opcode switch, calling a handler that reads the packet and nothing that
names it. Their 7.58 opcodes came from the cases' order instead. For every opcode from 100 to 1000,
`kawari-opcodescan <exe> case <the switch's address> <opcode>` gives the address its case jumps to (the switch is at
0x20F0DF4 in 10.16's executable and 0x20F17C4 in 11.03's); the distinct addresses, sorted, are 775 on both, and the
compiler laid the cases out in the same order in both builds. The opcode whose case is nth on 10.16 is the one whose
case is nth on 11.03: 330 → **436**, 173 → **961**. The same pairing gives 233 of the 234 packets whose 7.58 opcode is
known from upstream or a finder (the other shares its case with a neighbour), and 665 → 281, 503 → 413, 560 → 879,
820 → 243 for the duty's unnamed ones (503 is `KeyboundSetup`, 820 `KeyboundOver`: 8 zero bytes as the way out ends). `opcode_fingerprints.json` was recorded again on 11.03 with them (and with
EventNotice2 and 4 at retail's 633 and 921, which the old recording had at 392 and 584:
`shipped_fingerprints_cover_every_opcode` failed until then).

## Finding them on 7.57h1

The startup scan re-found the six with finders from Bob's 7.57h1 server log (2026-10-20 bundle); the rest were found
from Bob's 2026.10.06 and 2026.10.16 `ffxiv_dx11.exe` side by side, with `kawari-opcodescan` and capstone (scripts not
kept; the method is below):

* **FFXIVOpcodes' 7.57h table** (2026-10-20) has 39 of upstream's 40 shared 7.57h1 opcodes the same (FreeCompanyInfo
  differs), and its 7.57 table has every one of its names that the fork also has at the fork's 2026.10.06 value, so its
  names mean the same packets. It gives RetainerState, PlayerRetainerInfo, ItemMarketBoardInfo/Summary,
  RetainerSaleHistory, MarketBoardPurchase, MarketBoardPurchaseHandler and ActionRequestGroundTargeted; each was
  checked against the executables below.
* **Server packets**: each opcode's case in the zone dispatcher (the 525-case switch, table at `0x18DA592` on 10.06,
  `0x18DABF3` on 10.16), disassembled with the function it calls, has the same code on both versions. LootMessage's
  matches 154 and 821 (821 is upstream's UpdateClassInfo); RetainerStateNotice's only 987. Opcodes sharing a case
  (ItemMarketBoardInfo and Summary; the five notices) can't be told apart this way.
* **Client packets**: the function that sends each writes `mov [rsp+20h], opcode` and the size with its header; the
  matching site on 10.16 has the same code after it. Requests without arguments have the same code as each other, but
  the marketboard and retainer senders sit in the same order 0x640 bytes on (MarketBoardPurchaseHandler 0x9716C0 →
  0x971D00), which gives RequestPlayerRetainerInfo 348. RequestRetainerSaleHistory has a twin with near-identical code
  (810), so the closest match (372, identical) was taken.
* **The notices**: in 10.16's dispatcher the five notice cases (467, 561, 834, 927, 928) are one block that reads the
  handler ID, notice ID, argument count and the arguments from the packet (+0x10, +0x14, +0x15, +0x18 with the IPC
  header). The client doesn't use the opcode to know the size, so any two of the five show notices correctly; 467 and
  561 were taken at first. Bob's capture of the Limsa opening (2026-10-20) has retail's: the 16-byte notices (Close to
  Home's, the aetheryte's) are **834**, the 24-byte ones (quest 111's, three arguments) **467**.

Four new finders (MarketBoardOpened, MarketBoardPurchaseHandler, ActionRequestGroundTargeted, SetRetainerAppearance)
are each unique in both versions and read 10.06's opcode from 10.06's executable and 10.16's from 10.16's. The
others (the retainer requests, and the server packets other than the notices and Achievements) still have none.

## Other packet facts found by the fork

| Packet | Fact |
|---|---|
| Actor control 925 `ServerRequestReply` | Reply to client trigger 9003 (ServerRequestCallbackManager), e.g. the quest battle prompt, or command 4 at a summoning bell. |
| Client trigger 9003 (`OpenUnk1`) | Callback slot, command, then two parameters: at a summoning bell, command 2 asks for the retainer list and 3 for one retainer (the parameters are their ID). See [Retainers](retainers.md). |
| ItemOperation types | Retainers: BASE_INVENTORY_ACTION + 22 entrust, + 23 withdraw, + 24 gil, + 25 put up for sale (+ 26 from the crystals), the same offsets on 2026.09.15 (Move 0x203) and 2026.10.06 (Move 0x123). |
| Opcode 308 | Upstream's CreateLocalLinkshellRequest; on 2026.10.06 also an event's text answer (a retainer's name), 48 bytes. |
| EventResume with 8 results | Retail sent it as **329** on 2026.10.06 (the retainer vocate); upstream's EventResume8 is 513 (FFXIVOpcodes: ResultDialog). Not changed, needs checking. |
| DirectorVars | First byte (Kawari's `DirectorData.flag`) is the director's sequence. |
| DirectorPopupMessage (162) | The battle talk window, see [Quest battles](quest-battles.md#director-script). Its kind is one byte. |
| PortraitsInformation (182) | The adventurer plate's portrait (BannerData), the reply to client trigger 3200. |
| Actor controls 514, 515, 538, 600 | Achievement progress, completion, near-completion lists; see [Achievements](character-windows.md). |
| Actor controls 542, 543 | A Hunting Log target counted (note, target, count) and an entry finished (note, the note over 10,000: its class); see [Hunting Log](hunting-log.md). |
| Client trigger 401 | The player looked at a rank of a Hunting Log (log, rank): the server keeps it, and the log's last field shows it; see [Hunting Log](hunting-log.md). |
| Client triggers 1000, 1001, 1002 | Achievement progress, the completed list, the near-completion lists. |
| QuestActiveList / UpdateQuest | Entry layout, see [Quests](quests.md#what-the-server-keeps-for-a-quest). |
| AoeEffect8/16/24/32 | Bob's captures (39,333 packets): the effects start at byte 42 as in ActionEffect (40-byte header, bytes 34–41 zero), 64 bytes a target, the target list at the next multiple of 8, then a packed position (0x7FFF ×3 for none) and 6 zero bytes: `align8(42 + 64N) + 8N + 12` = 636, 1212, 1788, 2364 bytes. Kawari's struct had them at 48 (fixed; it isn't sent yet: area actions show one target plus flying text). 2026.10.06's AoeEffect16/24/32 are 912/158/630 per FFXIVOpcodes. Retail also sends AoeEffect8 with no targets for area actions that hit nobody. |
| Opcode 206 | On 2026.10.06 it's FFXIVOpcodes' CFPreferredRole (a role byte per roulette, sent 113 times unprompted in the captures), not upstream's BeginStrategyBoardSession; the "board data" Kawari logged from it is that. Upstream's table, so not changed here. |
| Sizes upstream has wrong (every retail packet agrees) | EventScene255 is 1048 (no tail pad when 28 + 4N is a multiple of 8), DeepDungeonParty 24, StatusEffectListDouble 744 (30 statuses, then a whole StatusEffectList, its statuses at 380), TitleList 120, client CrossRealmListingsRequest2 64. In upstream's table, so only noted. |
| ActorControl 930 PlayDismountAnimation | Where the player lands: packed x, packed y, packed z with the quantized rotation in the top half (all 9 of Bob's within 0.03 yalms of his position). Kawari sent fixed numbers; it now sends the player's position (`dismount_landing`). |
| ActorControl 6 Defeated, 1540/1541 | Defeated: the killer twice, 2 s after a death; 1540 a heal over time tick, 1541 a damage over time tick (see [Combat](combat.md)). |
| ContentFinderCommencing | `4, 0,0,0, 1, 0,0,0`, the ContentFinderCondition as a u32 at byte 8, then the ready count (byte 18) and party size (19). Kawari had 4 where the duty goes. |
| ZoneInit 811, SpawnObject 238, ActorControlSelf/ActorControl/ActorControlTarget 516/607/856 | Confirmed with Kawari Probe on 2026.09.15 while finding 925. |

## Finding a new one

1. Client packets: do what `how_to_find` says on Kawari; the server warns about the unknown packet (and suggests the
   entry when the size matches). Save the opcode and set `found_on`.
2. Server packets: record the same action on retail with the Kawari Recorder (Quest packets tab keeps the opcode and
   first 48 bytes of packets addressed to quests/directors) on the same game version.
3. Try candidates live with `!rawpacket` / `!rawsweep`.
4. Write a finder so the next patch finds it automatically: add the opcode to `fork_opcodes.yml`, record fingerprints
   (below), then `kawari-opcodescan <game exe> suggest-finders resources/data/opcode_fingerprints.json [older exe]`
   writes it (next section). Run `cargo test -p kawari opcode_match` before committing: it fails while a fork opcode
   is missing from the fingerprints or fingerprinted with another number.

## Writing finders automatically

`core/src/finder_gen.rs`, `kawari-opcodescan <exe> suggest-finders <fingerprints.json> [other exe] [all]`. From an
executable whose opcodes are known (the fingerprints must be from that version), it writes a `find:` entry for each
fork opcode without one (every one with `all`) and prints it as YAML to paste:

* **Client packets** (`immediate`): the function that writes the opcode (from the fingerprint) is cut into pieces
  around the opcode's `mov`; addresses, jumps' and calls' targets and numbers over 0x1000 are masked, and the
  shortest run of bytes that is unique in `.text` (with at least 8 unmasked) and still holds the opcode is kept, with
  the opcode's offset and width. Functions up to 6,000 instructions (some build the packet late in a long function).
* **Server packets** (`handler`): the handler the dispatcher's case calls; a pattern in it, or, when the handler only
  passes the packet on (and looks like many others), in the functions it calls (two levels, 16 functions).
* Each one is checked to read the right opcode on this executable, with exactly one match. With an older (or newer)
  executable it also says what each reads there (`# reads N on <other>`), which is the check that it survives a patch:
  compare that with a capture or with fingerprint matching (`match`).

Packets whose code is the same as another packet's can't have a finder (`# no finder` with why): see the four in
[Current entries](#current-entries-game-20261016-patch-757h1). The 20 written on 2026-10-25 (from 10.16) each read on
10.06 what fingerprint matching (10.16 → 10.06) finds, exactly, and the loot and retainer ones what the 10.06 captures
show.

## After a game patch

What happens on patch day, end to end (the server needs nothing from anyone until step 4):

1. **Update the game, start the server.** The world server compares the install's version with
   `SUPPORTED_GAME_VERSION`:
   * newer: it finds every zone opcode from the new `ffxiv_dx11.exe` with the fingerprints (about three seconds;
     [below](#every-opcode-after-a-game-update)), writes `auto-opcodes/<version>.json` and the new version's
     fingerprints, and the patch server lets that version in;
   * then the fork's finders run on the same executable (35 of 39 fork opcodes), and each one that reads something
     other than the opcode in use is logged with the value to save; the fingerprints' answer and the finder's are two
     independent methods, so when they agree the opcode is right;
   * client packets the game now sends with **another size** are warned about (`ClientZoneIpcType::X: the game now
     sends it with [..] bytes, not N`) and listed under `size_changed` in `auto-opcodes/<version>.json`: their layout
     changed and their reading needs a look even though the opcode is found.
2. **Read the log and `auto-opcodes/<version>.json`.** Candidates (packets the client handles the same way) are
   assigned in order; a wrong one shows as that packet doing nothing (try the others with `!rawpacket`). Client
   packets not found are learnt by size the first time they arrive.
3. **Play.** Packets not found go out as `0xFFFE` (ignored by the game), so a feature is off rather than broken.
4. **When upstream releases their update,** merge it (their `opcodes.yml`, constants and scrambler data), then:
   * save the fork's opcodes in `fork_opcodes.yml` from `auto-opcodes/<version>.json` and the finders' log lines, and
     set `found_on`;
   * record new fingerprints: `kawari-opcodescan <game> fingerprint resources/data/opcode_fingerprints.json
     resources/data/opcodes.yml resources/data/fork_opcodes.yml <version>` (the server also records them into
     `auto-opcodes/` when it runs on the supported version);
   * re-check the finders: `kawari-opcodescan <game> suggest-finders resources/data/opcode_fingerprints.json <old exe>
     all` shows each one still reads its opcode, and writes one for any new fork opcode;
   * `cargo test -p kawari opcode_match` (the fingerprints cover every fork opcode with the same numbers);
   * check them all by how the client reads each packet: `kawari-opcodescan <exe> layouts <opcodes.yml>
     <fork_opcodes.yml> <version> core/src <out>` on the old executable with the old files (`git show`) and on the new
     one with the new, then `python3 tools/opcodescan/compare_layouts.py <old>/layouts.json <new>/layouts.json`: a
     packet whose handler reads a different amount is on the wrong opcode or changed (7.58: upstream's EditSearchInfo,
     and the matcher's 24 before its fix);
   * look every client packet up as the game writes it: `python3 tools/opcodescan/client_writes.py <exe>
     resources/data/opcodes.yml resources/data/fork_opcodes.yml` (the opcode, then the size with its header). One
     written only with another size is another packet's number; `--near <opcode>` lists the writes around one, for
     lining the function up against the old executable's. This is what showed four of upstream's wrong on 7.58h1,
     before any of them was played;
   * where upstream's own opcode is wrong for the version, correct it in `fork_opcodes.yml` with an entry of the same
     name, `corrects: <upstream's number>`, the right opcode and `found_on` (never by editing their `opcodes.yml`): the
     build applies it only while upstream still has that number, and says when to remove it;
   * re-run `tools/clientlogic/clientlogic.py <exe> --rust` and compare with `client_rules.rs` (unchanged on 7.58 and
     7.58h1);
   * save the old version's opcodes for reading its captures first: `questkit chronofoil --save-opcodes` on the old
     files (a worktree of the commit before the merge), then copy `data/chronofoil_opcodes.json` over.
5. Anything still not found stays switched off (or outstanding) until found by hand
   ([Finding a new one](#finding-a-new-one)), and the constants under **Not covered** below are checked by hand.

## Every opcode after a game update

`core/src/opcode_match.rs`, `servers/world/src/auto_opcodes.rs`. When the game in the game folder is newer than
`SUPPORTED_GAME_VERSION`, the world server reads its `ffxiv_dx11.exe` at startup and finds **every zone opcode,
upstream's and the fork's**, from that executable alone: no recording, no old executable, nothing looked up by hand.
It takes about three seconds.

**Fingerprints.** While the opcodes are known, `fingerprint` records how the client's code treats each packet into
`resources/data/opcode_fingerprints.json` (recorded on 2026.10.16 from Bob's executable; about 200 KB). Only hashes of
each instruction's shape are kept (what it does, its registers, numbers under 0x1000, no addresses), with where the
code was and the packets' names: nothing of the game itself. For each packet:

* **Server packets** (the client handles them): the client's zone dispatcher reads the opcode out of the packet
  (`movzx r, word [packet + 2]`) and branches on it. `walk` follows that code for each opcode with the opcode's value,
  keeping track of registers holding the opcode (or numbers made from it), the packet pointer and the compare flags:
  compares, subtractions, jump tables (including byte-indexed ones), `cdqe`, and calls that are passed the opcode or
  the packet. A branch the opcode doesn't decide is followed both ways (a limited number of times) and the path that
  decides most is kept; a call that decides nothing is stepped over. What's recorded: the code of the opcode's case
  (40 instructions, calls one level down), how many opcodes share it, the handler it calls (for the order, below),
  where the opcode's path ends further in (many cases pass the packet to a handler that branches on the opcode again,
  e.g. ItemMarketBoardInfo and Summary), and, for packets that still share an end, where one of ~120 *second
  dispatchers* (other functions that read a packet's opcode and compare it) sends them.
* **Client packets** (the client builds them): the function that writes the packet's opcode and, within ten
  instructions, its size with the IPC header (`mov [base+x], opcode`, `mov [base+x+8], size + 16`); every packet's size
  is in the opcode files. The whole function (300 instructions, the opcode's own write marked) is recorded.

**Matching**, in the new executable:

1. The dispatcher: the biggest switch over opcodes whose start looks most like the recorded one.
2. Exact: the same code, shared by the same number of opcodes, **unique both ways** (two places with the same code in
   the old version, or in the new one, aren't exact.)
3. By order: the game's functions stay in the same order from one version to the next, so the handlers matched so far
   predict where each other one moved. The candidate exactly where the order says wins, then the most alike (at least
   half the same instructions), within 0x200 bytes (0x40 for client functions). Three rounds.
4. Inside a case shared by several opcodes: ends with exactly the same code; then second dispatchers. How alike ends
   are isn't used here: the ends of one compare tree are a few bytes apart and run on into each other (that's what put
   10.06's CurrencyCrystalInfo on UpdateItem's opcode before.)
5. Client packets: exact functions (built for one packet only in the old version) vote 3, clearly the closest vote 1,
   then the order of functions.

What comes back for each packet is an opcode, a list of candidates the client's code doesn't tell apart, or nothing.

**Tested** on Bob's 2026.10.06 (`ffxiv_dx11.exe`, built 2026-10-05) and 2026.10.16 (`ffxiv_dx11_1.exe`, built
2026-10-15, the supported version) executables against both versions' known opcodes, in both directions. The
fingerprints were re-recorded on 10.16 on 2026-10-25 (225 server, 116 client packets, now every fork opcode); the
10.16 → 10.06 run with them gives the same numbers, and every fork opcode found there agrees with the finders:

| | Server packets (211) | Client packets (112) |
|---|---|---|
| 10.06 → 10.16 | 195 exact, 16 among candidates (the right one always in the list), **0 wrong** | 98 exact, 14 not found, **0 wrong** |
| 10.16 → 10.06 | 192 exact, 19 among candidates, **0 wrong** | 98 exact, 14 not found, **0 wrong** |

On 7.58 (Bob's 2026.11.03 executable, 2026-11-11), with the fingerprints as they were then, 10.16 → 11.03 put **24**
server packets on wrong opcodes (and 11.03 → 10.16 22): see [Finding them on 7.58](#finding-them-on-758). With a lone
packet's own opcode fingerprinted as such (format 2, the shipped fingerprints since, recorded on 11.03):

| | Server packets (234) | Client packets (122) |
|---|---|---|
| 10.16 → 11.03 | 217 exact, 17 among candidates, **0 wrong** | 108 exact, 14 not found, **0 wrong** |
| 11.03 → 10.16 | 217 exact, 17 among candidates, **0 wrong** | 108 exact, 14 not found, **0 wrong** |
| 10.16 → 10.06 | 192 exact, 19 among candidates, **0 wrong** | 98 exact, 14 not found, **0 wrong** |

On 7.58h1 (Bob's 2026.11.25 executable, 2026-12-02; upstream's four wrong client opcodes corrected first, see
[Finding them on 7.58h1](#finding-them-on-758h1)):

| | Server packets | Client packets |
|---|---|---|
| 11.03 → 11.25 | 236: 219 exact, 17 among candidates, **0 wrong** | 121: 108 exact, 13 not found, **0 wrong** |
| 11.25 → 11.03 | 243: 226 exact, 17 among candidates, **0 wrong** | 116: 108 exact, 8 not found, **0 wrong** |

Fingerprints recorded before (format 0, e.g. `auto-opcodes/fingerprints-*.json` a server wrote itself) are still read,
and compared without it.

The candidates: the notices (EventNotice2/4, five opcodes the client handles identically), EventResume2/4/8 (eight),
InitResponse and PingSyncReply (21: they end in the dispatcher's default case, so they're handled before it), the
three inventory packets (UpdateItem, ContainerInfo, CurrencyCrystalInfo), the two InventoryTransactions, the two
ItemMarketBoards, Mogpendium, SearchFellowshipsResults, and in the 10.16 → 10.06 direction three Crossworld linkshell
packets (12 opcodes with the same handling). The client packets not found are built differently (not
`opcode` then `size` next to each other) or by code shared with another packet (EventYield/EventReturnHandler16).

**At startup** (`auto_opcodes::adapt_to_game`, before the fork finders):

* The newest fingerprints older than the game are used: the shipped ones, or `auto-opcodes/fingerprints-*.json`
  recorded since, so it chains across several updates.
* Found opcodes replace the whole `ServerZoneIpcType` and `ClientZoneIpcType` lists (`remap::set_table`). In a
  replaced list, an incoming opcode that isn't in it is read as unknown (`0xF000` + its opcode, never as the packet
  that had that number before; `remap::real_unknown` gives it back for the log), and a packet that wasn't found goes
  out as `0xFFFE`, which the game ignores. Chat and lobby opcodes didn't change between 10.06 and 10.16 and aren't
  touched.
* Candidates: packets sharing a list take different ones in order (logged as a warning, with the others to try with
  `!rawpacket`).
* Client packets not found are **learnt by size**: the first unknown packet whose size only one of them has is it from
  then on (logged).
* Written to `auto-opcodes/<version>.json` (opcodes, guesses, what wasn't found, and the install's expansion versions),
  and this version's fingerprints to `auto-opcodes/fingerprints-<version>.json` from the opcodes found exactly. The
  patch server accepts a game version with a result there (and expansions no newer than the install's) as current.
* When the game *is* `SUPPORTED_GAME_VERSION` and the shipped fingerprints are for another version, its fingerprints
  are recorded instead.
* **Size changes:** every client packet's size is read from the new executable (`opcode_match::client_sizes`, the
  `size + 16` written next to the opcode) and compared with `opcodes.yml`'s; differences are warned about and saved
  as `size_changed`. `kawari-opcodescan <new exe> match <fingerprints>` prints them too. (Server packets' sizes aren't
  in the client's code in the same way, so they aren't checked.)

**Not covered:** a patch also changes the scrambler tables in `constants.yml`; no pattern that finds them in the
client was found (2026-10-25). `BASE_INVENTORY_ACTION` and the mail result codes were constants until upstream found
(2026-10-31) that they are opcodes: the item operations count from ItemOperation's opcode + 1, and a LetterUpdate
carries the opcode of the letter packet it answers. Both follow a remapped opcode now: `ItemOperationKind` is
read and written as the game's number (`to_game`/`from_game`, shifted by however far ItemOperation moved), and the
mail actions are the game's opcode of the packet (`remap::game_opcode`). Obfuscation is off by default (`enable_packet_obsfucation`), so the scrambler isn't needed to play;
item moves and mail need upstream's (or a hand-found) value. Content patches can also change bitmask sizes and packet
layouts, which no opcode table fixes.

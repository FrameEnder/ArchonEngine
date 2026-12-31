# Travel

Aetherytes, attunement, Teleport and maps.

## Attuning

`resources/scripts/events/generic/Aetheryte.lua` and `AethernetShard.lua`:

* Talking to an aetheryte or shard you haven't attuned to starts **EventAction 19** ("Attuning", 5 s bar and
  animation, Sapphire's `ACTION_ATTUNE`) instead of unlocking it instantly.
* When the bar completes (`onEventActionCast`) the aetheryte is unlocked (`unlock_aetheryte`). Shards then play scene 3
  ("you have aethernet access" and its effect, flags `0x2001` and params `{1, 1}` as retail: Bob's 2026-10-18 capture of a Limsa Lominsa shard; the attunement itself, EventAction 19 for 5 s then LearnTeleport, already matched); main aetherytes end the event.
* **A city's last shard** plays scene 3 with params `{2, 2}`: Ul'dah's shard 42, with the LearnTeleports of the
  aethernet's other destinations (45, 46 and 93) before the scene; shards 43 and 48 before it had `{1, 1}` (Bob's
  Chronofoil capture 7a4214b7, 2026-11-17). `player:completes_aethernet(shard)` tells the script
  (`last_shard_of_its_group`: every other shard of its AethernetGroup is attuned).
* **A main aetheryte** attuned outside a quest: LearnTeleport, then the aetheryte's event notice 0 with one argument,
  0 (EventNotice2: `0a000500 00 01 …`), then EventFinish (the same capture: aetherytes 10 and 55). Kawari sent no
  notice until 2026-11-17.
* Attuning while Ul'dah's Close to Home asks for it nests the aetheryte's event in the quest's and plays the same
  bar, then the aetheryte's notice 0 and the quest's scenes (quests, "Attuning inside a quest").
* Already attuned: the aetheryte menu (scene 2) as upstream.
* Close to Home's attunement objective uses the aetheryte's own event, and also teaches Return.

## The aethernet's other destinations

Attuning to the last of a city's aethernet shards also opens the aethernet's other destinations: the city's gates and
its airship landing, which the aethernet menu then lists. They are the Aetheryte sheet's rows with `Invisible` set in
the city's `AethernetGroup`; the group's visible shards (not `IsAetheryte`, so the city's big aetheryte isn't needed)
must all be attuned. A destination with a `RequiredQuest` waits for that quest too (row 54, the White Wolf Gate, for
quest 66338).

The White Wolf Gate (54) came with Broadening Horizons' reward on retail (Bob's Chronofoil capture a75e1390,
2026-11-17): LearnTeleport 54, then ActorControlSelf 517 `[1366, 54]` (LogMessage 1366 with the destination), before
the journal's update; the quest's script does both (`quests.md`, 802), ahead of `finish_quest`, so
`learn_aethernet_extras` finds it learnt.

Retail (Bob's Chronofoil capture cc62ad94, 2026-10-28, all three cities) sent a LearnTeleport (ActorControlSelf 509)
for each of them right after the last shard's, in the same burst; the character's aetheryte bitmask at its next login
(PlayerSetup: the unlocks' 92 bytes start 64 bytes after the name, the aetherytes' 30 follow) had them all set.

`GameData::aethernet_extras` lists each group's shards and destinations; `ZoneConnection::learn_aethernet_extras`
(`zone_connection/unlock.rs`) teaches any that are due, after a shard is attuned (`LuaTask::UnlockAetheryte`), after a
quest is completed (for `RequiredQuest`) and at login (so older characters get theirs.)

## Teleport unlock

On retail the Teleport general action becomes usable after attuning to a **second main aetheryte** (shards don't
count). Upstream registered aetherytes (`LearnTeleport`) but never set Teleport's unlock link.
`check_teleport_unlock` (`zone_connection/zone.rs`) reads the unlock link from the GeneralAction sheet (the general
action whose action is Teleport, 5; Sapphire calls it unlock 4), sets it and tells the client (`ToggleUnlock`) when a
main aetheryte is attuned and two or more are; it also runs at login, so older characters get it.

## Teleporting

Teleport's action script queues the warp as a Lua task when the cast ends. Those tasks now run as soon as they reach
the connection (see [Timing](timing.md#tasks-from-lua)); before, the warp went out at the client's next packet, up to
~10 s later, leaving the player hovering in the teleport animation.

**Warp type.** Retail's Teleport is warp type 4 (Return 7) in both PrepareZoning and, within a zone, ActorSetPos, with
the character hidden (`hide_character` 1) and flags 0x02 within a zone, 0x0A (with PRESERVE_COMPANION) to another one:
all 15 teleports in Bob's Chronofoil capture of 2026-10-21. Kawari sent warp type 1 with nothing hidden, and a teleport
within the zone you're in (Moraby Drydocks from Lower La Noscea, Bentbranch from the Central Shroud) left the player in
the teleport animation after landing (2026-10-16 and 2026-10-22 bundles). Since 2026-10-22 the Teleport spell passes
`player:warp_aetheryte(id, true)` (`(id, false, true)` until upstream's merge of 2026-12-01 took the housing flag away) and Return uses warp type 7; aethernet shards and housing exits keep type 1. Since upstream's warp rework (merged on `upstream-sync` on 2026-12-16, [Upstream Merges](upstream.md)) every one of these is a `ToServer::Warp` with a `WarpInfo`; the fork's Lua calls and bytes are kept on it, and the aethernet warps as upstream has it (VFX 112, type TownTranslate, faded out, flags 0x02), which isn't set against a capture yet.
Retail also sends ActorControlSelf 263 (1 as it starts, 0 after landing) and 253 with 0, 1 after landing; Kawari
doesn't yet. The 236 after the ActorSetPos is sent since 2026-11-11, as after every ActorSetPos (see [Combat](combat.md),
"Putting the player somewhere").

**Teleport costs** (`GameData::teleport_cost`), as the client's Telepo GetTeleportCost works them out and exact for
all 87 paid teleports in Bob's Chronofoil captures: each zone has a point on a world map (TerritoryTypeTelepo: X, Y,
Expansion, Relay). A leg between two points costs `floor(distance × m / 1000) / 5 + 100`, where the distance's x wraps
around the region's width (TelepoRelay's last value) and `m` is 1000, or the two Expansion values plus 600 once they
add up to 400 or more. In the same region it's one leg; across regions TelepoRelay gives the crossing (enter zone,
exit zone, cost): the cost plus a leg to the crossing and one from it. Above 1000 it's 1000 plus half the rest; a
favourite destination costs half, the free destination nothing (the character's saved favourites and free
aetheryte); housing destinations a quarter (not done). Sapphire's `distance / 2 + 100` was wrong. Kawari charged
nothing before. As retail, the gil is taken when the cast lands (the gil slot, then LogMessage 4590 with the cost);
a teleport the character can't afford is refused at once (TeleportStart with 2, Sapphire's value).

## Leaving a zone with FATEs

Retail takes the zone's FATEs down before the player loads the next map (Bob's Chronofoil captures, leaving the
Central Shroud): right after PrepareZoning, actor control **2352** (`UnkFate2`) with each FATE start NPC's actor ID,
then **2357** for every FATE the zone has (about 45 IDs, running or not; the fork calls it `RemoveFateContext`), then
TerminateDirector for the FATE director (handler `0x801AFFFF`). Entering, it sends InitDirector for that director right
after ZoneInit and CreateFateContext for each FATE during the loading screen, and FateInit and the targetable status
once the player has loaded in.

Kawari only sent the TerminateDirector, so the client kept its FATE contexts with no director and crashed in its FATE
update on the next frame (2026-10-17, teleporting from the Central Shroud to Gridania: an access violation writing
0x430 into a null FateDirector, in FateContext code under `FateManager` and `EventFramework::Update`, named from
FFXIVClientStructs' `ida/data.yml` for this patch). `remove_actor_from_instance` now sends 2352 and 2357 first, in
retail's order.

## Warps and their conditions

A warp (a Warp row: lifts, doors, ferries, airship ticketers) may ask something of the player, its WarpCondition: quests
done (all of them, or any by CompleteParam 2), a class level and a fare in gil. The generic `events/generic/Warp.lua`
reads it through `player:warp_info(id)` (`GameData::get_warp_details`) and plays it as retail did:

* **Met**, with a ConditionSuccessEvent: that DefaultTalk first, nested (EventStart type 7, its scene 0, 0x2000), then
  the yes/no (Aleport's ferry, warp 37, in Bob's Chronofoil capture cc62ad94; the lifts to and from Chocobo Square, 105
  and 106, in deaf7e28.)
* **Not met**: the ConditionFailEvent instead of the yes/no, and nothing more. The client itself refuses the yes/no then
  (error code 50, at once): Bob's bundle 20261029-154412, the Ul'dah ticketers (warps 29 and 30, 120 gil) with too
  little gil, and the Gold Saucer's (108) before It Could Happen to You. Retail's fail talk wasn't captured; it's
  played as the success talk is. Before 2026-10-29 Kawari played the yes/no regardless and nothing came of it.
* **Yes** on a warp with a StartCutscene (the airships) plays scene 1000 (retail's flags 0x482402, the flight from
  Limsa Lominsa to Ul'dah, warp 31), then warps. The **fare** is taken as the warp goes (retail's gil slot came with
  PrepareZoning: Aleport's 40 gil, the airship's 120); Kawari took none until 2026-10-29 (Bob's bundle
  20261029-154625.)
* **As the warp goes**, retail sends PrepareZoning, then ActorControlSelf **147** with the Warp's event ID
  (`[131131]`), then the event's EventFinish (the Wolves' Den ferry from Moraby Drydocks, warp 131131 with its
  ConditionSuccessEvent 590632, Bob's Chronofoil capture 7a4214b7, 2026-11-17; before the PrepareZoning came the 8
  zero bytes of opcode 243 and a Condition). `player:warp()` remembers the warp (`ZoneConnection::warp_started`);
  when its PrepareZoning has gone out, 147 follows and the event still open is finished (`warp_prepared`), so
  `Warp.lua` no longer finishes the event itself. Until 2026-11-17 the EventFinish came first and 147 wasn't sent.
* **The class level** is the player's current class's (the synced one while synced). Event scripts saw level 0 until
  2026-10-30 (`LuaPlayer::current_level` was only filled in for actions), so every warp asking for a level turned the
  player away: Romarique's ferry to Sweetbloom Pier (warp 131077, WarpCondition 4: level 10, no quests or fare)
  played its fail talk (DefaultTalk 590355) to a level 24 (Bob's bundle 20261030-101331). The connection now fills it
  in with the player's data whenever it refreshes the scripts' view (`ZoneConnection::sync_lua_player`).

## Warping within a zone

A warp that stays in the zone (an aetheryte shard, a door in the Waking Sands) keeps the player in the instance
they're in (`begin_change_zone`). Before 2026-10-28 a warp within a private area (the Waking Sands, 212) made a new
instance of it every time, and the player stayed in the old one too; the next zone change took them out of one of
the two, so they were in two instances, and the zone loading after that picked whichever came first. In Bob's bundle
of 2026-10-28 that sent Lord of the Inferno's quest battle (275) the Eastern Thanalan instance he had left: its 16
monsters (the invisible city's zombies attacking during the loading screen), its FATEs, the FATE director instead of
the battle's, no opening, and the player dead 81 s in. Before that, in Eastern Thanalan itself, his position
updates went to the copy left in the Waking Sands, so the server kept him where he had arrived (36, 1, 1) and never
sent the monsters he walked past: the invisible city's nine zombies (bases 18 and 19) never appeared, though the
instance had them. `remove_actor_from_instance` now also takes a player out of
every instance they're in.

## What PrepareZoning says, by the warp's type

Every PrepareZoning in Bob's Chronofoil captures was counted on 2026-12-16 (3,123 of them, with the housing capture
b7cee495): a warp's type decides how the character is hidden, the fade, the flags and the VFX, and **flag 0x08 is set
exactly when the warp goes to another territory**, whatever the type (upstream calls it `PRESERVE_COMPANION`.)

| Type | Hidden | Fade | Flags (plus 0x08 to another territory) | VFX | Seen |
|---|---|---|---|---|---|
| 1 Normal: a Warp row (ferries, lifts, doors), a quest's move | 1 | 1 | 0 | | 588 (79 of them with 0x01 too; when isn't known) |
| 2 | 1 | 1 | 0 | | 16 |
| 3 Translate: a zone line | 0 | 255 | 0 | | 156 |
| 4 Teleport | 1 | 1 | 0x02 | | 816 (14 more to an estate: hidden 2, VFX 112) |
| 5 Revive | 2 | 3 | 0x02 | 181 | 33 |
| 6 an aetheryte ticket, 7 Return | 1 | 1 | 0x02 | | 62, 42 |
| 8 back to the start | 2 | 1 | 0x02 | 113 | 57 |
| 10 a porter's ride | 1 | 1 | 0x02 | | 17 |
| 12 into a duty or a quest battle | 1 | 1 | 0x01 | | 253 |
| 13 out of one | 1 | 1 | 0x03 | | 253 |
| 15 TownTranslate: the aethernet, a city aetheryte's residential menu | 2 | 1 | 0x02 | 112 | 396 |
| 18 the layer filter's | 1 | 1 | 0 | | 68 |
| 25 an event's move | 0 or 1 | 1 or 0 | 0 or 0x02 | | 175 |

`server/zone.rs`, `zoning_look` (test `prepare_zoning_looks_as_retail_s_for_its_warp_type`). Until 2026-12-16 only
Teleport, Return, a ticket, a porter and the layer filter had retail's look: every Warp row, quest move and zone line
went out with nothing hidden and no flags, and a zone line as type 1 (it is type 3 now, `ZoneJump`.)

**Into and out of a duty or quest battle** retail sends a PrepareZoning too (type 12 with the duty's territory, type
13 with the territory gone back to; 253 of each), 1.0 to 1.8 s before the new zone. The server sent none; it does now
(`send_content_prepare_zoning`, test `a_duty_s_entry_and_exit_are_prepared`). On the way out the territory has 0x8000
set in 42 exits of 52 looked at; what the bit says isn't known, and the server sets it.

## Residential districts

From Bob's Chronofoil capture b7cee495 (2026-12-16): the three Where the Heart Is quests (1212 to 1214), each district
entered by its ferry skipper or zone line and by its city's aetheryte, ward to ward several times, and left by
teleport and by the menu.

**The menu** is the HousingExitRange event (handler 0x140001), scene 0 with flags 0x2001 and one parameter, the
territory on the other side: the district's from outside (339, 340, 341), the outside zone's from inside a ward (148
at the Lavender Beds' skipper, 135 and 140 at Mist's and the Goblet's zone lines). The client asks for each ward it
shows (ClientTrigger 0x453, answered with HousingWardInfo). Its answer is a return of three results, `{1, ward,
territory}`: the ward counted from 0 (30 of them), -1 to leave the district. Closing it is a return of `{0}`.

| Opened by | How | After the answer | PrepareZoning |
|---|---|---|---|
| A ferry skipper (a Warp row) | Nested in the skipper's event (EventStart type 7) | The server warps: to the ward, or out by the Warp (-1) | Type 1, hidden; 0x08 into the district and out of it, 0 from ward to ward |
| A city's aetheryte (its residential district entry) | Nested in the aetheryte's event | The server warps to the ward | Type 15, hidden 2, VFX 112, 0x0A |
| A zone line (Mist from Lower La Noscea, the Goblet from Western Thanalan) | The client walks into the exit box and starts the event itself (StartWalkInEvent; EventStart type 10 with the exit box) | The server ends the event and sends **ActorControlSelf 208** `[0, ward]` (-1 to leave; seven of seven, right after the EventFinish and the Condition). The client then sends the zone line's ZoneJump with that ward in its last field (`landset_index`; -1 too at every ordinary zone line), 0.3 s later | Type 3, nothing hidden, fade 255; 0x08 in and out, 0 from ward to ward |

Where they land (ZoneInit's pop range): by a zone line, the line's own destination, and from ward to ward at that line
the same pop range (4323020 in Mist, 4389297 in the Goblet); by the Lavender Beds' skipper 4549235; by a city's
aetheryte 4575564 (Mist), 4549235 (the Lavender Beds), 4575567 (the Goblet). Every ward's aethernet shards are open
from the start.

**What the server does** (2026-12-16; the menu and the wards themselves are upstream Kawari's):

* `events/generic/ExitRange.lua` plays the menu at a zone line (`onEnterTrigger`, with `player.zone:exit_territory(id)`
  for the other side, new) and ends the event at its answer; before, nothing answered the client walking in, so a
  district couldn't be entered on foot.
* `ZoneJump`'s `landset_index` goes with `ToServer::EnterZoneJump`: a ward's number at a line into a district makes it
  that ward's instance; inside a district it stays in the district, in that ward, at the pop range nearest the line
  (`Zone::nearest_pop_range`: retail's own landing there). Before, a zone line into a district had no ward and was
  turned to the safe area.
* A ward chosen from a city aetheryte's menu goes as type 15, from a skipper's as type 1 (`ToServer::WarpHousingWard`
  carries the type; the connection tells them apart by the event the menu is nested in.)
* **The ward chosen is told to the client** (`ActorControlCategory::ResidentialWardChosen`, 208; Lua's
  `player:residential_ward_chosen(ward)`, sent by `ExitRange.lua` after the event ends). It is what makes the client
  jump. Bob's two tries at Mist's and the Goblet's lines (marks of 2026-12-16 on `15ad6a3` and `0b337c7`, captures
  `zone-1797445017` and `zone-1797446771`): the menu opened, a ward was chosen, the event ended, and the client sent
  no ZoneJump. The first reading of retail's exchange had left ActorControlSelf out of the listing, so the 208 wasn't
  seen and two other differences were put right instead: EventStart's flags byte (1 for this handler, 16 of 16;
  `event_start_flags`) and the condition (8, Occupied33; `CONDITION` in `ExitRange.lua`). Those are retail's too and
  stay. Tests `the_ward_chosen_at_a_zone_line_matches_retail`,
  `the_residential_menu_s_event_starts_with_retail_s_flag`.
* Not built: retail's 64-byte packet after a ward's ZoneInit (opcode 809 on 2026.11.25: the ward's number, the
  territory, the world and its name), which Kawari doesn't know.
* Nothing in it is by ward or by district: the ward is the number the client's menu answers with (0 to 29), the
  district is the zone line's or the Warp's own destination, and the landing is the line's destination pop range.
  The one table is upstream's in `ExitRange.lua`, which names each district's pop range for the skipper's and the
  aetheryte's landing from the game's own AetheryteSystemDefine values.
* The landing by a skipper or an aetheryte is upstream's one pop range for the district (`HOUSING_POP_RANGE_…`), not
  told apart as retail's are.

On `upstream-sync` the same sits on upstream's warps ([Upstream Merges](upstream.md)): the ward goes as the query of
`ToServer::Warp` to the `ExitBox` target, and the menu's ward names only its target for the connection to type.

None of it has been played.

### Building an estate hall

Upstream's: the placard (`events/placard.rs`, CustomTalk 135) sells the plot, the housing menu's permit choice opens
shop 526 as a UI event, and `BuildHousePreset {permit, plot, name}` starts CustomTalk 149 (`events/build_house.rs`),
which takes the permit, stores the exterior from the permit's HousingPreset row, sends UpdateHouse and UpdateLandData
and plays scene 0. Two things were wrong when Bob built his in Shirogane (marks of 2026-12-16):

* **The client waits for ActorControlSelf 1005 `{plot}` after the build.** It sends ClientTrigger 1104 (the plot it is
  working on, -1 for none) after BuildHousePreset, and until 1005 comes it starts no talk with anything in the ward:
  his client set the placard, the entrance, a shard and a vendor as its target and sent no StartTalkEvent for any.
  Upstream sends 1005 as the answer to 1104, and only when the plot named differs from the last; opening the permit
  menu and going to the shop had named the plot already, so the build's 1104s went unanswered. The build sends it now
  (and notes the plot, so the 1104 after it isn't answered a second time). Sapphire calls 1005 BuildPresetResponse
  and sends it from the build. Retail's client sends 1104 `{0}` at every login and 1104 `{-1}` elsewhere without any
  1005 coming back (230 captures), so it isn't an answer to every 1104.
* **Where the entrance stands.** EObj 2002737, one a plot, the plot in `args2`'s second byte. Upstream stood it at the
  translation of the plot's range (HousingLandSet's MapRange): retail's spots in the Lavender Beds ((52, 5, 132) for
  plot index 10), but 5.7 to 7.6 yalms over them in the Goblet (retail (-72, 40, -108) for plot 0, the range at
  (-72.24, 47.59, -107.70)) and 21.3 over the ground in Shirogane, out of the client's reach. `plot_entrance`
  (`server/zone.rs`) takes the HousingMapMarkerInfo sheet's spot (row: the territory, subrow: the plot) when it lies
  within 3 yalms of the range on the ground, and the range otherwise.

## Chocobo porters

A chocobo porter (a ChocoboTaxiStand, handler type 18: events `0x0012xxxx`, the stand being the low 16 bits) takes the
player along a set route to another stand, the client riding it on its own. Kawari plays it as retail did in Bob's
Chronofoil captures cc62ad94, 1fac2416 and 2528a32d (nine rides: ChocoboTaxi 25 in the South Shroud, 56 and 57 in
Eastern Thanalan; client 2026.10.16). `events/generic/Chocobokeep.lua` is the porter, `zone_connection/chocobo_taxi.rs`
the ride.

* **The first talk registers the stand**: ActorControlSelf 510 (`ToggleChocoboTaxiStandUnlock [stand, 1]`) at the
  EventStart, then scene 0 with `[1]` (flags 0x2000), whose answer means nothing; no ride. Some stands registered
  another along with them: 5 and 3 with 2, 24 with 21, 15 with 10; 4 and 19 alone. Why these isn't known, so they're
  a table in the script (`ALSO_REGISTERS`). `player:has_chocobo_taxi_stand(id)` reads the player's stands.
* **Later talks** play scene 0 with `[0]`: the menu, whose first result is the ChocoboTaxi row chosen (25, 56, 57), or
  0. `player:ride_chocobo_taxi(taxi, x, y, z, rotation)` starts the ride after the EventFinish.
* **The ride**: the fare (ChocoboTaxi's Fare) is taken from the gil slot; Condition BetweenAreas; PrepareZoning to the
  same territory with warp type 10 (ChocoboTaxi), the character hidden and flags 0x02 (`warp_appearance`); about 1.5 s
  later ActorSetPos (warp type 10, arg 2) at the route's start. Retail's starts were a few yalms from the porter and
  the same every time: stand 5 (174.14, 8.19, -52.94) facing -1.521, 15 (-432.33, -38.6, 99.95) facing 2.995, 19
  (-538.72, -0.35, -200.45) facing -0.238 (`ROUTE_STARTS`); other stands start where the player stands.
* **On the chocobo**: SetMode mounted (ActorControl 2 `[4]`), the Mount packet (mount 3, everything after it 0, to
  everyone around: `ToServer::ChocoboTaxiMount`), the online status UsingAChocoboPorter (16), and `ChocoboTaxiStart`
  (server opcode 538, [Fork opcodes](opcodes.md)): the ChocoboTaxi row and its Location column (25 and 3792350, 56
  and 3686766, 57 and 4011314). Then UsingChocoboTaxi (22) instead of BetweenAreas. Retail sent all this right after
  the ActorSetPos, before the client's FinishZoning (ClientTrigger 201 `[0, 10]`), and the Condition after it; Kawari
  sends it all as the client finishes zoning, since the ActorSetPos is a queued task.
* **On the way** the client sends `ChocoboTaxiCheckpoint` (client opcode 534: the row and the point's number, 1, 2,
  3…) every few seconds, its position updates as usual, and at the end `ChocoboTaxiArrived` (518: the last point's
  number, 13 for ChocoboTaxi 25, 11 for 56, 14 for 57). The rides took 43 s (25) and 59-60 s (56, 57). Arrivals were
  around (-196.2, 8.69, -56.6) for 25, (-539.7, -0.6, -198.1) for 56 and (-434.0, -38.5, 96.9) for 57, each a few
  yalms from the other end's porter.
* **At the end**: the online status back, SetMode normal (ActorControl 2 `[1]`), the Condition cleared.

Not sent (what they do isn't known): ActorControlSelf 263 `[1]` with the fare and `[0]` at the end, 0 `[0, 1, 0]`
with the ActorSetPos (its 236 is, since 2026-11-11), 928 `[9]`, 504 `[32]` at the start and end, 930, 253 `[0, 1]` and 260
`[0, 0, 0, 7]` at the end; and the EventFinish's result byte, 0x12 for the ride on retail (Kawari's 1).

## Map discovery

Discovered map parts are saved, sent back at login, and A Realm Reborn's field zones are revealed whole on the first
visit (see [Achievements](character-windows.md) and [Saving](saving.md)).

## The Gridania opening area

The opening takes place in a separate copy of New Gridania (territory 183) with guards and invisible walls. Accepting
**Close to Home** moves the player into the real New Gridania (132, the quest's `TERRITORYTYPE0`). Earlier attempts to
move players out of 183 at login, or to drop the guards' boundaries once the opening is done, were rolled back with
the first quest engine (`3fb25fe`); only the Close to Home move remains.

## Layer filters (the Waking Sands)

A zone's layout (its LVB) can list several layer filters (physis' "layer sets": an ID, a territory and a duty), and
each of its layers shows only under some of them (a Match or NoMatch list of keys; FFXIVClientStructs'
`FileLayerGroupLayerFilter`, `LayoutManager.LayerFilterKey`). Where the story changes a place, retail's server tells
the client which filter to use, by quest progress: ZoneInit's `transition_territory_filter_key` as you come in, and
ActorSetPos' as a quest's cutscene moves you within the zone. In the Waking Sands (Bob's Chronofoil capture afe32479
visit 0.10, 2026-10-25) it was 90338 at The Scions of the Seventh Dawn's last step and after it was done, and 90339 in
the ActorSetPos as A Wild Rose by Any Other Name (510) was accepted, and after; every other zone in the captures had 0.
Later (Bob's capture b8432613, 2026-10-27): 90339 through Lord of the Inferno (343), 90340 as A Hero in the Making
(511) was accepted (its opening cutscene's ActorSetPos), 90341 once Wood's Will Be Done (683, the Twin Adders' next
step; the other companies' 684 and 685 the same: 685's confirmed in Dags' run, Bob's Chronofoil capture c99fe374 of
2026-10-28, 90341 in ZoneInit once it was accepted and 90342 as Sylph-management was; 684 is taken to be) was accepted, 90342 as Sylph-management (513) was
accepted.
Kawari sent 0, and the client showed the people of every visit to the Waking Sands at once (Bob's screenshot of
2026-10-26: Thancred, Biggs, Wedge, Cid, Yda, Papalymo, Arenvald, Iliud and a row of soldiers in the hall).

**Back from the Wood** (746; Bob's Chronofoil captures 9df4ff01 and 3a705e18, 2026-10-30): 90342 in ZoneInit as the
player came in with it at sequence 2; its zone-entry cutscene moved it to 255, and right after the EventFinish retail
sent PrepareZoning to the Waking Sands itself (warp type 18, the character hidden, flags 0) and, 1.5 s later,
ActorSetPos where the player stood (warp type 18, arg 2) with **90343**, the key at every later visit. So the key can
also wait for a sequence (an entry's `"sequence"`). **Wrath of the Titan** (516; Bob's Chronofoil capture 44df02fc, 2026-11-03): 90343 in
ZoneInit, then, as its accepting cutscene ended, the same warp with **90344** (ActorSetPos `…12 02 e8600100…`: warp
type 18, arg 2, the key, the player's own spot). Retail did the same every time the key changed within a visit in
the captures (cc62ad94's 90339, 90340 and 90342), always that warp: a moved key only shows once
the client is warped. Kawari had no such warp (only the cutscenes that move the player anyway sent one), so the
Waking Sands kept its old layers after Back from the Wood's cutscene until the next zone-in (Bob, 2026-10-30). Now,
half a second after any event ends in a zone with layer filters (`event_finish`), the connection compares the key
for where the story is with the one the client was last given (ZoneInit, ActorSetPos: `layer_filter_shown`) and, if
it changed, warps the player where they stand as retail did (`refresh_layer_filter`); a zone change the event began
(its PrepareZoning) cancels the check, as its ZoneInit has the key.

**After the Navel** (Bob's Chronofoil captures 650dbfd8, 0fd8bce0 and 48aaf6fe of 2026-11-05, and 130088ec of
2026-11-06): **92218** in ZoneInit with All Good Things (517) at sequence 2, every time, and in the in-zone warp
(ActorSetPos warp type 1) as it moved to 3 (the layer that carries it is QST_ManFst313, 517's); **92219** in ZoneInit
and the in-zone warps with Bringing out the Dead (876) at sequence 2, on Bob's first character, the only visit after
517 in the captures. 92219's layer is QST_ManFst405's (two event NPCs, 1007629 and 1007630), a quest neither capture
had, so what brings it in (876's acceptance, or something between 517's end and 876) is a guess: the table takes it
from 876's acceptance and 92218 from 517's. Bob's second character didn't go there in these captures. The Waking
Sands' doors (0x20011-0x20013, in-zone warps) sent PrepareZoning warp type 1, then ActorSetPos with the key, and
ActorControlSelf 236 `[1]`/`[2]` and 147 `[the handler]` around them.

**After Reclamation** (Bob's Chronofoil captures 6a5244ec, 6c495fc4 and 09ecf8e7 of 2026-11-08, 689b15da of
2026-11-09): **92219** in ZoneInit with Reclamation (520, ManFst405: 92219's layer is its own) open at sequence 255,
then **92220** in the ActorSetPos (warp type 1, arg 2, to (32.3, 1.1, 0.5) in the Solar) that came with its
completion as its last cutscene ended, and in ZoneInit at the next visit. Casing the Castrum's Y'shtola (4309241)
stands under it. Retail moved the key at the completion, not at sequence 255 (reached a cutscene earlier, inside the
same event), so the entry asks for that: an entry's `completed` takes only its quest's completion. Kawari had no
92220 and kept the Solar on 92219, where nobody offers the next quest (Bob's bundle 20261111-133237: "I don't see
anyone to accept the next quest"). Kawari's 520 script completes the quest before its warp, so that ActorSetPos
carries the new key as retail's did; a character already past 520 gets it at the next zone-in or event there.

**The Black Wolf's Ultimatum** (522; Bob's Chronofoil captures da424662 and d1c46dff of 2026-11-12): **92221** in
ZoneInit with it at sequence 255, the only visits there during the quest, and at login in a later capture
(0abe6734). The table had nothing for it, so the Sands stayed on 92220 (Bob, 2026-11-15); the entry waits for
sequence 255, a visit at sequence 1 not having been captured.

**Operation Archon** (4521; Bob's Chronofoil capture 667a68c5 of 2026-11-16): 92221 in ZoneInit before it, then
**92222** in the ActorSetPos (warp type 18, after PrepareZoning to the same territory) as its accepting cutscene
ended and it went to sequence 1. `questkit chronofoil --layers --save` named it as the capture came in; the entry is
from the quest's acceptance.

**After The Ultimate Weapon** (Bob's Chronofoil capture 1277d60a, 2026-12-02, game 2026.11.25): **92224** at login,
in the ActorSetPos of Moving On's (3874) cutscene, and in ZoneInit with All Things in Time (3875) at 255 and with
It's Possibly a Primal (3877) at sequence 2: the key doesn't move through 3874 to 3877, though Bob saw the place
change on retail ("I noticed a layer shift for waking sands"). What changed is the client's doing: the people of a
layer also wait for their quests, which the client reads from the quests it knows done or underway, so the server's
part is the key (the table's, here) and the quest state (with the quests retail finishes alongside,
[Quests finished together](quests.md#quests-finished-together)). The Lotus Stand (205), where Hail to the King,
Kupo (1189) sends you from the conjurer at its door (scene 7, pop range 3877982), had key 0 and nothing spawned by
the server: Kan-E-Senna there (layout 3877984) is the zone's own, shown by the client for the quest.

**The Rising Stones (351) and the Sands after A Realm Reborn** (2026-12-02, Bob: "we have a new sub area called the
rising stones to look out for layer shifting on ... you failed to do that with the waking sands"): the table has
every key Bob's and Connor's captures name, ahead of the quests being played. The Sands: 96535 from 1191 at 255,
96536 from 1192 at sequence 2 (Urianger's cutscene: the ActorSetPos carries it, and the server warps the player where
they stand when a key changes within a visit). The Rising Stones: 96654 at the first visit (3878 at 255), 98263 as
3879 is accepted, 98264 with 3882 at 3, 98265 as it reaches 255, 98267 when 1355 is completed, 98268 with 1363 at
255, 100185 as 1448 is accepted. From there (Bob's captures 440a1109, 7e2f73f6 and 77411363 of 2026-12-15, the same in all three; each ActorSetPos warp type 18 at the spot and facing the client last reported, twelve of twelve): 100184 as 1453 is finished,
100182 as 1456 is accepted and 100183 at its sequence 2, 100813 with it at 255, 100184 again as 1457 is accepted,
100813 with 1457 at 255 and until 1460 reaches 255, which is 100186. Then (Bob's captures d0ef9593, afa76146 and 2eedad55 of 2026-12-16, the same in all three) 105602 as 52 is accepted and 105603 with 54 at sequence 2. Then (his b37aaead, 6b4e5909 and 34aed91c of 2026-12-23, the same in all three) 105605 with 3887 at 255 and through 82, and 105606 as 82 is completed (warp type 18 where the player stands, again). 105607 with 87 at 255 and with 88 and 89 open (his 7c9fbc6d, 2541c877, 19a5a856 and 5458beb9 of 2026-12-25). 110425 as 363 is accepted (an ActorSetPos where the player stands, warp type 18) and with 365 at 255 (his 837181a7, fd5c5ef8 and e3667b09 of 2026-12-31, the same in all three). 1355 is never played: retail finishes it, with 1353 and 1354, as All Due Respect
(3882) is finished. Until 2026-12-10 the server didn't, so the Rising Stones stayed on 3882's people (Yugiri,
Kasasagi, Kikyo, and a Minfilia without The Sea Rises) and the story couldn't go on (Bob's mark; [Quests finished
together](quests.md#quests-finished-together)). A key that waits for a quest like 1355 is now covered by the
`--layers` check of the quests finished together. **How a new sub-area is kept right**: `questkit chronofoil <captures> --layers
--save` on every capture as it comes in fails on a key the table doesn't give, and the keys it saves
(`layer_keys.json`, 143 observations) are replayed by questkit's tests against the table, so a later change can't
lose one; where a key's first sighting leaves a gap (no visit between two steps), the entry says so and Known Issues
lists it.

**Checked against every capture.** The key had been in two captures for three days when Bob found it missing in
game: each key until then was added by hand when a bundle showed the Sands wrong. `questkit chronofoil <captures>
--layers` reads every key a capture's server named (ZoneInit and the player's ActorSetPos) with the quests as the
character had them then (the active list, the completed list at login, each accept, update and finish after), and
asks the table for each; it fails when the table gives another key, has no entry for one, or doesn't have the
territory. `--save` keeps the observations (numbers only: `tools/questkit/questkit/data/layer_keys.json`, 77 from
the 86 captures read on 2026-11-15; 79 with capture 651981e7 the day after, 92221 both times it visits) and questkit's test suite, which CI runs on every push, checks the table
against all of them. **Captures of a quest are read with `--layers --save` when they come in**, like making its
fixtures.

Kawari reads the key from `resources/data/layer_filters.json` (`layer_filters.rs`: per territory, the last entry whose
quest has been accepted (as far as its `sequence`, if it has one) or completed (only completed, with `completed`); an
entry without a quest is the default), puts it in ZoneInit, and fills it in
any ActorSetPos to the player that has none (`ZoneConnection::send_ipc_from`). Retail picks it on its own servers, so
each part of the story's key has to come from a capture of it; a zone with more than one filter logs them and which
of its layers each shows, with their event NPCs, the first time it's loaded (`log_layer_filters`), which is how the
rest can be matched to the story. `transition_territory_filter_key` was thought to choose ambient sound.

**Where else** (every ZoneInit and ActorSetPos in Bob's 54 Chronofoil captures, 2026-06 to 2026-10, 110 zones): in A
Realm Reborn only the Waking Sands; later, territory 351 (247671, then 251230 in later captures), 433 (119936), 844
(254682), 857 (242178, 246488), 878 (243293, 244188, 244190, 244391, 251232 across visits) and 1165 (276017 as it's
entered, then 276018 to 276022 in turn within one visit, an event moving on). Which quest each goes with isn't
recorded, so they aren't in `layer_filters.json` yet. Every other zone, cities and inns among them, had 0.

## Flying and riding speed

Whether the client lets you fly in a zone is ZoneInit's `ENABLE_FLYING` (0x10). Retail sets it where the zone's
TerritoryType has an AetherCurrentCompFlgSet and the player has completed that set: 19 for every one of A Realm
Reborn's field zones, one set per field zone after that, none for the cities, inns, the Gold Saucer, Idyllshire and
duties. In all 641 ZoneInits of Bob's 69 Chronofoil captures (June to October 2026) the flag is exactly that: his
flying character's PlayerSetup has sets 1-19 and gets it in every field zone, his story characters have none and never
get it. Upstream set it in every zone outside a duty, so a character who hadn't finished A Realm Reborn could fly in
Southern Thanalan (Bob's bundle 20261031-203841). `GameData::flying_set` reads the set, `zone.rs` checks it against the
character's `aether_current.comp_flg_set`.

**How set 19 is completed**: with The Ultimate Weapon's reward (Bob's Chronofoil capture 9ba7d981, 2026-11-17,
9643.3 s), after the quest's achievement and ScenarioGuide and before the EventFinish: ActorControlSelf 164
`[2818308, 1, 0x13000000, 0, 1]`, which is an aether current ID past the currents' own (0x2B0104), the set complete,
no screen image, set 19, and the flying mounts' help. Kawari does the same in `finish_quest`
(`grant_quest_travel`, `QUEST_FLYING_SETS`: no sheet column for the quest has been found, so it's the one recorded),
sets the character's `comp_flg_set` 19, and the next ZoneInit in a field zone carries the flag.

**Riding speed with a quest**: right after it, retail sent LogMessage 1306 ("Mount speed at <place> has increased")
four times, `[46, 0]`, `[425, 0]`, `[426, 0]`, `[427, 0]`: the PlaceNames of the territories (147, 339, 340, 341)
whose MountSpeed rows (15, 25, 26, 27) name the quest (MountSpeed's Quest column: 70058), in the rows' order. Kawari
sends them for any quest the MountSpeed sheet names (`GameData::mount_speed_places_for_quest`); the client raises
the speed itself from the quest's completion.

The client works out riding speed itself, from the zone's MountSpeed row; the Mount packet carries nothing about it
(Kawari's are byte for byte retail's: the mount, then a 1 or 0 and the chocobo's barding). The speeds the client
reported (UpdatePositionHandler, Southern Thanalan) were about 1.5 times running speed for the story characters on
retail (both mounts, three captures), 3.2 times for the flying character in A Realm Reborn's zones, and 2.2 times on
Kawari with the flag wrongly set: the flag seems to have put the client on a faster speed. With the flag as retail's,
the speed should be too; not yet checked in game.

## Flight, swimming and getting off

What the client says of these, and retail's answers (every use in Bob's and Connor's Chronofoil captures), are in
`zone_connection/movement.rs` since 2026-12-28; before, the server ignored all but the dismount.

* **Client trigger 616**, off the ground: the condition InFlight (47), 626 of 687. It ends with the first move that isn't
  flying (the animation type's 0x01 gone), within 0.1 s in 520 of the 541 that ended on a move, some 2.3 s
  later in the other 21. What the client does with the condition isn't known: it flew without it here.
* **608**, into the water: off the mount if they rode in (as a dismount: SetMode 1, the conditions, 930 with the landing),
  the weapon away (ActorControl 0 `[0, 0, 1]`), Swimming (50), and with a companion out ActorControlSelf 263 `[1]` (it
  goes in and its clock stops, as for a ride). **609**, out: the condition cleared, 263 `[0]`, CompanionUpdate and
  SetPetParameters, and the companion comes out again.
* **Someone else's dismount** (`ActorDismounted`) put everyone near them off their own mount on the server: it's only the
  one who got off now. And one who got off is no longer shown riding to players who come later.

## Weather

Kawari forecasts weather like the client (WeatherRate's chances against a roll for each 8 Eorzean hour window,
`weather_target`): in integers with wrapping shifts and a strict `<`, which matched retail's natural weather in 261 of
262 zone-ins and 423 of 425 changes in Bob's Chronofoil captures (the rest were scripted duty weather). The old float
version was only exact to 128 s at today's times and used `<=`, and disagreed 8.6 % of the time. Out in the world the
weather now moves on at each 1400 s boundary (retail: 161 of 161 within 3 s), sent as WeatherId with retail's 20 s
fade; before, an instance kept the weather it started with. (Retail also re-sends the weather as a WeatherId after
every zone-in; Kawari doesn't.) EorzeanTimeOffset was never sent on retail: clients work Eorzean time out from the
server's.

## Dead out in the world

Whoever dies outside a duty and takes "Return" goes to their **home point** (since 2026-12-24). Retail, Bob's Chronofoil
capture 4178e9bd: he died twice in the Central Shroud and both times client trigger 200 (AcceptRevive, 8) was answered
with PrepareZoning to 132, New Gridania, his home point's city: warp type 8, FadeOut, fade 1, effect 113, flags 0x0A
(0x02 in a duty, where it's the same territory: four more in his captures), then a ZoneInit there. Kawari treated the
world as a duty and put him at its entrance; 155 has none, so at a random spot of it ("what did I revive here").
`Instance::is_open_world`, `FromServer::ReviveAtHomepoint`, `ZoneConnection::revive_at_homepoint`; it costs nothing and
isn't offered to the party. In a duty it's the starting point as before.

**Back at full HP, and told so.** Every packet with HP and MP counts as the last sent (`Instance::last_hp_mp`), the
StatusEffectList too: a fall's death went out in one that wasn't, so at the return the server took his HP for unchanged,
sent nothing, and his client stood at 0 HP and 0 MP. The same hid any change back to the number last sent by
UpdateHpMpTp. Test `one_who_fell_to_their_death_is_sent_their_hp_when_back`.

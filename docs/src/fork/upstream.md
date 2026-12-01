# Upstream Merges

Upstream Kawari (redstrate's, on Codeberg) is merged on the branch **`upstream-sync`** from the remote `codeberg`
(`FrameEnder/Kawari-upstream`, a GitHub mirror of it), tested there, and goes into `master` and `test-pending` only
with Bob's OK. This page says how a merge is done and what each one changed in the fork.

## How

1. `git fetch codeberg`, then on `upstream-sync` (brought level with `master` first) `git merge --no-ff
   codeberg/master`. The conflicts are resolved by hand, one by one: what upstream changed and what the fork changed in
   each are both read first.
2. Where upstream reworked something the fork had built on, **the fork's code moves onto upstream's structure**, and
   the fork's behaviour is kept inside it; where upstream removed something the fork's recorded behaviour still needs,
   it stays, with a comment saying why. The list below is what a later merge has to know.
3. The checks: `cargo check --workspace --all-targets`, the world's and the core's tests, `questkit lint`,
   `lua-syntax`, `battle-sim`, `duty-sim`, `replay`, questkit's own tests, `tools/ci/check-changes.sh`.
4. Nothing of a merge counts as working until Bob has played it: "Untested" below is the list to play through.

## 2026-12-01: upstream through `fafc3f01f`

88 commits since `16ecb8c9f` (2026-11-10): housing (wards, placards, estates kept in the database, the residential
ferries), instances found by an `InstanceQuery`, teleporting cleaned up, the zone safety check, `ClientId` gone from
most `ToServer` messages, `on_talk` given the connection, Lua tasks that only sent a message folded into
`LuaTask::ToServer`, `serde_derive`, newer dependencies, GameData's sheets read in parallel, upstream's documentation
rearranged. 161 conflicts in 40 files.

### Taken as upstream has it

| Upstream's change | What it meant for the fork |
|---|---|
| **`InstanceQuery`** (`server/instance.rs`): an instance is found by its territory and a query (public, unique, instanced content, a house, a ward); `Instance::new(zone, query, …)` sets a duty's director up itself (`setup_instance_for_content`). | The fork's duty setup (the wait for the opening, `content/lib/Dungeon.lua`, `content/cfc_<id>.lua`, the loot rule, the Echo, the item level sync and minimum) is in upstream's `setup_instance_for_content`. What needs the zone's objects (the event NPCs given to the director, the entrance circle and the map effect barriers sealed) runs after `Instance::new` has made them: `Instance::finish_content_setup`. `Instance::content_settings` is upstream's method, no longer a field. |
| **Queued tasks** in `server/task.rs`; `Instance::queued_tasks`. | The fork's task kinds (`SendDefeated`, `Captured`, `QuestEventAction`, `EventItemOnGround`, `WalkToCaster`, `ActionLanded`, `MountArrives`, `EffectResultLands`, `SheatheWeapon`, `FateState`, `LeapTo`…) moved there with upstream's. `WarpToPopRange` carries the zone. |
| **Zone changes by actor**: `begin_change_zone`, `change_zone_warp_to_pop_range`, `change_zone_warp_to_entrance`, `do_change_zone` take the actor, a territory (no longer optional) and a query; `FromServer::ChangeZone` carries the position, rotation and `LuaZone`. | The fork's `warp_appearance` (what PrepareZoning hides for Teleport, Return, a ticket, a porter) is in upstream's `begin_change_zone`. A warp within a zone stays in the instance the player is in, which is now upstream's rule too. `handle_zone_change` reads the zone, weather and duty from the `LuaZone`. |
| **Teleports**: `get_aetheryte(id)` tells a housing aethernet row by its number; `ToServer::WarpAetheryte` and the `housing_aethernet` flag are gone, a teleport is a `WarpPopRange`. | `ToServer::WarpPopRange` and `MoveToPopRange` keep the fork's warp type. Lua: **`player:warp_aetheryte(id, teleport)`** (was `(id, housing, teleport)`); the Teleport action passes `true`, and pays first, also for an estate. |
| **`old_location`** (`ZoneConnection`): where the player was before an instance, kept at the zone change. | The fork's `old_zone_id`, `old_position`, `old_rotation` are gone. A quest battle's instance is a unique one, which upstream's rule doesn't keep a location for, so `join_quest_battle` keeps it; `EXIT_AFTER_WIN` and `SetDutyExit` write it. `ZoneConnection::leave_location` gives it, or zone 0 (the server's safe area) with a warning, where upstream unwraps. A logout or autosave in a quest battle saves the old location (`in_instance_to_leave`). |
| **`LuaTask::ToServer`**; `finish_event(nested_args)`; `resume_event(HandlerId, …)`; `on_talk(…, connection)`; `LuaEventHandler::new(…, args2, database)`; event objects' base IDs cached on the connection as they're spawned. | The fork's handlers and scripts follow. The map's own event objects (aetherytes and shards, never spawned) keep their base IDs on the zone (`Zone::cached_eobj_base_ids`), looked up after the connection's. |
| **`InventoryActionAck`** as a struct with `InventoryActionAckAction`; `InventoryTransactionFinish` with `packet_count`. | `send_inventory_ack` takes the action (`General`, 7, or `Discard`, 6: the fork's `INVENTORY_ACTION_ACK_GENERAL` and `_SHOP`). The gearset's and the mender's finishes give the count upstream's byte holds (the same bytes as before). `ItemOperationKind` keeps the fork's kinds, with upstream's `EquipGearset` (+19) and `UnkShop` (+118) added. |
| **GameData** reads its sheets in parallel (`GameData::new().await`) and keeps more of them. | The fork's three (Materia, ItemFood, ContentMemberType) are read with them; what the fork reads on demand still is. |
| Renamed: `UnkClassRelated` → `PlayerClassInfo`, `UnkContentFinder` → `ClearContentFinder`, the housing packets. Removed Lua: `player.gil`, `player.id`, `GAME_DATA:find_eobj_base_id`. | No fork script used the removed ones. |

### Kept differently from upstream, and why

* **A duty is always a new instance** (`WorldServer::create_instance_for_content`). Upstream finds one by its query,
  which puts a second party asking for the same duty with the same settings into the first party's run.
* **`event_handler_id`** stays on the connection (upstream removed it): the retainer's and the companion's naming
  answer the current event from where the event list isn't at hand.
* **`teleport_reason`** stays, and `ToServer::ZoneIn` carries whether the connection was teleporting: upstream reads
  the landing's 110 from the actor's teleport query, which the actor made for the new zone no longer has, and an
  aetheryte ticket never had.
* **`Instance::content_finder_condition_id`** and `LuaZone::content_finder_condition_id` stay: a quest battle has a
  duty of its own (Trial by Wind's 349) though its instance isn't instanced content, and ZoneInit names it.
* **A nested event's end** reaches a script without upstream's `onNestedEventFinished` as before, `onReturn` with scene
  255; Rust handlers the same (the trait's default). Scripts with the function get upstream's call.
* **`on_talk_connection`** (the fork's, for handlers that answer from the connection before any scene) is still asked
  first.
* **`Warp.lua`**: the fork's (WarpCondition's talks, the fare, the airship's cutscene, the event ending after the
  warp's PrepareZoning) with upstream's housing menu. Upstream opens that menu for every warp with a success talk; the
  fork asks whether the warp's territory is a housing ward (`warp_info`'s `residential`), since Aleport's ferry and
  the lift to Chocobo Square have success talks too.
* **Flying** in ZoneInit by the zone's aether currents (upstream: everywhere outside duties); ZoneInit's position,
  festival phases and layer filter key; `cleanup_dead_instances` keeping an instance whose navmesh is being made.
* **`EffectsBuilder:execute_combo`** stays (upstream removed it as unused; the fork's weaponskill scripts use it), and
  `GameData::get_intended_use`.
* **The database.** Upstream changes its first migration in place (`volatile.query`, five house tables), which a
  database already made never runs again. `database::catch_up_with_current_world` adds what's missing as the database
  is opened ([Saving](saving.md#upstream-changes-its-schema-in-place)).

### Upstream's behaviour that is new here

* **The zone safety check**: a zone change that asks for a territory with a ContentFinderCondition, a house or a ward
  without saying which instance (`!teri`, a script's `change_territory`) is turned to New Gridania
  (132) with "Moved you to a safe area to prevent a crash!". Duties and quest battles make their instances themselves
  and aren't affected, and none of the 24 territories the fork's scripts change to is one (TerritoryType, read through
  the harness on 2026-12-01).
* A private area (an inn, a barracks, an opening) is a unique instance each time, as before; a character saved in one
  before this merge has no query saved and comes back into a public one once.
* Owned housing is read from the database: upstream's demonstration apartment and houses are gone.

### Untested in game

Everything above: none of it has been played. First: logging in with a character made before the merge; a Duty Finder
duty alone and its exit; a quest battle, its loss, its win and a logout inside it; Teleport, Return, an aethernet
shard, an aetheryte ticket (the landing's animation); a lift and Aleport's ferry (`Warp.lua`); a shop's purchase and
sale; a gearset; the mender; a residential ferry and a ward (upstream's housing, new here).

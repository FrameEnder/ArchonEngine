# Saving and connections

When a character's progress reaches the database (`world.db`), and what happens when a connection drops.

## When the server saves

| When | What is saved | Where |
|---|---|---|
| **Every 30 s** while in the world (`AUTOSAVE_INTERVAL`, `main.rs`) | Everything logging out saves (`commit_player_data`), including playtime, but the player stays online. | `ZoneConnection::autosave()` (`zone_connection/mod.rs`) |
| Zone change | Only the volatile row: zone, position, rotation (as upstream). | `zone_connection/zone.rs` (`commit_volatile`) |
| Class/job change | Class levels and inventory. | `zone_connection/stats.rs` (`commit_classjob_and_inventory`) |
| Logout (graceful or forced) | Everything; marks the player offline; adds the session to playtime. | `begin_log_out()` |

Inside an instance (condition `BoundByDuty`) autosave and logout save the zone and position the player **entered from**,
so they never log back into an instance that's gone.

Saving everything on zone change was tried (`d543ce9`) and coincided with zone changes loading forever; it and the
"zone + quests" save that replaced it (`4070c7c`) went away with the quest rollback (`3fb25fe`). The 30-second
autosave covers quests and everything else.

## Dead connections

A connection that drops without closing (network gone, PC off) never reads 0 bytes, so upstream waited on it forever:
the player was never logged out or saved until the server stopped. The zone connection now drops itself after
**60 s of silence** (`DEAD_CONNECTION_TIMEOUT`, measured from the last keep-alive). The client pings every ~10 s even
on loading screens. Dropping logs the player out normally (forced logout), which saves them.

Worst case after a sudden disconnect: the last ≤30 s of progress is lost.

## Message queues

Each zone connection has a message queue from the server. It used to hold 64; when full, every send failed and the
server silently removed the player from the world (monsters froze, nothing could be attacked until relog). Zone and
chat queues now hold 4096; a full queue drops that one message with a warning, and only a **closed** connection gets
the client removed. Removals are logged.

## Playtime

* `playtime_at_login` is set from the database at login; `playtime_minutes()` = that + minutes since login.
* Autosave, logout and `/playtime` all use it, so a session is never counted twice.
* Because autosave writes `time_played_minutes`, ArchonEngine ControlPanel's play coins (earned from playtime) keep up
  while people play. See [ArchonEngine ControlPanel](kawari-web.md#shop).

## Upstream changes its schema in place

Upstream keeps one migration, `current_world`, and edits it when its schema changes (2026-11: `volatile.query`, where
an instance's `InstanceQuery` is saved, and the tables `house`, `house_exterior`, `house_interior`, `house_ban_list`
and `house_shared_tenants`). Diesel has run `current_world` on an existing `world.db` already and never runs it again,
so the merged server read a column the database didn't have, and no character's volatile row would have loaded.
SQLite adds no column "if it isn't there", and a new database gets them from `current_world`, so a migration of the
fork's can't add them either.

`database::catch_up_with_current_world` (run after the migrations as the database is opened) reads `current_world`'s
`CREATE TABLE`s, makes the tables the database doesn't have and adds the columns it doesn't have, empty (`''` for
text, 0 otherwise), and logs what it added: "The database was made before upstream changed its schema: added …". What
reads such a column takes the empty value as its default (`InstanceQuery`: a public instance). It does nothing on a
database that's up to date, and the next change upstream makes in place needs nothing new. A key column can't be
added (it says so in the log). Test `a_database_from_before_upstream_s_schema_change_catches_up`.

## Other things saved by the fork

New columns come as migrations in `servers/world/migrations/`. **Each needs its own version**: Diesel takes the part
of the folder name before the first `_` as the version and runs each version once, so two `update-2026-10-16_…`
folders count as one (add `-2`, `-3`… for more on the same day). `database::migration_tests` catches it.

* **Map discovery**: each map part the client discovers is set in the character's discovery bitmask (Map sheet
  `DiscoveryIndex`/`DiscoveryArrayByte` say where), saved in `unlock.map_discovery` (migration
  `update-2026-10-14_map_discovery`, size `MAP_DISCOVERY_BITMASK_SIZE` in `constants.yml`) and sent in PlayerSetup.
* **Achievement counters** (`unlock.achievement_counters`, migration `update-2026-10-16-3_achievement_counters`); see
  [Achievements](character-windows.md).
* The **adventurer plate** as the client saved it and when (`volatile.adventurer_plate`,
  `volatile.adventurer_plate_saved`; migrations `update-2026-10-16-2_adventurer_plate`,
  `update-2026-10-20_adventurer_plate_saved`); see [Adventurer Plate](character-windows.md#adventurer-plate).
* **Achievements** (`unlock.achievements`, `unlock.achievement_history`) and the **adventurer plate's portrait**
  (`volatile.portrait`), migration `update-2026-10-16_achievements_portrait`; see
  [Achievements, Portraits and Recommendations](character-windows.md).
* **Gear swapped from the main inventory** goes to the Armoury Chest, as the client expects (they used to disagree,
  and the piece was lost on next login).

## Reading a saved inventory

The inventory is one JSON document (`inventory.contents`). Upstream read it with `serde_json::from_str(...)
.unwrap_or_default()`: a document that didn't parse as it stood (a container without its `kind`, a field of the wrong
shape, written by an older build or by another tool) came back as an **empty inventory**, silently, and the next
autosave wrote that over everything the character had. `Inventory::from_json_lenient` (`inventory/mod.rs`) reads it
as it stands when it can; otherwise it lays the document over an empty inventory (objects key by key, arrays index by
index, so only what's missing comes from the empty one) and, if that still doesn't read, takes it field by field,
keeping every field that reads and logging an error naming the ones that don't. A missing field with a serde default
(the saddlebag, the glamour dresser) never needed this.

## Editing a character from outside

The server keeps a logged-in character in memory and saves over the database every 30 s and at logout. So anything that
edits `world.db` directly (ArchonEngine ControlPanel's gil purchases, Quest Lab's character setup) must only do it while
the character is **logged out**. Mail is the exception: the server reads the `mail` table each time the mailbox opens.

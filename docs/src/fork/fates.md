# FATEs

Upstream's FATEs (`servers/world/src/server/fate.rs`): each public zone runs up to five of the FATEs its layout has
ranges for, picked at random, each for 15 minutes; a FATE's script (`resources/scripts/fates/<id / 100>/…_<id>.lua`,
found by the number at the end of its name) says in `onSetup` what it brings out. A FATE without a script runs with
nothing in it. `!fate <id>` starts one where the GM stands. Rewards are in [Level Sync](level-sync.md#fate-rewards).

Scripted: 120 and 603 (upstream's test scripts) and, from retail, **586** (a boss) and **555** (enemies to defeat).

## A boss FATE (`fate:spawn_boss(layout ID)`)

FATE 586, Outer La Noscea, from Bob's Chronofoil capture 651981e7 (2026-11-16): the whole FATE, Bob alone on it (all
121 of his hits on FATE enemies in the capture were on its one enemy).

| When | Retail |
|---|---|
| start | FateInit (ActorControlSelf 2353) `[586, 1]`, UnkFate (start time, 900 s), 2356 `[586]`, 2353 `[586, 4]`, UnkFate again, 2353 `[586, 4]`, 2370 `[586]` |
| 0.3 s | the enemy's SpawnNpc: BNpcBase 2153, BNpcName 1524, level 44, 20240 HP, layout 4306103, at (82.6, 55.5, -467.7), display flags 0x40000, FATE 586 |
| every 1.33 s | FateUpdate (2364) `[586, progress]`, changed or not: 229 of them in the 306 s it lived, 44 at 0 before Bob's first hit |
| the enemy dies | its Defeated 2.0 s later; 0.1 s after that 2353 `[586, 5]`; 1.0 s later `[586, 7]` and `[586, 10]`; 6.5 s later `[586, 0]` |
| 24 minutes after its start | it began again (the next time it came up) |

**Progress is the health the enemy has lost**, in whole percent, rounded down: each FateUpdate against the enemy's
health at that moment is exact for 210 of 229 and one above for 19 (a hit's result a moment ahead of the health
seen).

Kawari: `fate:spawn_boss` spawns the enemy as `spawn_bnpc` does (from the zone's battle NPCs, here drop-in layer
`FATE_00586` in `sea_s1f6_planmap.json`, `nonpop`) and marks it the FATE's boss (`FateInstance::boss`).
`fate::boss_tick` tells its progress every `BOSS_PROGRESS_EVERY` (`boss_progress`), and at once when it falls: 100,
then `QueuedTaskData::FateState` with 5 after 2.1 s, upstream's `EndFate` (7, 10, the rewards, the next FATE) after
3.1 s and `FateState` 0 6.5 s later. A FATE that ends with its enemies still standing (out of time) takes them with
it (`EndFate`): before, a FATE's enemy stayed for good.

**The enemy** (timeline `Fate586Boss_2153`): auto-attacks (870) 3 s apart for 136; 720, a 2.2 s cast on an area,
every 10.6 s, 430 the three times of nineteen it landed on Bob; 429, a 1.2 s cast giving itself status 207 (100) for
30 s, five times, 34 to 63 s apart.

Not from the capture, so as upstream has it: the start's packets (Kawari's own order), what the client is sent
when the time runs out, and the rewards (gold's EXP and gil for whoever fought it). FATE 588 finished twice around
Bob in the same capture (its progress in steps of 8 or 9, the same four states at each end); he didn't fight in it,
so it has no script.

Test: `a_boss_fate_follows_its_boss_s_health`.

## Enemies to defeat (`fate:defeat_enemies(total, standing, scatter)`)

FATE 555, Southern Thanalan, from Bob's Chronofoil capture 76e7c0c8 (2026-12-19): the FATE twice with Bob alone on
it, once out of time with fourteen of fifteen defeated and once completed, and its return in between.

| When | Retail |
|---|---|
| start | ActorControl 2353 `[555, 1]` (to everyone, not ActorControlSelf), UnkFate (start time, 900 s), 2356 `[555]`, ActorControl 2353 `[555, 4]`, FateUpdate 0, UnkFate again, ActorControlSelf 2353 `[555, 4]`, 2370 `[555]` |
| 3.1 s | five SpawnNpcs: BNpcName 2332, level 43, 1891 HP, display flags 0x40000, FATE 555. Two of layout 4492735 and one of 4492745 (BNpcBase 2390), two of 4492739 (BNpcBase 2391) |
| every 1.33 s | FateUpdate (2364) `[555, progress]`, changed or not: 552 of them, 1.3 to 1.4 s apart |
| one is defeated | its Defeated 2.0 s after its fall, as any enemy's; the progress is up at the next FateUpdate **after the Defeated** (fell at 1002.70 s, FateUpdates of 0 at 1003.24 and 1004.57, Defeated at 1004.70, 6 at 1005.91) |
| 5.1 to 5.5 s after its Defeated | another of the same layout (20 times), 9.3 yalms at most from the middle of that layout's spawns, facing as the layout does. Not once fifteen had come: the last five defeated had none (both runs: ten followers) |
| the fifteenth is defeated | 0.08 s after its Defeated 2353 `[555, 5]`; 0.5 s later FateUpdate 100, the last; 1.15 s after the Defeated `[555, 7]`, the quest's notice and update (below), FateLevelSynced 0, the EXP, gil and seals, RemoveFateContext (2357), `[555, 10]`; 6.5 s later `[555, 0]` |
| 900 s after its start, not completed | 2353 `[555, 6]`, `[555, 8]`, FateLevelSynced 0, RemoveFateContext, `[555, 10]` within 0.2 s; `[555, 0]` 1.3 s after the 6 and the enemy still standing deleted 0.2 s after that. No FateUpdate after the 6 |
| 387 s after it failed | it began again |

**Progress is the share defeated**, in whole percent, rounded down: 6, 13, 20, 26, 33, 40, 46, 53, 60, 66, 73, 80,
86, 93, 100 for the fifteen, both runs.

Kawari: `fate:defeat_enemies` (`FateHorde` in `server/fate.rs`) brings out one enemy for each layout ID of `standing`
`HORDE_COMES_AFTER` after the FATE begins (`QueuedTaskData::FateBringOut`, `fate::bring_out`: the zone's battle NPC of
that layout, here drop-in layer `FATE_00555` in `wil_w1f4_planmap.json`, `nonpop`, put within `scatter` yalms of its
spot, evenly over the disc and on the floor there: `scattered`). An enemy's fall queues `FateDefeat` for when its
Defeated goes out (`DEFEATED_DELAY`); `horde_defeat` counts it, queues another of its layout `HORDE_REPLACED_AFTER`
later while fewer than `total` have come, and with the last queues the end: state 5 after `HORDE_ENDING_AFTER`,
upstream's `EndFate` after `HORDE_ENDED_AFTER`, state 0 `FATE_GONE_AFTER` later. `horde_tick` tells the progress
every `BOSS_PROGRESS_EVERY` as a boss FATE's is, its 100 once.

**The enemies** (timelines `Fate555_2390` and `Fate555_2391`; 30 fights, 13 to 35 s each): 2391 auto-attacks (870)
3.0 s apart for 88, uses 717 (116) first 3.6 to 11.3 s in and about every 14 s, and 718 (43.5) once, 3.3 to 23.6 s
in; 2390 auto-attacks (871) for 86.5, casts 866 around itself (2.2 s; 254) first 1.9 to 7.5 s in and 9 to 14 s
apart, and uses 722 (116) from 3.6 to 20.7 s in, 9 to 19 s apart. Each of them yelled once in its fight (NpcYell
1983, 1984 or 1985 under BNpcName 2332, 24 yells): not built, see [Known issues](known-issues.md).

## How a FATE ends

Twelve ends in the same capture (FATE 555's two and ten others' around Bob, all out of time):

* completed: 2353 `[fate, 7]`, then for those in it their quests' updates, the unsync (FateLevelSynced 0) and the
  rewards, then RemoveFateContext, `[fate, 10]`, and `[fate, 0]` 6.5 s later (586 and 588 before);
* out of time: `[fate, 6]`, `[fate, 8]`, the unsync, RemoveFateContext, `[fate, 10]` at once, then `[fate, 0]`: 1.1
  to 30 s later (1.3 s for 555, the only one with a player at it).

Kawari sent 7 and 10 for both, no RemoveFateContext, and the unsync and rewards after the 10. `EndFate` now sends
retail's for each, in that order; a failed FATE's
state 0 follows `FAILED_GONE_AFTER` later and its enemies leave after `FAILED_ENEMIES_LEAVE_AFTER`
(`QueuedTaskData::FateEnemiesLeave`), not at once.

Also put right there: a FATE completed before its 15 minutes still had the time limit's `EndFate` waiting, which
began one more FATE in the zone when it came (and would have ended the same FATE's next run early). An `EndFate`
drops the others waiting for its FATE, and one that finds no FATE begins nothing.

## A FATE that comes back (`fate:returns_after_failing(seconds)`)

FATE 555 began again 387 s after it failed. The ten other FATEs that failed around Bob didn't, in the 254 to 728 s
the capture had left for each, so it isn't every FATE's rule; 555 is one a quest needs. A FATE's script can say it:
`EndFate` queues `QueuedTaskData::ReturnFate`, which begins it again unless it already runs, and doesn't fill its
slot with another FATE meanwhile. How soon 555 comes back after it's **completed** isn't in the capture (Bob left the
zone 47 s after); then it's upstream's: another FATE of the zone at random.

## Quests that want a FATE completed (`onFateCompleted(fate_id, player)`)

The Rise and Fall of Gentlemen (1204) wants FATE 555 completed (its `FATE0`). In the capture its EventNotice and
UpdateQuest came in the same instant as the FATE's state 7 (1300.51 s), ahead of the unsync and the FATE's own
rewards. Kawari: as `EndFate` sends a completed FATE's 7, each player who helped defeat its enemies
(`fate_participants`) gets `FromServer::FateCompletedBy`, and every active quest of theirs with an `onFateCompleted`
hears of it (`ZoneConnection::on_fate_completed`). Whether retail asks for more than being in it (a medal, a share of
the damage) isn't known: Bob was alone on it.

Tests: `a_horde_fate_counts_its_enemies_as_they_are_defeated`; questkit's `FateStepTest` and fixture `1204.json`.

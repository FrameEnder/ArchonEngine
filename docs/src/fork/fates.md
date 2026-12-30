# FATEs

Upstream's FATEs (`servers/world/src/server/fate.rs`): each public zone runs some of the FATEs its layout has ranges
for; which and when is [retail's](#which-fates-a-zone-has-and-when) since 2026-12-30. A FATE's script
(`resources/scripts/fates/<id / 100>/…_<id>.lua`, found by the number at the end of its name) says in `onSetup` what it
brings out. A FATE without a script runs with nothing in it. `!fate <id>` starts one where the GM stands. Rewards are in
[Level Sync](level-sync.md#fate-rewards).

Scripted: 120 and 603 (upstream's test scripts) and, from retail, **586** and **493** (a boss) and **555** (enemies to
defeat).

## Which FATEs a zone has, and when

Upstream picked five of the zone's at random, and another the moment one ended. Bob's four captures of 2026-12-30
(f43b9eba, d38c4cc8, 5d259554, 7ec954a9: three hours of Coerthas Central Highlands nearly on end) show retail's way, and
all 250 captures (140 hours in 23 zones, 2,834 FATEs appearing) say the same:

* **A zone's FATEs are in groups that take turns.** Each group has a place for one FATE. Coerthas has eight groups, so never
  more than eight FATEs. 498 and 499 took turns for the whole three hours, and 500 and 508 beside them; bigger
  groups go in no order that was found. The next isn't the same FATE again (11 times of 1,136, some of which may have had
  one between that wasn't seen), unless the group has no other: 555 in Southern Thanalan is alone in its, which is why
  it began again 387 s after it failed.
* **A place is empty for some minutes between two**: a tenth of the 1,136 gaps under 0.5 minutes, half under 4.1, nine tenths
  under 7.4.
* **A FATE runs 900 s**, but for 22 of them: 1,800 s for most (507), 600 for some, 3,600 for 195 and 300 for 898.
* **One whose start NPC nobody talks to is gone after 600.0 to 600.1 s** (268 of them): RemoveFateContext, its state 10 and,
  0.1 s later, 0; no 6 or 8.

The Fate sheet doesn't say which FATEs share a group. `questkit chronofoil <captures> --fates` works it out
(`chronofoil_fates.py`): two of a group are never there together, so those that never were are put together, the likeliest
to have met first, as long as the group they make was seldom empty for more than eleven minutes. What is left over in a
zone shares one group with as many places as were ever taken at once (818's five have two). It writes
`resources/data/fate_groups.json` (rows only), for each zone watched an hour or more.

Kawari (`fate_schedule.rs`, 2026-12-30): `Instance::fate_groups`, filled as the zone is set up, three places in four with
a FATE from the first. `EndFate` leaves the FATE's place empty (`fate::leaves_its_place`) and queues
`QueuedTaskData::NextFate`, which brings another of the group (`fate::next_of_group`). A zone without captures has one
group of all its FATEs with upstream's five places. In one with them, a FATE that never came is left out (155's 709 is an
Easter's of 2014 by its layer's name). Before, a FATE waiting for its start NPC waited for good, and kept its place.

Tests: `fate_schedule`'s three, `another_fate_of_the_group_takes_the_place`, `a_fate_nobody_begins_ends_after_ten_minutes`;
questkit's `FateGroups`.

## How the client hears of a zone's FATEs

From retail (Bob's capture 76e7c0c8: four zone-ins with 2 to 7 FATEs each, FATEs appearing while he stood in
the zone, FATE 555 ending twice). Built 2026-12-20; before, Kawari sent everything at zone-in, all as
ActorControlSelf, and answered nothing (the client asked anyway: five ClientTrigger 810s unanswered as Bob came
into Southern Thanalan on `d4f07d2`).

| When | Retail | Kawari |
|---|---|---|
| Coming into a zone | with the ZoneInit, ActorControlSelf 2356 `[fate]` for each FATE there, nothing more (and 2351 `[actor, 1]` for a FATE's start NPC) | `fate::fate_listed` |
| 2 to 3 s later the client asks | ClientTrigger 816 (no values, nothing in answer), then 810 `[fate]` for each | `RequestFateStates`, `RequestFateState` |
| The answer to each 810, 0.07 s later | the FATE's times if it runs (the 24-byte `UnkFate`: row, start, 900), ActorControlSelf 2353 `[fate, state]` (4 running, 3 waiting for its start NPC), 2359 for one that waits, 2370 `[fate]` | `fate::fate_state_answer` |
| A FATE appears | **ActorControl** 2353 `[fate, 1]`, its times, ActorControlSelf 2356, ActorControl 2353 `[fate, 4]` (or 3, then 2359), within 0.1 s; the client asks with an 810 and is answered as above | `fate::fate_appears`; a FATE that runs from the first has its start time before it is announced (Kawari's first times packet had none) |
| Its state changes (5 and 7, 6 and 8, 10, 0) | ActorControl 2353, not Self | `fate::tell_fate_state` |
| Leaving the zone | ActorControlSelf 2357 `[fate]` for each | not sent (the client drops them with the zone) |

Not built: 2351/2352 (a start NPC told of and taken away at zone-in and zone-out; upstream sends its 2359 in the
answer and the appearing, as retail does there).

## Who is in a FATE: its level

A FATE has a highest level (the Fate sheet's ClassJobLevelMax; 50 for FATE 555, whose enemies are 43). A player
above it has no part in the FATE until they sync ([Level sync](level-sync.md)): Bob at 53 synced to 50 on retail,
and at 51 on Kawari is asked to as well, which is retail's rule (his mark of 2026-12-20 took 51 to be within its
range; the sheet's maximum is 50, and the server syncs only those above it).

What the mark is right about: until he had synced, the zombies were on him (one for 12 s, four auto-attacks).
On retail, at 53, he stood 5 to 8 yalms from four of them for 6.4 s untouched, and two were on him 1.1 and 2.1 s
after he synced without his touching them. Built (`fate::beyond`, `beyond_fate`; `FateInstance::max_level`):

* a FATE's enemy doesn't notice a player whose level is above its FATE's maximum (their synced level once synced),
  in `npc_behavior`'s noticing, next to the general rule for players 9 levels over an enemy;
* an action of such a player on a FATE's enemy is refused (`action::rejection`, LogMessage 579). Retail's client
  doesn't send one, so what its server would answer isn't known.

The capture alone doesn't tell this rule from the general one (53 is ten over 43); that a FATE's enemies leave
anyone over its level be until they sync is taken from how the game is known to behave and from Bob's mark.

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
when the time runs out, and the rewards (gold's EXP, with the Armoury Bonus
since 2026-12-27, and gil for whoever fought it). FATE 588 finished twice around
Bob in the same capture (its progress in steps of 8 or 9, the same four states at each end); he didn't fight in it,
so it has no script.

**Those who fight it are told each percent as it goes** (2026-12-30): a `FateStatus` (`4a02 pp 01`) with every percent the
boss loses, 1 to 100, 0.4 to 0.8 s after the hit, besides everyone's FateUpdate every 1.33 s; and `FateTakingPart` once, with
the boss's Defeated, 2.0 s after the last. FATE 586's in capture 651981e7 were missed until FATE 493's in 7ec954a9 showed
the same. Kawari sent a boss FATE's fighters neither, and FATE 555's client had shown no progress without them
(`fate::boss_news`, `fate::tell_taking_part`.)

**FATE 493**, Coerthas Central Highlands (Bob's capture 7ec954a9, 2026-12-30, he and one other): BNpcBase 2160, BNpcName 1530,
layout 4308046, level 40, 16138 HP, 59 s of fighting. Auto-attacks (870) 3.0 s apart for 112; 936 for 145 at 7.1, 13.8, 32.5 and
41.7 s; 937, a 2.2 s cast, at 22.5 and 48.5 s for 345 (timeline `Fate493Boss_2160`, drop-in layer `FATE_00493`).

Tests: `a_boss_fate_follows_its_boss_s_health`, `those_who_fight_a_boss_fate_are_told_each_percent`.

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
apart, and uses 722 (116) from 3.6 to 20.7 s in, 9 to 19 s apart.

**They pose** (2026-12-19, after Bob's marks on the first build: "aren't doing their pose animations", "no dialogue
pop ups ... randomly for each dapper zombie during combat"). Two things in retail's packets:

* Their SpawnNpc names **Behavior 30344** (the u16 after the resource points; Kawari's had 0). The client plays a
  Behavior row's idle animations by itself. The drop-in's three have it (`"behavior": 30344`.)
* Each of the 24 that fought **struck a pose once in its fight**: NpcYell 1983, 1984 or 1985 under BNpcName 2332 (7,
  7 and 10 of them) with a number from 0 to 98 after the line, and 0.1 s later ActorControl 407 (PlayActionTimeline)
  from it, 1025 with 1983, 1030 with 1984, 1028 with 1985, always that pairing. Its next action came 6.6 s after
  the yell at the soonest (6.6 to 7.3 s for 15 of them; later when its auto-attack wasn't due). When: thirteen came
  about a second after a hit took it to 1390 of its 1891 HP or under (those at 1393 to 1417 hadn't posed yet), nine
  came 8 to 12 s after it was first hit with it still over that (six of them 9.4 to 10.2), two fit neither. The
  ten seconds count from the first hit, not from its joining the fight: the two that were already on Bob when he
  first hit them (for 4 and 13 s) posed 10.3 and 5.6 s after that hit, 14.0 and 18.9 s into their fights.

Kawari: a timeline point of type `pose` (`TimepointData::Pose {lines, holds}`, [Combat](combat.md)): one of its
lines at random, the NpcYell and the action timeline sent together from the NPC (`pose_messages`), and the NPC
kept from anything of its own for `holds` seconds (`Instance::busy_npcs`). A timeline can have several ways to
its pose (here `hp_below` 73.55 and `struck_for` 10.0); the first to come due is struck and no other that fight
(`strike_pose`, the `POSED` bit of the NPC's `timeline_hp_done`).

`struck_for` (2026-12-19, second build) is a point's "this long since a foe first hurt it this fight"
(`Timepoint::struck_for`; `Instance::struck_since` keeps when each fighting NPC was first seen under full health,
forgotten as its fight ends). The first build had `time` 10.0, ten seconds from the pull: in Bob's run of it an
enemy that came out onto him posed 10.5 s later, 2.4 s before his first hit landed, its one pose
of the fight spent; he marked "I don't think they posed during combat" 24 s after it.
(The next one posed 2.7 s into his fight with it, by `hp_below`, 12 s after that mark.) Both went out as retail's
do: NpcYell `[actor, 0, 2332, yell, 0-98]` and ActorControl 407 `[timeline]` from the enemy.

## What a FATE stands at (`FateStatus`: with every kill, and the answer to ClientTrigger 812)

The client sends ClientTrigger 812 `[fate]` as the player comes into a running FATE (and once more right after it
ends); retail answers 0.05 to 0.07 s later with a 16-byte packet (opcode 308 on 2026.11.25): the Fate row (u16), its
progress (u8), a count (u8), and zeros. For FATE 555 `2b02 pp 0f`: 0 as Bob came, 93 as it failed, 100 as it was
completed. The count over 14 FATEs in Bob's captures: 15 for 555 and 267, 12 for 321, 332 and 560, 1 for 322, 561
and 637, 0 for 334, 370, 556, 562 and 642, each FATE's the same every time: taken as **how many enemies it is to
defeat** (555's fifteen; 1 a boss FATE). A byte at 13 was 5 for 267 and 1 for 332 and 560: not known, sent as 0.

Kawari sent nothing, and on the first build Bob's client showed none of FATE 555's progress while the server's
FateUpdates went 0, 6, 13, 26, 33, 40 for his six kills ("fate not progressing when killing"; his client had asked
four times). The server answers now (`ServerZoneIpcData::FateStatus`, `FateInstance::status`: a horde's total, 1
for a boss FATE, 0 otherwise). That the missing answer is why the client showed nothing is the reading of those two
facts, not something seen in the client. ClientTrigger 814 (the client asking after each FATE enemy it is shown, 84
times in the capture) got nothing back on retail, and gets nothing.

**A FATE's enemies don't come back as the zone's** (2026-12-19, third build). With the kills told, Bob's client
showed the progress, but "killed far and above more than 15 before it showed even half progress": of the 26
zombies he had defeated by then, eleven were ones the zone had brought back. Every open-world enemy with a layout
comes back from it some time after it falls (`RespawnMob`), and a FATE's enemies are spawned from a layout too: each
came back 71 s after it fell as the zone's own (SpawnNpc with FATE 0, no FATE handler), looked and fought the same,
and counted for nothing. `actor::comes_back` now leaves out an enemy with a FATE on it (as it did a quest's): the
FATE brings out the next itself. The same held for a boss FATE's boss (586).

**With every kill** (2026-12-19, second build). Bob's next run (on `d68b8a4`) still showed no progress, with the
answer sent (though naming no enemies: he was there as the FATE began, 0.4 s before its script's fifteen had been
taken up) and FateUpdates of 6 and 13 for his two kills. Read again for every packet that starts with the Fate row,
the capture has 35 FateStatus, not six: the other 29 came **one with each kill, in the instant of its Defeated**,
with the progress that kill made (`2b02 06 0f`, `0d`, `14`, `1a`, `21`, `28`, `2e`, `35`, `3c`, `42`, `49`, `50`,
`56`, `5d`, `64` in the completed run; 14 in the failed one). And once in each run, between his **first** kill's
Defeated and its FateStatus, a 16-byte packet of opcode 303, `2b02` and fourteen zeros: named `FateTakingPart`,
taken to be the FATE counting the player in (it came with no other kill, and not as he walked in.)

Kawari: `fate::horde_defeat` gives back what the FATE stands at when a kill counts, and `tell_horde_defeat` sends
each of the FATE's participants still in the zone (`Instance::fate_participants`) a `FateStatus`, and before their
first a `FateTakingPart` (`horde_news`; `FateInstance::told_taking_part`). `FateInstance::status` names its
script's enemies even before the first tick has taken them up. With one player in the capture, who else gets them
(everyone in the FATE's area, or only those who have fought) isn't known; the participants are those who have.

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

## FATE 227, seen to 60 %: not built

Middle La Noscea, from Bob's Chronofoil capture e0ec7ded (2026-12-27): there as he came (54 s in), at 60 % as he left (183 s).
Nine of its fifteen fell; how it began and how it ends weren't seen.

* **The enemies**: layout 4101455, BNpcBase 338, BNpcName 392, level 2, 51 HP; an auto-attack (872) every 3.03 s and 591 every
  8.1 s, 2 to 4 each on the guards.
* **They come in threes**: three stood as he came, and three more came 0.1 to 0.5 s after the Defeated of the 1st, the 4th and
  the 7th: whenever two were left of those out. Each three came 60 to 90 yalms south of where they fight and ran in. FATE
  555's come one for one, 5.2 s after.
* **Guards on your side** (layout 4101479, BNpcBase 1152, BNpcName 981, level 1, 220 HP; three) fight them with 870, 474 (a
  2.5 s cast) and 720 (a 2.5 s cast round themselves), and one that fell was followed by another 0.4 s after its Defeated.
  4101491 (BNpcBase 1192, flags 1) stands by. What the guards kill counts (the first two), and what any player does (the third; he was counted in with his own first, `FateTakingPart`.)
* Its FateStatus: 15 to defeat, the byte at 13 a 5 (as 267's.)

The framework has nothing for the threes or for a FATE's own side, whose NPCs would have to fight without a director.

## FATEs 466 and 487, seen whole: not built

Coerthas Central Highlands, Bob's capture d38c4cc8 (2026-12-30), both completed. They want what 227 does: NPCs of the FATE's own side
that fight. With it, all three can be built from what is here.

**466, objects to keep whole** (the sheet's rule 4):

* Its state 3 for 31.6 s, then 4; the four objects (BNpcBase 2104, BNpcName 1714, level 30, 2340 HP; layouts 4316839, 4316846, 4316847,
  4316872) and an NPC (2165, layout 4317030) are there from the first, the enemies from the 4.
* Fifteen enemies of one layout, 4316976 (BNpcBase 398, BNpcName 657, level 32, 965 HP), three at first. They come in **three and
  one**: three 0.1 to 0.5 s after the Defeated that leaves none standing, one 0.1 to 0.4 s after the first of those three's. So after
  the 3rd, 4th, 7th, 8th, 11th and 12th. They attack with 870 and 738 (a cast) and make for the objects.
* Two guards (1668, layouts 4331802 and 4331803, level 30, 3900 HP) come 9.6 s after the first enemies: 870 and 717.
* Its FateStatus: 15 to defeat, and a **4 at byte 4 and at byte 13**: the four objects, all of them whole to the end.

**487, enemies to defeat beside guards**:

* Its state 3 for 6.5 s, then 4. Twelve enemies of one layout, 4283882 (BNpcBases 721, 722, 723; BNpcNames 785 to 787; level 44, 2008 HP),
  three at once. Each one defeated is followed by another of its BNpcBase 0.1 to 0.5 s after its Defeated, until twelve have come,
  some 75 yalms west of the guards, and it runs in to them (17 s).
* Four guards (1668, layout 4283886, level 45, 10560 HP: 870 every 3 s, 717, 718, and 10 and 20 on themselves) and their leader (1672,
  layout 4283973, 10900 HP), none lost. **5 at byte 13**: those five, taken with 466's four. 227's was a 5 too, so byte 13 is taken to be how
  many of its own side a FATE has left. Not sent yet.
* The guards' kills count: the first three fell before Bob was counted in (`FateTakingPart` with the fourth). Two of its other
  runs that day, with Bob elsewhere, went to 58 % in four to five minutes and stopped there; whether anyone was at them isn't known.

## Quests that want a FATE completed (`onFateCompleted(fate_id, player)`)

The Rise and Fall of Gentlemen (1204) wants FATE 555 completed (its `FATE0`). In the capture its EventNotice and
UpdateQuest came in the same instant as the FATE's state 7 (1300.51 s), ahead of the unsync and the FATE's own
rewards. Kawari: as `EndFate` sends a completed FATE's 7, each player who helped defeat its enemies
(`fate_participants`) gets `FromServer::FateCompletedBy`, and every active quest of theirs with an `onFateCompleted`
hears of it (`ZoneConnection::on_fate_completed`). Whether retail asks for more than being in it (a medal, a share of
the damage) isn't known: Bob was alone on it.

Tests: `a_horde_fate_counts_its_enemies_as_they_are_defeated`,
`a_fate_555_enemy_poses_once_and_the_fate_says_what_it_stands_at`, `a_horde_fate_tells_each_kill_to_those_in_it`, `a_fate_s_enemies_dont_come_back_as_the_zone_s`, `a_fate_s_enemies_leave_be_whoever_is_above_its_level`,
`the_client_is_told_of_fates_as_retail_tells_it`,
`a_point_waits_for_the_npc_to_have_been_hurt_that_long`; questkit's `FateStepTest` and fixture `1204.json`.

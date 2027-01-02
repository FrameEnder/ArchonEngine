# Dungeons

The duties the fork has scripted from retail captures: their director script (`resources/scripts/content/<short
name>.lua`, the ContentFinderCondition's ShortCode; one written from a capture alone, its ShortCode not known without
the game's sheets, is `content/cfc_<ContentFinderCondition>.lua`, which the server falls back on and says so in its
log, since 2026-11-24), their enemies (a drop-in, `resources/dropins/<short
name>_planmap.json`: the client's layouts have no battle NPCs), the enemies' timelines (`resources/timelines/`) and
action scripts. The director API they use is described in [Quest Battles and Directors](quest-battles.md); the Duty
Support members in [Party NPCs](party-npcs.md); coffers in [Coffers and Loot](loot.md).

| Duty | ContentFinderCondition | Territory | Script | Recorded |
|---|---|---|---|---|
| Sastasha | 4 | 1036 | `content/s1d1_re.lua` (upstream's, with the fork's changes) | five Duty Finder runs (2026-10-22), one with Duty Support (2026-10-23); an arcanist's Duty Support run (cc62ad94, 2026-10-28: the Conjurer's lines, [Party NPCs](party-npcs.md#talking)) |
| The Tam-Tara Deepcroft | 2 | 1037 | `content/f1d1_re.lua` | one run with Duty Support and two Duty Finder runs (2026-10-24) |
| The Copperbell Mines | 3 | 1038 | `content/w1d1_re.lua` | one run with Duty Support and two Duty Finder runs (2026-10-25) |
| The Bowl of Embers (Ifrit) | 56 | 1045 | `content/w1fa_re.lua` | one run with Duty Support, two attempts (2026-10-27) |
| The Thousand Maws of Toto-Rak | 1 | 1039 | `content/f1r1_re.lua` | one run with Duty Support (caa5e908) and two Duty Finder runs (1fac2416, 2528a32d), 2026-10-30 |
| Haukke Manor | 6 | 1040 | `content/f1d2_re.lua` | one run with Duty Support (5d9c7d7f) and three Duty Finder runs (e7580e0d: twice as the tank, once as the healer), 2026-11-02 |
| The Navel (Titan) | 57 | 1046 | `content/s1fa_re.lua` | one run with Duty Support (650dbfd8) and two Duty Finder runs (0fd8bce0, 48aaf6fe), 2026-11-06; one more (f43b9eba), 2026-12-30: nothing in it differs |
| The Howling Eye (Garuda) | 58 | 1047 | `content/r1fa_re.lua` | one run with Duty Support (6a5244ec) and two Duty Finder runs (09ecf8e7, 6c495fc4), 2026-11-08 |
| Brayflox's Longstop | 8 | 1041 | `content/s1d2_re.lua` | one run with Duty Support (44df02fc) and one Duty Finder run (c9145fdc), 2026-11-03 |
| The Stone Vigil | 11 | 1042 | `content/r1d1_re.lua` | one run with Duty Support (1cefedf4) and one Duty Finder run (341808b0), 2026-11-07; Bob's White Mage's (7ec954a9), 2026-12-30: its enemies' speeds (`run_speed`: 9, 12 and 8 for the three bosses, 6 here before) |
| Castrum Meridianum | 15 | 1043 | `content/w1d4_re.lua` | five runs with Duty Support (the fourth Bob's 6320ae56 of 2026-11-18, a Paladin; the fifth his deea324c of 2026-11-19, a White Mage, the fights drawn out): Connor's af05916c (2026-11-09), Bob's 9ba7d981 and 50e72631 (2026-11-17) |
| The Porta Decumana | 830 | 1048 | `content/w1d5_battle.lua` | four runs with Duty Support (the fourth Bob's 6320ae56 of 2026-11-18, a Paladin): Connor's af05916c (2026-11-09), Bob's 9ba7d981 and 50e72631 (2026-11-17) |
| The Praetorium | 16 | 1044 | `content/w1d5_re.lua` | five runs with Duty Support (Connor's af05916c, Bob's 9ba7d981 twice, 50e72631 and 6320ae56): the two lifts and three more objects, six cutscenes, the ride on the armour (Mount 17, action 1128), three bosses with their helpers, the last one's second part with its four and the gauge. No layout dump. **Unplayed** ([below](#the-praetorium)) |
| The Jade Stoa (Byakko) | 290 | 746 | `content/cfc_290.lua` | one run unsynced (Bob's 84700114, a level 88 White Mage and a friend's level 86 Gunbreaker, 2026-11-24): Byakko's two parts, Hakutei, the intermission, the seizings and throws, the orbs, the eight circles. **Unplayed** ([below](#the-jade-stoa)) |
| The Bowl of Embers (Hard) (Ifrit) | 59 | 292 | `content/cfc_59.lua` | two pulls of eight (Bob's f7428381, a White Mage, and c7913fc7, a Summoner) and three goes unsynced with two (1fe61bf6, a Paladin and a Sage), 2026-12-30. **Unplayed** ([below](#the-three-hard-trials)) |
| The Navel (Hard) (Titan) | 60 | 293 | `content/cfc_60.lua` | two pulls of eight (Bob's 4e6e5a6c and c7913fc7) and one unsynced with two (1fe61bf6), 2026-12-30. Cleared by Bob with bots on 2027-01-01 ([below](#the-three-hard-trials)) |
| The Howling Eye (Hard) (Garuda) | 61 | 294 | `content/cfc_61.lua` | two pulls of eight (Bob's f7428381 and c7913fc7) and one unsynced with two (1fe61bf6), 2026-12-30. **Unplayed** ([below](#the-three-hard-trials)) |
| Thornmarch (Hard) | 66 | 1067 | `content/cfc_66.lua` | two runs of eight players (Bob's a6893e03, a level 50 Summoner, and Connor's af05916c, a level 50 White Mage): the seven moogles in four waves, their king and the three times he brings some of them back, the towers, the spread, the stack and the three rounds. **Unplayed** ([below](#thornmarch-hard)) |
| The Whorleater (Hard) | 72 | 281 | `content/cfc_72.lua` | three runs of eight players (Bob's 1890bb0c: three wipes and a clear; 2f153964: a clear; a992d4c2: a wipe and a clear; seven pulls), 2026-12-09: Leviathan's head and tail with one health, what each turns back, the dives and where he comes up, the adds and their puddles, the converter's power and barrier, Tidal Wave and the dive when it's wasted, a bot at the converter; gone over three more times against the wikis' pages and the game's sheets. **Unplayed** ([below](#the-whorleater-hard)) |
| Snowcloak | 27 | 1062 | `content/cfc_27.lua` | three runs with Duty Support (Bob's 44b21690, ae9f13ce and 7cf9b2be of 2026-12-23: a White Mage, a Paladin, a Summoner; twelve pulls of its bosses) and The Scrub's guide: the keys and gates, the falling ice, the winds, the walls of snow, the cave's waves, the harriers who turn, three bosses, the members' spots and lines. **Unplayed** ([below](#snowcloak)) |
| The Keeper of the Lake | 32 | 1063 | `content/cfc_32.lua` | three runs with Duty Support (Bob's a65853e2, e5086d50 and a4de9cfc of 2026-12-31: a White Mage, a tank, a Summoner; b96b3828 has a first half minute); four, five and three pulls of its bosses: the walls and packs, two keys and two barriers, the generators and their Reapers, the gunship over the stern whose bombs fall on both sides, three bosses, the members' spots and lines. **Unplayed** ([below](#the-keeper-of-the-lake)) |

Every duty script in this table is checked against AutoDuty's route for its territory (`questkit autoduty`, see
[questkit](questkit.md)): on 2026-11-13 each names every object AutoDuty uses, and Sastasha's keys are the one
difference (see `known-issues.md`). Brayflox's Longstop and the Stone Vigil joined the table that day; they were
scripted already.

## The dungeon framework

`resources/scripts/content/lib/Dungeon.lua` (2026-11-21, Bob: "is there anything in all the dungeons that can be
scripted into a reusable while individually adjustable format"): what every duty is made of, run the same way in
each, so a fix found in one is in all. The server loads it before a duty's script (`server/mod.rs`), as it loads
`Battle.lua` before a quest battle's, and `questkit duty-sim` does too. A script makes `DUNGEON = Dungeon.new()` and
gives its duty's facts:

| Piece | What it does |
| --- | --- |
| `pack({ name, layouts, ready, effects, spawns, come_out, on_fall })` | Once every one of `layouts` is dead (and `ready()`): its map effects ({ index, timeline, state }), `spawns` spawned (or come out of hiding with `come_out`), `on_fall(director)`; `done[name]` after (`pack1`... if unnamed). |
| `step({ name, ready, where, run })` | Somewhere the party's steps set something off, once: when `ready()` (if given) and anyone passes `where(member)`, `run(director)`; looked at in order every update. |
| `boss({ id, layout, wall, line, place, middle, room, helpers, bgm, after_bgm, talker, waves, ready, last, comes_later, on_pull, on_cast, on_death, on_wipe, on_recommence })` | A boss and its room: `director:boss_room` at setup (`comes_later`: `bringBoss` brings it, with `spawn_boss`), the wall hidden and the line shown until a pull, `room` = { members, radius } kept to it (`director:keep_in_room`), its hidden `helpers` = { layout, count, release } brought and held (`release`: let go, ActorControl 417, before they go as it falls) (`helperAt`, `helpersCast`), pulled when hurt or after someone (never again after a wipe till it's home, whole and with no target), its music, `talker` = { name, pull, at = { { seconds, text } }, ms, still }: its talks at the pull and into its fight, `waves` = { action, after, list }: each cast of `action` brings the next wave `after` seconds on, each of it already in the boss's fight, with the party's enmity on the boss, so it goes for whoever holds the most (`director:join_fight`, 2026-11-23: retail's Black Eft's waves, 14 of 14 the moment they appeared), gone with its fall or a wipe; `last`: its fall ends the fights. |
| `comesIn(director, layout, from, way, speed)` | (2026-12-23) One that comes in along its own way before it goes for anyone: spawned, it runs `way` (`{ x, y, z }` each, a fourth `true` for one it jumps down to) and at its end is after whoever is nearest. |
| `goesTo(director, boss, spot, rotation, speed, keeps)` | (2026-12-25) A boss runs to a spot of its room for what it does next, turns to `rotation` once there and keeps to itself for `keeps` seconds (`busy_bnpc`); gives back how long the run takes. Shiva to the middle for her soldiers. |
| `bringsBack(director, boss, middle, within, reach)` | (2026-12-25) Asked each update: the bot that holds `boss` brings it back once it's more than `within` yalms from `middle`, by standing `reach` past the middle till it's half as far. Not a player who tanks. `foughtBy(enemy)` is whom of the party it's fighting. |
| `lead(director, layout, from, legs, on_end)` | An NPC leads the way from `from`, leg by leg: `{ to, speed }` runs there in a straight line (`director:sweep_bnpc`), `{ wait = s }` stands, `{ until_party = function(member) }` stands until anyone of the party is where the test says; then `on_end(director)`. Held all the while (`hold_bnpc`) and after (2026-11-23: Castrum Meridianum's Cid, who ran ahead, waited at a corner for the party and ran on to the generator). Legs one after another at one speed, none turning it but the last, are one run without a stop (`sweep_bnpc_path`, 2026-11-24: the Praetorium's Cid). |
| `pursue(director, npc, target, { speed, after, reach, action, on_reach })` | (2026-11-24) An NPC (actor ID) goes for one of the party (`target`) and no one else: stands `after` s, walks at `speed` towards them, re-aimed every update (`sweep_bnpc` to just short of them), and within `reach` uses `action` on them once. Held: no auto-attack, no other target. Waits for its NPC to be there after its spawn; ends with it (once seen) or its quarry gone. The Praetorium's Death Claw. |
| `wall_shut_at_start` (a boss's) | Its wall is a door retail spawned shut (Haukke Manor's last room); every other boss's wall must be opened at the start (`BossWallsOpenAtTheStartTest`, 2026-11-24: the Praetorium's stood shut, its first room sealed before anyone came). |
| `update(director, health, player_health, info, between)` | Every update: the party, the steps, the pulls, then the script's `between(director)`, then what's due (`after`). |
| `group` (a boss's) | Several that are the boss together: a room for each at setup, pulled with any, fallen with the last (`on_death` gets that one and where it fell); `layout` is the first (Haukke Manor's pair.) |
| `pulled_by` (a boss's) | Layouts whose being after someone pulls the boss too (Brayflox's first boss's adds), even before the boss is out (the Tam-Tara Deepcroft's packs, whose fall calls their room's boss); after a wipe not till they're after nobody. |
| `fell(director, boss)` | A boss's fight over without its death (one held at 1 HP: the Praetorium's last; Sastasha's captains running off), once, and it isn't pulled again; `died` calls it. What was due by updates (`after`) goes; what's due on the clock (`inSeconds`) runs on (a wipe takes both.) |
| `helpersOnEach(director, action, y, opts)` | A helper's cast on each of the party, aimed at them (a circle round them follows them till it goes off: `npc_behavior::area_centre`). `opts.lockon`: a Lockon row over each as the casts begin (`lockon`); `opts.at` = { x, z }: where the helpers stand instead of on each (2026-11-25: the Praetorium's 28472 and 28492, from the room's middle with Lockon 96); `opts.whose` = whom they cast for (`castsFor`). |
| `castsFor(director, helper, whose)` | (2026-12-04) A helper casts for someone, `whose` = { id = their actor ID, name = their BNpcName }: ActorControl 417 with no one (0xE0000000), 98 with the name, 417 with the actor ID, so its cast and hit show under their name. Thornmarch (Hard)'s helpers, spawned under one name, got the three 0.04 to 0.09 s before every cast (40 casts in two runs). |
| `lockon(director, id, row)` | (2026-11-25) Lockon row `row` over actor `id` (ActorControl 34 [row, id] from them, `director:actor_control`), as retail marks whom an attack is coming for. |
| `holdTimeline(director, seconds)` | The boss being fought holds its timeline that long (`director:hold_timeline`): its next attack waits until its helpers' attacks from this one have landed, while it auto-attacks as ever. Each of the Magitek Vanguard F-1's attacks (2026-11-22). |
| `freeHelper(boss, takes, first)` | (2026-12-31) A helper of the boss's whose last action is over, the last of them first, busy for `takes` seconds from now (its cast and lock); none before number `first`. |
| `inSeconds(seconds, fn, keep)` | The duty's clock in seconds (`D.clock`, half a second an update): fn(director, health, info) once it's that far on, at the update's start (`after` counts updates and runs at its end); for a duty that keeps its own clock (the Stone Vigil's.) A wipe takes what's due unless `keep` (the Copperbell Mines' rock coming down 10 s after its blast); `dropTimed()` takes it all (the Howling Eye's Garuda falling: none of her plumes after her.) |
| `schedule(director, rows, still, run)` | A clock table's rows ({ seconds, ... }) at their times, each `run(director, row)` if `still()` holds then: a fight that keeps to one clock from its pull (the Porta Decumana's.) |
| `newPart()`, `plays(director, rows, every)`, `sooner(seconds)` | (2026-12-30) A boss's fight in parts: `newPart` drops what the last still had to do; `plays` runs `{ seconds from now, fn(director) }` rows for as long as the part, the fight and the pull last, again every `every` seconds if given. A boss that can't act (`info[…].held`, a stun) has it all wait, as the Bowl of Embers (Hard)'s Ifrit did, 5.0 s for a stun of 5. `sooner` brings what's left of the part forward (an attack skipped). |
| `usedFor(seconds, cast)`, `casting()`, `free()`, `freeIn()` | (2026-12-30) How long what a boss has just begun keeps it (cast and lock), and whether its bar runs, the lock is over, and in how long: retail's change parts under a lock and begin what's next once it's over. |
| `standing()`, `isA(member, role)`, `someOf(count, boss, roles, everyone)` | (2026-12-30) Those of the party who stand; `count` of them at random, not whom `boss` fights unless there's no one else (or, with `everyone`, too few), of `roles` first. |
| `in_the_party(actor)` | Set by a script: who of the player and their members counts as the party (the Porta Decumana's: those in the arena.) |
| `cast`, `died`, `wipe`, `recommence`, `setup`, `bringStartingHelpers` | What the server's calls do with it: a boss's waves and `on_cast` (a table's fn(director, x, y, z, caster's actor, target), a function's fn(director, action, x, y, z, caster's actor, target): whom it's aimed at, the Navel's Rock Throw's); packs and a boss's fall (helpers and waves gone, music, `on_death`); a wipe (every boss resetting, the fight forgotten, its waves gone, `on_wipe`). |
| `after(seconds, fn)`, `once(name)`, `anyone(test)`, `Dungeon.within`, `allDead`, `countDead`, `comeOut` | The helpers every script had its own copy of. |

A boss with `eobjs_at_setup = false` leaves its wall and line to `spawn_boss` as it comes (the Praetorium's); `arena`
is its room's range (`boss_room`'s and `spawn_boss`'s last.) The party is every player ("player1", "player2"...,
"player" alone when that's all there is: before 2026-11-21 only "player", so a Duty Finder run's other players set
nothing off) and the party's NPCs, each with `x`, `y`, `z`, `id` and `player` (a player, not a bot.) What only one duty does stays in its
script, in the hooks or around the calls. **Converted**, each playing its retail runs exactly as before (`duty-sim N
-v`, every event and timing the same):

* Castrum Meridianum (`w1d4_re.lua`, 2026-11-21): its packs, nine steps and three bosses; the device, the ambush, the
  six and two and the last boss's last part in its own hooks; five runs.
* The Praetorium (`w1d5_re.lua`, 2026-11-21): four packs (the lift's four, five and ten, the ride's last five), eight
  steps (the lifts' floors, the way below and the walkers' three), its three bosses, all brought after a cutscene;
  the ride's walkers, the objects, the last boss's swords, blades, rows and second part (ended at 1 HP: `fell`) in
  its own; four runs (the known problem it had stays). Its bosses now aren't pulled again after a wipe till they're
  home and whole, as Castrum Meridianum's.
* The Porta Decumana (`w1d5_battle.lua`, 2026-11-21): a trial, two bosses on one clock each; their pulls, helpers
  and clock tables are the framework's (`schedule`), the tables' rows, the chain, the cutscene between (`fell`), the
  rows and corners and the last part its own; four runs.
* The Stone Vigil (`r1d1_re.lua`, 2026-11-21): three bosses with their arenas, the perched dragons, ice walls, lines
  and last room as steps (their ranges and the halfway check its own), its clock in seconds (`inSeconds`), the
  Swinges, whirlwinds and the last boss's rounds and flights its own; fourteen runs. Its bosses are now pulled when
  hurt as well as when after someone, and after a wipe wait till they're home and whole.
* Brayflox's Longstop (`s1d2_re.lua`, 2026-11-21): four bosses (the first pulled by its adds too: `pulled_by`; the
  second's add and the dragon still hold their rooms with them by `boss_room`), the ambushes and the terrace as
  steps, its clock in seconds; the key, doors, goblins, waves, add, dragon and puddles its own; two runs.
* Haukke Manor (`f1d2_re.lua`, 2026-11-21): the first boss, the pair (a `group`) and the last boss; the keys and
  doors, the eye that flies to the last room's door and the last boss's eye and leaps its own; two runs. Its bosses
  now wait till they're home and whole after a wipe.
* The Thousand Maws of Toto-Rak (`f1r1_re.lua`, 2026-11-21): the six webs as packs, the three rooms' crossings as
  steps, the two rooms' bosses and the last; the adds, the tail and the eggs its own; two runs. Its bosses are now
  pulled when hurt too, and after a wipe wait till they're home and whole.
* Sastasha (`s1d1_re.lua`, 2026-11-21): its four bosses (each brought by the script as it comes: the switch, the
  sequences, the cove); each captain's fight ends as he runs off (`fell`), and Denn's two waves of adds are `after`s
  from his pull; the coral, keys and doors, the captains' running off, the gate and the party's lines its own; two
  runs. Its bosses are now pulled when hurt too (before: when after someone), and after a wipe wait till they're home
  and whole.
* The Tam-Tara Deepcroft (`f1d1_re.lua`, 2026-11-21): each room's pack (its fall calls the boss) and the room's fight
  from the pack's pull (`pulled_by`) to its boss's fall, and the last boss (its waves and shields its own); the doors,
  key, gate and seal and the party's lines its own; two runs. Its room bosses are now pulled when hurt too, and after
  a wipe a room isn't pulled again till its pack and boss are home and after nobody.
* The Copperbell Mines (`w1d1_re.lua`, 2026-11-21): its three bosses, each brought with its helpers (Kottos' and the
  last boss's let go as it falls, `release`) and its round on its cast (`on_cast`, Kottos' leaps with the caster's
  actor), the two ambushes and the last hall as steps; the charges, rocks, items, doors, drops and the party's lines
  its own; two runs. `duty-sim` doesn't play the rounds (it brings the bosses itself, without helpers), so
  `CopperbellBossesTest` runs them. Its bosses are now pulled when hurt too, and after a wipe wait till they're home
  and whole; any player sets off an ambush or the last hall (before: the first player only); and a rock blasted just
  before a wipe still comes down (before: the wipe took its second half, leaving the way shut.)
* The Bowl of Embers (`w1fa_re.lua`, 2026-11-21): a trial; Ifrit as a boss with no room (brought by the script at the
  start and after a wipe, as the Porta Decumana's are), his talk at the pull (`talker`), his helpers and his
  Eruptions and Plumes (`on_cast`), the party where it stands (`D.party`); his phases, the Nail, Hellfire (on the
  clock, `inSeconds`) and the second attempt its own; three runs. He's now pulled when hurt too, and after a wipe the
  new Ifrit isn't pulled till he's whole and after nobody (it was the old one's health lingering an update that the
  script guarded against, and still does for his phases.)
* The Navel (`s1fa_re.lua`, 2026-11-21): a trial, as the Bowl of Embers: Titan with no room, his talk at the pull,
  his helpers, his casts (`on_cast`, with whom Rock Throw is aimed at), the party's places and the clock (`inSeconds`,
  the same updates as its own clock's); his leaps, the Heart, Earthen Fury, the gaols and the second attempt its own;
  two runs. `duty-sim` never plays Rock Throw (retail's recordings don't give it the cast), so `NavelTitanTest` runs
  it and Weight of the Land. He's now pulled when hurt too, and after a wipe the new Titan isn't pulled till he's
  whole and after nobody.
* The Howling Eye (`r1fa_re.lua`, 2026-11-21): a trial, as the other two: Garuda with no
  room, her talk at the pull, her helper (Feather Rain), her casts keeping her from vanishing, her fall (what's due on
  the clock dropped with it, `dropTimed`, as the old script's own list was) and the clock; her vanishings, the plumes,
  the monoliths and the second attempt its own; three runs. `HowlingEyeGarudaTest` checks nothing of hers comes after
  she falls. She's now pulled when hurt too, and after a wipe the new Garuda isn't pulled till she's whole and after
  nobody.

Every dungeon's and trial's script is on it (2026-11-21); a new one is written on it from the start. Test
`DungeonFrameworkTest` (`test_questkit.py`), and the scripts' own tests for what `duty-sim` can't play
(`FrameworkScriptTest`'s: Copperbell, the Navel, the Howling Eye).

Two duty scripts aren't dungeons or trials, and the framework isn't for them (Bob, 2026-11-21: "Those should be treated
differently"):

* Keybound Brawler (`w1en.lua`): a seasonal event (the FFVII Gold Saucer typing game). The game is the server's own
  (`servers/world/src/server/keybound.rs`, events.md); the script only has to exist.
* A Merchant's Tale (`m6d1.lua`): upstream's (the Kawari team's), a variant dungeon's beginnings: an NPC, and the
  route vote at the fountain. Bob hasn't played it and there's no retail capture of it, so there's nothing to check it
  against; it stays as upstream has it.

## The duty's beginning: everyone waits for the openings

**Two seconds after** the last opening's end (since 2026-12-25: `director::begin_when_due`, `COMMENCES_AFTER`): 1.9 to
2.1 s after the recording player's EventFinish in 36 of 47 dungeons, trials and raids in Bob's Chronofoil captures, and
later in the rest, which waited for someone else. In the same instant, before it, 0x4000000C ("one or more party members
have yet to complete this duty") if someone there hasn't cleared it (`Instance::newcomers`; 36 of the 47). A quest's solo
duty begins at once, without it.

Retail begins a duty for everyone at once (DutyCommence to every player together) once each has finished its opening;
until then the players stand inside the entrance circle, which keeps them in, and nothing fights. Retail's client
also hears each party member's cutscene state (ActorControl 519 with the member and 3 watching, 1 done; their status
icon, 504, Viewing Cutscene meanwhile; Bob's Chronofoil capture 09ecf8e7, the Howling Eye). Kawari sends it since
2026-11-11, for every cutscene, not only openings (see [Quests](quests.md), "Watching a cutscene").

Kawari (since 2026-11-11; Bob's bundle 20261111-112150, "the battle was playing out while I was in a cutscene"):
an InstanceContent instance starts `awaiting_commence`; each player's return from the opening (`ReadyToCommence`) is
noted (`director::ready_to_begin`), and when the last player in it is ready the duty begins for all of them:
DutyCommence, the entrance circle hidden, the time left. Until then its enemies notice no one and do nothing (the
NPC tick passes them by), the party's bots stand where they came in and do nothing (`party_bot::update`), and the
director's `onUpdate` waits (its timers count from the beginning). Before, the first player's return began it alone,
and nothing held anyone back: in Bob's run the Duty Finder's bots and Garuda fought through his opening, and the
opening took 3 minutes to end (the client didn't leave it while he was in combat, it seems: in earlier runs it ended
3-18 s after the cutscene). Someone coming in after the beginning gets it alone. Quest battles begin by their scripts.
The Howling Eye's entrance circle (EObj 2000274, layout 4247837; ActorControl 106 with 7 at DutyCommence in capture
09ecf8e7) wasn't known, so its circle never hid, and nothing after the missing circle was sent (the time left) — it's
in `ENTRANCE_CIRCLE_IDS` now, and a duty whose circle isn't known gets the rest all the same. The duty's clock never
started either, and a wipe is only watched while it runs: that's why Bob's death there didn't reset the duty ("I died
and it did not reset").
Test `a_duty_begins_when_everyone_has_seen_its_opening`.

**The duty's time flags.** Retail's duty director sends its event 0x40000007 `[0, 1]` 300.0 s after DutyCommence and
`[1, 1]` 900.0 s after it, whatever the party is doing (every one of 65 and 20 runs that lasted that long: dungeons,
trials and raids in Bob's Chronofoil captures), and `[0, 0]` and `[1, 0]` with DutyCompleted (78 clears), set or not.
An unrestricted party gets `[1, 1]` with DutyCommence instead (Bob at 87 in the Binding Coil's turns and two level 50
Extreme trials, 32 runs). Quest battles' own directors never got one. What the client does with them isn't known (the
duty's time left is re-sent at the same 300 s, `SetDutyTimeRemaining`). Kawari sends them since 2026-11-11
(`director::DUTY_FLAG_TIMES`, checked on each tick with the time left in `resync_duty_clock`; `Instance::duty_flags`;
someone coming in late gets those already set). Test `a_duty_s_time_flags_come_when_retail_s_did`.

**The duty's music** is the opening scene's first parameter (EventScene, director 0x0C53A401): retail sends no BGM
director event (0x80000001) in the Howling Eye, and its opening carries 155 there in all three runs (09ecf8e7, 6a5244ec,
6c495fc4), 157 in the Navel (650dbfd8) and 0 in the Stone Vigil (1cefedf4), where the zone's own music plays until a
boss's 0x80000001. Kawari sent 0 (Sapphire's guess, "BGM?"), so Garuda fought to the zone's music ("what about the boss
music?"). Since 2026-11-11 it's the duty's InstanceContent BGM (`GameData::find_content_bgm`, passed with
`PlayInitialCutscene` from `director.rs`'s EnterTerritoryEvent). That InstanceContent's BGM is the number retail sends
is a reading of the column's name; there's no game install here to check that the Howling Eye's row says 155, so a
duty whose music is wrong in game is the first sign it isn't.

## Where players come in

Players come in at the duty's entrance circle: an EObj bound to the spot they stand on (a SharedGroup), which retail's
server hides with ActorControl 106 [7] at DutyCommence and shows again after a wipe. Kawari finds it by its EObj ID
(`ENTRANCE_CIRCLE_IDS`, core `common/game.rs`); a duty whose circle isn't there comes in at a random pop range of the
whole duty, its circle never hides, and the server log says so ("Territory …'s entrance circle isn't in
ENTRANCE_CIRCLE_IDS"). That happened in the Stone Vigil (2026-11-07) and again in Castrum Meridianum (Bob's mark of
2026-11-19 at Rock the Castrum: "the starting spawn point isn't even slightly set-up"; he came in at (-23.9, 70.1,
21.9) where retail put players at (247.663, 87.15, -94.968) in all six entries), which had five retail runs in hand:
nothing compared the captures with the list. The Praetorium's was missing too.

So `questkit chronofoil <captures> --layers` (run on every capture as it comes in) now also reads every duty entry
(`chronofoil_entrances.py`): where retail put the player, the client's first facing, and the circle (the first object
with a bound layout retail hid with ActorControl 106 [7], within 15 yalms of the entry point). It fails where
`ENTRANCE_CIRCLE_IDS` hasn't the circle or `entrance_facing.json` the facing; `--save` keeps the entries in
`questkit/data/entrances.json` (119 entries from the 14 captures in hand that entered a duty, 2026-11-19), which the tests check on every push
(`DutyEntrances`). The circles retail showed:

| Territory | Duty | Circle (EObj) | Layout | Where retail put players |
|---|---|---|---|---|
| 281, 1067 | guildhests | 2000182 | 4600249, 4377979 | (0.598, 0, 14.6), (0.971, 0, 14.278) |
| 1042 | The Stone Vigil | 2001869 | 4239683 | (0, 4.998, 306) |
| 1043 | Castrum Meridianum | 2000562 | 9088360 | (247.663, 87.15, -94.968) |
| 1044 | The Praetorium | 2000790 | 9058469 | (149.517, 187.039, 0.441) |
| 1046 | The Navel (2026-12-30, Bob's f43b9eba) | 2000182 | 4236873 | (0.325, 0, 24.606) |
| 1047 | The Howling Eye | 2000274 | 4247837 | (-0.113, -2.029, 17.533) |
| 1048 | The Porta Decumana | 2007457 | 9088353 | (-758, -400, -600) |
| 768 | The Swallow's Compass (ContentFinderCondition 536) | 2000182 | 7335282 | (-239.436, -478.4, 120.461) |
| 810 | Hells' Kier (596; facing -3.1416) | 2007457 | 7591191 | (100.351, 0, 114.804) |

(768 and 810 from Bob's captures 6a0d8d92 and f093fa3e of 2026-11-24, one entry each; neither duty is scripted yet.
768's first facing came too late to keep.)

The other duty entries in the captures (quest battles, trials, the Hall of the Novice) showed no circle.

**By layout ID, not EObj ID** (2026-11-19, Bob's next run: "stuck in circular barrier"): an EObj ID isn't one duty's
circle alone. 2007457 is the Porta Decumana's circle and also Castrum Meridianum's way to its last hall (layout
9090412), and it came first in the list: at DutyCommence (16.9 s in) Kawari hid that, and the real circle (2000562)
never hid, so he couldn't leave it. The circles are now recorded by territory and layout ID,
`resources/data/entrance_circles.json` (`entrance_facing.rs`'s `entrance_circle`), which `Zone::find_entrance` and
`Instance::find_entrance_circle` read first; the EObj IDs are only for a duty not recorded, and the `--layers` check
compares layout IDs (test `the_entrance_circle_is_retails_by_layout`). His entry itself was retail's (247.663,
87.14987, -94.968) on `95fe982`. Kawari puts players at the circle's bound object, which it reads from the layout; that the spot is retail's isn't checked
for Castrum Meridianum and the Praetorium (no layout of theirs here).

### Where a party stands

(2027-01-01.) Retail gives each player who comes in with others a spot of their own by the circle: two, four or eight a duty, 0
to 2.5 yalms from its middle, the same in every run whoever gets which (the Navel (Hard)'s eight in captures 4e6e5a6c and
c7913fc7; two players in 1fe61bf6 had two of them, and the Navel's four are four of them.) They aren't in the client's layout,
whose pop ranges have their twenty places all at nought, and no rule gives them all: one lies 38 to 39 degrees off the middle in many
duties, 0.26 to 1.12 yalms out, the others differ. So they're recorded, as the circle and the facing are:
`resources/data/entrance_spots.json`, 49 duties (fourteen at first; the 35 more a party was seen in with their circles and two facings at Bob's word, later that day), put together by `questkit chronofoil <captures> --layers --save` from every run's
SpawnPlayers of the first 1.5 s (`chronofoil_entrances.py`'s `spots`), those the smallest party had first; the check says
where a capture has one the file hasn't.

* A player in a party, or whose party the Duty Finder fills, gets one (`Instance::entrance_spot`); alone or with Duty
  Support, the circle's middle as before.
* Bots shown as players get the rest (`party_bot::come_in`), and stay there till the player has gone a yalm. Duty Support's
  members keep to their diamond, as retail's did.
* A duty not recorded, or more bots than spots: the diamond round the player.
* After a wipe retail's players came back anywhere in the circle, another place each time (captures 84cdbfb1, dd09ac61); the
  party's NPCs keep to the diamond there.

**What the 35 changed** (Bob, 2027-01-01: "yes add them"): eight of Alexander's floors (territories 443, 444, 520 to 522, 580
to 582) began 70 to 316 yalms from where retail's do. Each has the circle's EObj 2000182 more than once, and the last
of them was taken (`find_entrance`); the harness's layouts show retail's 0.1 to 1.2 yalms from the middle of its party's
spots, in those as in the other thirteen looked at. Fourteen more (849, 850, 902 to 905, 924, 1036 to 1041, 1045) weren't looked at
in the layouts: their circles are the objects retail itself brought out and hid.

## Facing at the entrance

Retail turns players the same way every time they come into a given duty. Kawari had them face the way the
InstanceContent's entrance rect faces (or, without one, the entrance circle), and that was wrong in most duties: the
Thousand Maws of Toto-Rak 0 where retail turned them to 1.5708 (Bob's bundle 20261030-165554), the Copperbell Mines
1.5708 for 1.7881, Sastasha -1.4752 for -1.6239; the Tam-Tara Deepcroft's 0 happened to be right. Why the rects
differ from retail isn't known (there's no game data here to look at them with).

So retail's facing is recorded, by territory, in `resources/data/entrance_facing.json` (`entrance_facing.rs`): 65
territories from Bob's Chronofoil captures (June to October 2026), each either the ActorSetPos that put the player at
the entrance or the rotation in the client's first position update, which came about a second after the zone loaded
and before the player could turn. Every duty entered more than once had the same facing each time (Sastasha 8 times,
the Copperbell Mines 6, Toto-Rak 3). Six whose first update came more than 3 s in were left out (378, 522, 523, 580,
581, 838); Haukke Manor (1040) is -1.5705, the ActorSetPos of one of its four runs (Bob's capture e7580e0d of
2026-11-02; the other three's first updates came 8.7-22 s in); Brayflox's Longstop (1041) is -1.937, the first position update of Bob's capture 44df02fc (2026-11-03, 1.3 s in); the Stone Vigil (1042) -3.1416, the first position update of all three of Bob's runs of 2026-11-07 (its entrance rect faces 0). What decides the facing, in order (`change_zone_warp_to_entrance`, coming in and
after a wipe): a duty script's `ENTRANCE_ROTATION`, the recorded facing (16 more territories since 2026-11-19, from
the duty entries `--layers` reads: 262, 281, 304, 305, 308, 309, 313, 320, 326, 330, 1047, 1049, 1052, 1127-1129; and
1043, 1044, 1048), the entrance rect's, the entrance object's.
The server log says which: "Players come in facing … (retail's, recorded for …)" or "The entrance rect … faces …".

## Clear rewards

What a cleared duty gives (`ZoneConnection::duty_clear_rewards`), as retail did in 14 clears of Sastasha, the Tam-Tara
Deepcroft, the Copperbell Mines and the Bowl of Embers (Bob's Chronofoil captures c99fe374, cc62ad94, 700cc294,
3ec702a8 and f5e78b52, 2026-10-20 to 10-28), all from the duty's director and in this order:

1. **The player's own first clear**: the clear EXP, the InstanceContent column after FinalBossExp (unnamed in the
   sheet: Sastasha 18,800, Tam-Tara 19,600, Copperbell 24,200, Haukke Manor 39,000; the Bowl of Embers 0), then
   EventLogMessage 9393 with it.
2. **The first-timer bonus**, on the first clear or whenever someone in the party hadn't cleared it (the arcanist's
   second Copperbell, a Duty Finder party, had the bonus without the clear EXP): NewPlayerBonusExp, then
   EventLogMessage 2163 with NewPlayerBonusExp and NewPlayerBonusGil, then the gil's slot (Sastasha 2,100 EXP and
   2,500 gil; Tam-Tara 2,200 and 2,600; Copperbell 2,700 and 2,700; Haukke Manor 4,300 and 3,800; the Bowl 90 and
   1,500).
3. A repeat clear with nobody new gave neither (ba1b86c5's two Copperbell runs, cc26e0ea's two Tam-Taras).
4. **A level 50 duty's tomestones** (since 2026-12-04, found going over Thornmarch (Hard); `duty_clear_tomestones`):
   its row has no EXP or gil but FinalBossCurrencyA and NewPlayerBonusA, both Allagan Tomestones of Poetics (item 28,
   the currency container's slot 6). At every clear the boss's (UpdateInventorySlot with the new count), and with a
   first-timer there the bonus's on top (the slot again), then **EventLogMessage 4226** with no parameters, all before
   the clear's scene. Thornmarch (Hard) 12 and 60 in both Bob's capture a6893e03 and Connor's af05916c, whose other
   clears had Castrum Meridianum's 100 and 100, the Praetorium's 150 and 100, the Porta Decumana's 100 and 100 and
   the Whorleater (Hard)'s 15 and 75. Across the captures 4226 came at 34 clears and 2163 at 29, never both, neither
   without a clear. Here from level 50 (retail's players were 50; under it isn't recorded), to 2000. Until then a
   level 50 duty's clear gave nothing. Test `a_level_50_duty_s_clear_gives_its_tomestones`.

5. **The bosses' EXP** (since 2026-12-25; `ZoneConnection::duty_boss_exp`): InstanceContent.BossExp as each boss falls
   (`director:boss_fell(n)`, which `Dungeon:fell` says) and FinalBossExp with the clear, before its tomestones, with the
   rested part on top and to players synced down too. Exact: Snowcloak 24,464, 42,809 and 55,034 (rested) of 16,310,
   28,540 and 36,690, three players each; The Akh Afah Amphitheatre (Hard) 1,754 of 1,170, three of three. None for an
   unrestricted party. Since 2026-12-27 with the bonuses
   a kill has: the Armoury Bonus (150 % in all for a rested White Mage at 87), worn items and food
   ([Combat](combat.md#bonuses-on-exp).)
6. With each lot of tomestones **LogMessage 2164** `[the amount, 28]`, or 2173 `[28]` from a player who had all they can;
   the first-timer's 4226 comes before its slot. At a first clear ActorControlSelf **130** `[the InstanceContent, 1]`
   (28 of 44 clears, none of them a repeat).

InstanceClearGil (400 for the three dungeons) and InstanceClearExp were never given. Each player's connection says
whether they're new as they enter (`ToServer::DutyNewcomer`, `Instance::newcomers`; party NPCs and bots never are), the
clear tells everyone (`FromServer::DutyCleared`'s second value), and the duty is then remembered as cleared: the
cleared bitmasks in the character's content data (`set_content_cleared`, indexed as upstream's unlocked ones: dungeons
from InstanceContent 1, guildhests from 10001, trials from 20001, raids from 30001), which the client is sent at login.

**Enemies' gil**: in a duty with another player there (or a party bot, standing in for one: since 2026-11-10, Bob's
roulette run of the Brayflox's Longstop with three bots dropped nothing, bundle 20261110-111747), each of the zone's own enemies (spawned as the instance was
made, `Instance::layout_npcs`; not the bosses, adds and waves the director spawns) drops gil for each player it
credits: its level × 0.400-0.532, rounded down (`actor::kill_gil`), after the kill's EXP, as the gil's slot,
LootMessage 9 with the amount and ActorControlSelf 42. Retail: 133 of 133 such kills in the Duty Finder runs dropped
(level 15: 6-7 gil, 16: 6-8, 17: 6-9), none of the 83 boss, add and wave kills, and none of the 208 kills in Duty
Support runs (no other player) ([Coffers and Loot](loot.md#enemies-gil)).

## Sastasha

**The captains' dog** (BNpcBase 1436, since 2026-12-31): beside each captain (layouts 4192074 and 4192083), off after him 1.1 s
after he runs and gone with him. 13.2 and 15.2 s after the second ran, dog (4334190) and captain (4334189, base 2281) wait in the
cove: ActorControl 37 `[1]` from both as the one who ran is gone, and every 18.65 s his ActionTimeline 699 and yell 138, till
Denn's cutscene (captures 700cc294, 17338003 and f4316611.)

### Sastasha's trash (2026-12-11)

Until 2026-12-11 none of Sastasha's trash had a timeline (only its bosses, the quarters' reaver 412, the orobon 1040
and the shades did): each swung Default.json's 870 every 3 s for the formula's damage and did nothing else.
`questkit npc-audit 1036` over the five captures with a run (17338003, 700cc294, c99fe374, cc62ad94, f4316611) says
what retail's did, and `resources/timelines/SastashaTrash_<base>.json` now has it (made by reading each life's uses
from its first hit; amounts are `questkit sources --duty 4`'s medians):

| BNpcBase | auto-attack | besides |
|---|---|---|
| 981, 985, 1033, 1069 | 870 | 9 every 10.7 to 12.8 s, first 2 to 19 s in |
| 983, 987, 1035 | 870 | 31 every 6.7 to 8.6 s |
| 1006 | 870 | 31 every 13.6 s, by half of those that fought 11.6 s (`chance` 0.5) |
| 984, 988 | 873 | 97 every 7.6 s, first at 8.1 to 8.7 s |
| 1036 | 873 | 97 every 8.6 s; 101 on itself once (status 125 for 20 s: its EffectResult), 8 of the 15 that fought 35 s |
| 1038 | 870 | 588 once: a 2.2 s cast round itself (lock 2.6), 66 to players; 36 of 49 lives, first 7 to 43 s in |
| 982, 1034, 1037 | 872 | nothing (982 cast 865 twice in 19 lives, reaching no one: left out) |

Once-a-fight actions have `every` 120 (the rotation uses an entry without one each free turn). 414, 415, 1065 and
1066 swung 870 and nothing else, as the default does, and have no timeline. New action scripts:
`actions/001/SastashaTrash_00101.lua`, `actions/005/SastashaTrash_00588.lua`. The Tam-Tara Deepcroft's 1352 has one
too (`TamTaraTrash_1352.json`): 968, a 0.7 s cast every 3.1 s, its only attack, as 1345's 967 is (three lives in
17338003). Not played yet.

`content/s1d1_re.lua` (upstream's, with the fork's changes). What eight retail runs say of its bosses (Bob's
Chronofoil captures 700cc294, c99fe374, cc62ad94 and f4316611's five; `questkit duty-sim 4`), in the script since
2026-11-10:

* **The music** (director 0x80000001): 37 as Chopper appears, and as each captain is *pulled* (17-87 s after he
  appeared; the script started it as he appeared); 0 as Chopper falls and as each captain leaves. None for Denn, and
  none stopped as he falls.
* **Neither captain dies.** The first gives up at half his health (the last hit before had him at 48.2-50.2 %) and
  runs down the way on, gone 21.5-22.5 s later at (-128.5, 17.2, 155.6); the second at a fifth (18.1-20.8 %), gone
  22.1-25.9 s later about (-315, 5.9, 306) (15.8 s in one run, further back). Kawari: `set_invulnerable`,
  `set_notice` off, `retreat_bnpc` to the spot, `leave_boss_room` (his room opens), `despawn_bnpc` 22 and 24 s later
  (`captainLeaves`); what followed his death follows his leaving (coffers 95 and 100, the next part, the members'
  lines). Before, he fought to 0 and fell. What retail sends as he turns (a line, his being untargetable) wasn't
  read, nor when the coffers come.
* **Denn appears as the party reaches his cove**: first seen 50-77 yalms from the capturing player, 27-226 s after
  the second captain left and 6-29 s before his pull. Kawari spawns him with the cove's cutscene (`onGimmickRect`,
  once the captain has gone); before, as the captain fell.
* **At a wipe** (`onPartyWipe`; none on retail here): the music starts again at the next pull of a boss still there;
  Denn's waves are taken away and counted again from his next pull.

## The Tam-Tara Deepcroft

From Bob's Chronofoil captures of 2026-10-24: `3ec702a8` visit 0.3 (23 minutes with Duty Support, during Fire in the
Gloom, quest 677, which unlocks it) and `cc26e0ea` visits 0.2 and 0.4 (Duty Finder runs with three other players),
read with `questkit chronofoil --battle` and the visits' packets (numbers only).

**Enemies.** `questkit chronofoil --dropin 1037 --appends bg/ffxiv/fst_f1/dun/f1d1/level/planmap.lgb` gave the 74
battle NPCs seen (level 16; trash 980 HP). The rooms' bosses (BNpcBase 567), the last boss (76) and its adds (125,
126, 127) are `nonpop`: the director spawns them. Every kind has a timeline from the three runs (`TamTara*_<base>.json`:
retail's damage to players and to the Duty Support members, rotations); the casters (1345, 1347, the packs' leaders,
the last boss) cast their 0.7 s spell every 3.1 s instead of auto-attacking. New action scripts: 987, 988 (the last
boss), 911, 912, 430 (the rooms' bosses), 720 (trash 1388).

**The rooms.** Three rooms, each with a pack standing around a leader (82, 83, 137: 516 HP, casting 966 where they
stand) with two, three and four casters (1345). Retail, in all three runs:

1. A pack member going for someone: EventLogMessage 2012 (the room's PlaceName 535 / 539 / 541, 15), the battle
   music (director 0x80000001, 37) and the leader's NpcYell (563, 564, 565); 15 s later the wall shows (SetEventState
   0) with log 2013. The walls (2001699, 2001701, 2001703) spawn hidden (state 7); their lines (2001700, 2001702,
   2001704) visible. Kawari: `director:boss_room(boss, wall, line, place, pack)`, a boss arena sealed by any of the
   pack's pull (new; `spawn_boss` seals only on the boss's own).
2. The pack's last death calls the room's boss (567, 4128 HP): log 2009 (its BNpcName 455, 1) and it goes for the
   party at once. Fifteen rooms in five runs (3ec702a8, c99fe374, cc26e0ea's two, cc62ad94): it appeared 0.1-0.5 s
   after the last of the pack fell in twelve, whichever that was (the leader had fallen up to 7.2 s before); in three
   it came with one of the pack still standing at 1-5 % of its health, 1.5-1.8 s before that one fell (what decides
   those isn't known). Until 2026-11-10 the script called it as the leader fell, so its music stopped 3-7 s early
   (`questkit duty-sim 2`).
3. The boss's death: both wall and line hidden, log 2014, the music off, log 2006, and its coffers: 118, 15 and 16
   after the first room, 17 after the second, 62 after the third (every run).

The rooms' bosses cast 430 on themselves as each fight starts and every 33 s (status 208, 100, 30 s), 911 at 8 and
18 s, and 912 (hitting nobody) at 22 s (`TamTaraMiniboss_567.json`'s timepoints).

**The gimmicks** (GimmickAccessor events, 0x000F00xx; each a 2 s interaction, then the event finishes; something to
pick up, a GimmickAccessor of the Interactable kind, has no prompt, and a prompt is scene 1 with flags 0x2001, see the
Copperbell Mines below):

| EObj | What | Retail |
|---|---|---|
| 2000061 | After the first room | opens once its boss is dead: hides the barrier 2001697 and itself, log 1537 |
| 2000062 | After the second room | the same, barrier 2001698 |
| 2000057 | The key (far side) | log 2031 (item 2000244), hidden |
| 2000060 | The third room's gate | a yes/no prompt; with the key: log 1536 (0), hidden, and the pack behind it comes at once (0.4 s), as a pull |
| 2000063 | After the third room | locked (log 2005, the event finishes refused) until its boss is dead; then log 1537 |
| 2000067 | The last room's seal | logs 1537 and 1539, hidden; the cutscene (scene 3 with 26, 1, 38, 1, 0) and the last boss appears 2 s later |

The director's variables (DirectorVars, sequence 1 throughout): 62, 0, 0, 0, 0 at the start; 60, 0, 0, 1, 0 after
door 1; 56, 0, 0, 2, 1 after door 2; 56, 1, 0, 2, 3 with the key; 56, 1, 1, 2, 3 after the gate; 48, 1, 1, 3, 3 after
door 3; 1, 1, 1, 4, 7 at the seal. The script sends the same.

**The last boss** (76, 6329 HP; arena wall 2001741, line 2001085, PlaceName 543, sealed 15 s after its pull as with
`spawn_boss`): it casts 971 every 3.1 s, 988 (a hit with a small drain) every 26 s, and 987 (a 4.7 s cast, status 17
for 20 s on its target) first as it falls to 57-60 %, then 63 s later. Adds: one shield (125) at 79-80 %, a shield and
three adds (126 ×2, 127) at 57-60 %, two shields and four adds at 28-29 % (all three runs). It took no damage while a
shield stood (its HP held for the 10-15 s each one lived): `director:set_invulnerable` (new) while any 125 is alive. Each shield is tethered to the boss: the line between them is no packet of its own but the shield's SpawnNpc, whose
tether target is the boss and tether ID (Channeling row) 1, in all three runs; it goes when the shield dies, with no
other packet (`director:spawn_tethered_bnpc`). Nothing else shows the shield on the boss: no status, VFX or director
variable while one stands. No other tether was sent in the Tam-Tara Deepcroft (nor any ActorControl tether, category
35).
The shields never act nor move. Its death: the arena opens, cutscene 27 (1, 18, 0, 0), coffer 11, the duty complete.

**Coffers** (`treasure_loot`): 16 held 3556 or 2679; 118 3330; 17 3555, or 3555 and 4310; 62 3033 or 3331; 11 31426,
3787 and 31425, or 31427. 15 and 119 (119 stands by the key from the start) were never opened.

**Duty Support.** The same three members as Sastasha's (DawnContent 201, members 36, 38, 37; ContentFinderCondition 2),
at level 16 with 443, 347 and 316 HP (`party_npc::DUTY_LEVELS`), with the same kits. Their story lines: the Lancer's
14307 34.5 s in and 14309 as the first room's leader falls, the Thaumaturge's 14311 as its boss falls, the tank's
14312 26.5 s after the last seal is broken. The Marauder's chatter included 13953, now among its lines. With a player
tank (Bob's capture c99fe374 of 2026-10-28, Dags, visit 0.9): the Conjurer (39) in the tank's place, the same lines
from the same members but the last, the Conjurer's 14313 26.8 s after the cutscene; the Conjurer fell once (514 s in).

**Not here:** the shortcut (2000700, shown on retail as the first room is pulled: its pop ranges need the game's
layout files to find), log 2008 (near the key, a rect's), what statuses 208 and 17 do, the BGM of the last fight.

## The Copperbell Mines

From Bob's Chronofoil captures of 2026-10-25: `bd298651` visit 0.5 (21 minutes with Duty Support, during Into a Copper
Hell, quest 660, which unlocks it) and `69bea0b9` visits 0.1 and 0.3 (Duty Finder runs with three other players, 10
minutes each), read with `questkit chronofoil --battle` and the visits' packets (numbers only). The script's name,
`w1d1_re`, is the ContentFinderCondition's ShortCode by analogy with `s1d1_re` and `f1d1_re` (not checked against the
sheet), and the drop-in's LGB `bg/ffxiv/wil_w1/dun/w1d1/level/planmap.lgb` likewise.

**Enemies.** `questkit chronofoil --dropin 1038` gave the 42 battle NPCs seen (level 17; trash 1051 HP). The bosses
(14460, 14448, 14537), the two ambushing gigas (1398, 1403, 2103 HP) and the second boss's adds and the first and
last bosses' helpers (14449, 9020) are `nonpop`. Every kind fought has a timeline from the three runs
(`Copperbell*_<base>.json`, retail's damage to players and to the Duty Support members); the casters (1397) cast 968
(0.7 s) every 3.1 s. New action scripts: 399-402, 421, 601, 677, 913, 914, 989, 6499 (the last boss's auto-attack),
28461-28465, 28543, 28545-28547, 28549, 28760, 28762-28764; the self-buffs (402: status 8 at 226; 421: 203 at 150; 400:
53 at 50) go on the caster (`gain_effect_self`).

**Coming in.** Retail turned players to 1.788 at the entrance (all three runs, about (-254.4, 23.8, -170.7));
Kawari turned them to 0, the way the entrance circle's own layout object (2000182, bound to 4085080) faces, which is
how every InstanceContent was entered (the Sastasha and Tam-Tara runs in Bob's bundles too; Tam-Tara's retail
facing happens to be 0). Players then faced the way the InstanceContent's entrance rect does (its LGBEventRange
column, an EventRange in the layout; Sapphire's `movePlayerToEntrance`), which gave 1.5708, still not retail's; since
2026-10-30 they face retail's recorded 1.7881 ([Facing at the entrance](#facing-at-the-entrance)).

**The way through.** Retail's DirectorVars (sequence 1 throughout): data 1 (the first byte after the flag and branch,
`set_data(0, …)`; the script wrote each one byte higher, so the Duty Information window counted nothing, Bob's bundle
of 2026-10-25) is the progress (1 past the first door, 3
the second, 7 the third), data 2 whether the party holds a charge (item 2000441), data 3 how many of the doors' items
(2000442) it holds. Every gimmick is a GimmickAccessor event (0x000F00xx) with a 2 s interaction (a yes/no prompt
first for the rocks, detonators, slots and doors), then the event finishes:

| EObj | What | Retail |
|---|---|---|
| 2000159 | The first charge | the last of the first pack (4021731-4021733, whichever falls last: a 1395 in two runs, a 1396 in one) drops it: log 2069 (its BNpcName, 2000441), the EObj spawned where it fell (layout 0); picked up: log 2031 (2000441), hidden, data 2 = 1 |
| 2000160 | The first rock | with the charge: log 2059 (758), hidden, data 2 = 0 |
| 2000163 | Its lever (gimmick 79, layout 4055428; a yes/no prompt, 0 for yes) | ActorControl 413 (8, 2) on the charge set by the rock (2000161, layout 2790162), 2001559 shown, the lever (2000163) and 2000165 hidden; 10 s later 2000162 and 2000166 shown, 2001560 hidden: the way is clear |
| 2000169, 2000172 | Items by the first door | log 2031 (2000442), hidden, data 3 + 1 |
| 2001536 | The first door's slot | refused (log 2030) until both are held; then log 2060, hidden, data 3 = 0 |
| 2000170 | The first door | refused (log 2029) until the slot is used; then it and 2000171 hidden, data 1 = 1, log 2061, and the first boss appears |
| 2000178 | The second charge | shown as the first boss falls; as the first |
| 2000173, 2000175 | The second rock and its lever (gimmick 107) | as the first: 413 (8, 2) on 2001529, 2001561 shown, 2000175 and 2000176 hidden; 10 s later 2000174 and 2000177 shown, 2001562 hidden |
| 2001531, 2000179 | Items dropped by the two gigas (1400: 2790234, 2790237) | log 2069 (1303, 2000442) as each falls, spawned where it fell; picked up as the others |
| 2001537, 2000180 | The second slot and door | as the first; the door: 2000181 hidden, data 1 = 3, log 2065, the second boss appears |
| 2001532, 2001533 | Items by the third door | the second shown as the second boss falls |
| 2001538, 2001534 | The third slot and door | as the first; the door: 2001535 hidden, data 1 = 7, log 2062 |

Retail asked nothing for the pickups (the charges and the doors' items: EventStart, then 1.9 s later the log and
EventFinish, no EventScene2) and showed scene 1 with flags 0x2001 (HIDE_HOTBAR and NO_DEFAULT_CAMERA) for the rocks,
levers, slots and doors. Kawari asked yes or no for every one (flags 0x2000). Now a GimmickAccessor of the Interactable
kind goes straight to the director as it's talked to (`StartTalkEvent` in `main.rs`), and the others show retail's
flags (`GimmickAccessorEventHandler`); Sastasha's and the Tam-Tara Deepcroft's keys are pickups too. The refusals' logs are the gimmicks' own (`isGimmickFunctional`). The first lever was scripted as 2000161, which nobody can use: saying yes to its prompt did nothing and the run was stuck there (Bob's bundle of 2026-10-25); the EObj each gimmick event came from in all three runs is the one in this table. The EObjs hidden at the start (state 7 in their
first spawn) are hidden in `onSetup`. **Ambushes:** the two bigger gigas (1398 at layout 4023421, 1403 at 4023560) wait
in a pile of rock (2000168, 2000185); someone coming within 19.4-22 yalms (all three runs) hides the pile and the gigas
comes at them at once (it spawned and targeted the player in the same packet burst, display flags 0x4002B with
INVISIBLE, 0x20). 0.58-0.94 s later (all six ambushes) retail brought it into view: ActorControl 36 (1, 158) then 54
(1). The client's ActorControl handler (2026.10.16) says what those do: 36 flags the object for an update, fades it in
over a second (its first parameter) and plays ActionTimeline 158 on it (its second); 54 makes it targetable. Kawari
does the same (`director:appear_bnpc(layout, 158)`, `ActorControlCategory::Appear` and `SetTargetable`); spawned with
INVISIBLE and nothing after it, the gigas had fought the party unseen (Bob's bundle of 2026-10-25). **The last hall:** the cutscene (scene 3 with 178, 1, 38, 1, 0) began as the first player
came down past z 55 (52-56 in two runs; players waiting at 58-63 didn't start it), the boss 2.4 s later, and
ActorControl 409 (64, the director) on EObj 4217260; there was no gimmick event.

**Kottos' leaps** (the first boss, 14460; all three runs alike): three invisible helpers (BNpcBase 9020, all layout
9054923, battalion 4) come with it and stand at the arena's middle (43, −9.27, −89.56). As Kottos begins 28543 (7.7 s,
on no one, 0xE0000000) they're put (ActorSetPos, all in one tick) on three of four spots 7 yalms north, east, south and
west of the middle: the first on north or south, the second on east or west, the third opposite the first (N-E-S,
S-W-N, N-W-S in the runs). Each casts 28544 on itself there (8.7 s), 2 s apart. As each one goes off (9.0, 11.0 and
13.0 s after 28543 began, hitting nobody in any run) Kottos lands on its spot: ActorControl 239 (`SnapNextMove`: the
client's handler sets a flag in its MoveController so the next move is a snap) and an ActorMove there (speed byte 90,
y −9.78), 9.1, 11.2 and 13.3 s in; 28549 (instant, hitting nobody) 1 s after the first two landings, and 28546 (3.7 s,
on itself) 1 s after the third. The helpers go when it dies. Kawari: `onActorCast` in `w1d1_re.lua` with the new
director methods (`spawn_bnpc`'s actor IDs, `warp_bnpc`, `actor_use_action`, `jump_bnpc`, `delay`); 28549's and
28544's damage is a stand-in (28546's, 44.5) since nobody was caught by either (`Helper_9020.json`).

**Kottos' schedule** counts from its pull, the same to a tenth of a second in all three runs however long it had
stood before (5.2–10.0 s after it appeared): auto-attack 870 at 3.0 s and every 3.0 s when it isn't busy; 28545 (4.7 s,
the tank, lock-on 218) at 5.2; 28543 at 15.3 (its leaps above; no auto-attack or walking from then until 28546 lands);
28546 (3.7 s, round itself) at 29.6; 28547 (4.7 s, on someone other than its target at random: a lancer, a healer, a
ninja) at 39.1; 28543, 28546 and 28547 again 37 s later (52.3, 66.6, 76.0); then 28545 at 86.2 and 28543 at 99.4, so
from 86.2 the round repeats every 81 s with 13.2 s between its 28545 and 28543 (the first round's were 10.1 apart;
past 81 s only the Duty Support run, 101 s, shows it). Kawari: `CopperbellBoss1_14460.json` with `from_pull` (new:
the timeline counts from the pull to the half second, each point fires when due whether its target is in reach or
not, a point can repeat on its own `every`, and an action can go on its target, `other`, `itself` or `nobody`); 28549
is the director's, 1 s after each of the first two landings; `busy_bnpc` keeps it from acting on its own from 28543
to 28546. Before (Bob's bundle of 2026-10-26) its timeline counted from its spawn and only fired when it was in reach,
so it opened with 28543 and leapt nowhere (28549 came on its own); it swung its auto-attack as it began a cast, which
replaced the cast's record, so it walked and turned through its cast bars and its areas went off facing wherever it
had turned, not where they were drawn; its tank bot circled through it (sent round to a spot beyond its limit from the
player and back, every second), turning it; and the first marker's area panicked the server (an EObj asked for its
CommonSpawn).

**Which way Kottos' attacks go** (from the three runs, ActorCast rotations and who was hit; the names from the
[Console Games Wiki](https://ffxiv.consolegameswiki.com/wiki/Copperbell_Mines)): 28545 (Grand Slam) is the
tankbuster on its target. 28546 (Colossal Slam), cast on itself, is a large cone the way it faces as it begins, and it
faced its target, the tank: −1.94 with the tank at −1.94 and 1.04 with the tank at 0.97 (Duty Support run), hitting
the tank 8.7–10.5 yalms off and nobody beside or behind it; in the Duty Finder runs the players stood out of it.
28547 (Catapult) hits only the one it's thrown at, someone other than its target at random: the Marauder standing at
the same spot (5.0 yalms, 0.03 rad apart) wasn't hit, twice. Kawari's 28546 kept the facing its third leap had left
it (exactly −45° or 135°), so it went the same way every time and caught nobody, and the bots never had to get out
of it (Bob's bundle of 2026-10-26: "his cone AOE doesn't target anyone and only goes in one spot"). Now a timeline
action on `itself` faces its target as it begins (`npc_behavior`), and every NPC hit goes out facing the way its cast
was aimed (`action.rs`), not the way it turned in the tick its cast ended (its Catapult's hit swung back to the tank
there).

**The bosses** (`spawn_boss`: sealed 15 s after their pull, log 2012 (PlaceName, 15) then 2013; opened at their death,
log 2014; the battle music, 37, at the first two's pulls and off at their deaths):

| Boss | PlaceName | Wall / line (layout IDs) | Retail |
|---|---|---|---|
| 14460 (9053767, 9970 HP) | 679 | 9085524 / 9085538, and 9085522 hidden at its death | 28545 (4.7 s) at 2 s and every 81 s; 28543 (7.7 s, hitting nobody, with its three helpers' 28544) then 28549 twice, 28546 (3.7 s) and 28547 (4.7 s) every 37 s, the same to a tenth of a second in all three runs. Coffer 52 |
| 14448 (9040077, 11383 HP) | 680 | 9089361 / 9089385, and 9089366 | From its pull: 28462 (3.7 s) at 6.2 s, 28461 on the tank at 17.5 s (lock-on 218; only when no 28463 has come first, the Duty Support run); 28463 on itself (2.7 s) as its health falls to 80, 50 and 25 % (75.5-76.9, 42.6-49.8, 14.8-24.6 % as it began: 13.1-25.5 s in, its timing different in each run), each followed 8.6 s later by its six helpers' 28465 (5.7 s, 121-127; see below) and 22.3 s later by 28462 (if no 28463 has come by then). Kawari: `hp_below`, `restarts` and `after` points (new). Coffers 53 and 59 |
| 14537 (9060676, 10582 HP) | 681 | 9082207 / 9082214 | From its pull: 28762 (on itself) at 8.2 s; from 22.0 s every 47.7 s 28760 (on no one; the middle, its five helpers' 28761, 127, see below), 28762 14.2 s later, 28764 on the tank 12.1 s after that (lock-on 218), 28763 (on itself) 10.3 s after that, the same to a few tenths in all three runs. Cutscene 179 (1, 18, 0, 0), coffer 51, the duty complete |

The walls share their EObj ID with a line (2001526 for the first boss's, 2007457 the second's, and 2002735 is a line
of both the second's and the third's), so the script names them by layout ID: `hide_eobj`, `show_eobj`,
`delete_eobj` and the boss arenas now take either (`Instance::find_object_by_eobj_or_layout_id`: the EObj ID first).
**The director's timer** (since 2026-11-29; Bob: "if the director needs to tick more often to get more accurate
results wouldn't that tip you off to the fact we should probably increase it's response time"). A director did things
only on the server's half-second tick, so whatever a script timed came up to half a second off (a quarter with
`director:delay`). Every 100 ms now (`director::director_timer_tick`, `DIRECTOR_TIMER_MILLISECONDS`, from the
server's 20 ms task loop) the script's `onTimer(director, now)` is called if it has one, and the director's due
tasks are run (those just queued and `delay`'s, due within half a timer tick of their time). `director:now()` is
the same clock, in seconds from the server's start. `onUpdate` (everyone's health and whereabouts) is still every
half second. The dungeon framework's `D:after(seconds, fn)` runs on it (`Dungeon:timer`, the framework's own
`onTimer`, so every duty written with it), and The Ultimate Weapon's last battle's `after`: a step lands within
0.05 s of its time. Where there's no clock to read (a test's director) the updates are the clock, as before. The
simulators call `onTimer` every 0.1 s between updates. **Not on it**: an NPC's own timeline (its JSON's casts)
still steps with the behaviour tick, half a second.

`director:eobj_control(eobj, category, params)` (new) sends an EObj an ActorControl Kawari has no name for (413 for the
blasts, 409 for the last hall). Where several objects of one EObj are out with no layout ID to tell them apart (the
seven the last battle's helpers leave, `quest-battles.md`), `eobj_control` and `delete_eobj` take a last argument
(`director::WhichEObj`, 2026-11-28): `true` for every one of them, or a position for the one nearest it;
`spawn_eobj`'s sixth argument is the object's facing.

**Coffers** (`treasure_loot`): standing from the start 65 (never opened), 57 (3554) and 58 (3033 or 3035); 52 held 3554,
3554 and 4310, or 3555 and 4310; 53 3034, 3033 or 3035; 51 31423, 3786, 31428 and 33130, or 3781 and 31427; 59 was
never opened.

**Duty Support.** The same three members at level 17 with 476, 372 and 339 HP (`party_npc::DUTY_LEVELS`). Their story
lines: the Thaumaturge's 14315 40.3 s in, the tank's 14318 6.8 s after the first boss appears, the Lancer's 14320 4.8 s
after the second blast clears the way, the Thaumaturge's 14322 as the second boss is pulled, the Lancer's 14324 29.4 s
after the last boss's cutscene begins. Chatter: 13962, 13964, 13972, 13974, 13953, all already among their lines. With a
player tank (Bob's capture c99fe374, visit 0.14): the Conjurer in the tank's place, and the Thaumaturge's 14319 6.2 s
after the first boss appeared instead of the tank's 14318; the rest as before.

**The second boss's lines** (14448; all three runs alike): its six helpers (BNpcBase 14449, all layout 9040086, 369
HP, never fought nor killed) come with it. Each 28463 (2.7 s, on itself) lands 3.0 s after it begins; 1.0 s later the
boss grows (ActorControl 48, ModelScale 16, then 17, 18: the client's handler sets ModelContainer.ModelScaleId and
multiplies the base scale by the row's) and the six are put on its middle (ActorSetPos to (27, −37.96, 114)); they use
28464 (instant, an AoeEffect8 on no one) facing the way they'll cast, 0.6 s later leap to their spots (ActorControl
239 and an ActorMove, speed 0), and 4.0 s after that cast 28465 (5.7 s, a line, 121-127 to whom it caught) facing
outward. Two stand on a diagonal, (14.27, 126.73) facing −0.785 and (39.72, 101.24) facing 2.356, or (39.72, 126.73)
facing 0.785 and (14.27, 101.24) facing −2.356; four in a row at z 113.97 (x 45.0, 32.97 facing east, 20.98, 8.99
facing west) or a column at x 26.99 (z 131.98, 119.98 facing north, 107.99, 95.99 facing south). Each round picks the
diagonal and row-or-column at random (A+row, B+row, B+column in the Duty Support run, A+column, B+row in the Duty
Finder runs). They set their target on the player 1.3 s after the leap (not sent here). With the boss they go (no
ActorControl 417 for these). 28462 (3.7 s) is cast on no one at a point on the ground near a player (Kawari aims it
where its target stands).

**The last boss's lines** (14537; all three runs): its five helpers (9020, all layout 9060684) come with it. Before
each 28760 (5.7 s, on no one) it walks to the arena's middle (−100.41, −57.79, 6.67), and as it begins they're put
(ActorSetPos) facing the middle: four 14 yalms out, on an axis (north-south or east-west) and each end of it turned 60
degrees the same way, and one 7 yalms out across the axis on the side the turn leaves open (0, 60, 180, 240 with 270;
90, 150, 270, 330 with 0; 0, 300, 180, 120 with 90, in degrees from north: Duty Support's two rounds and both Duty
Finder runs). 3.0 s later they cast 28761 (5.7 s, a line, 127 to the one player caught); 1.1 s after 28760 lands the
boss gets ActorControl 239 and an ActorMove where it stands, and goes back to its target. As it dies, each helper gets
ActorControl 417 with no one (0xE0000000; Kottos' three too) and they go.

**28462's and 28760's effect** (what Kawari can't yet send): on whom they reach, two effect entries, `kk 00 1b 00 00 00
00 80` then the action ID (`2e 6f`, `58 70`), where the first byte is different for each target (0x42, 0x6B, 0x70, 0x82
in the runs) and isn't a known effect kind; no damage. Probably a knockback or a draw-in whose kind is the first byte;
not decoded (it needs the client's ActionEffect handler, or a sheet). The scripts send no effect.

**Death mid-cast.** A boss that dies casting: ActorControl 15 (CancelCast) with 540, 1, the action, 1, then the death
animation (the second boss, 28462). Kawari: `kill_actor` cancels an NPC's pending casts and sends it so.

The helpers are held (`director:hold_bnpc`): `npc_behavior` leaves them alone, so they don't notice, chase or follow a
timeline; they only do what the script has them do. Damage of 28544 and 28549 (Kottos', nobody caught) is a stand-in.

**Not here:** the helpers' SetTarget on the player, the shortcut, the end's log 9393 (24200), what 28462's and 28760's
effects are, statuses 8, 18, 53, 203, and ActorControl 15 (0, 1, 28764, 0) just before 28764 lands.

## The Thousand Maws of Toto-Rak

From Bob's Chronofoil captures of 2026-10-30: `caa5e908` visit 0.15 (27 minutes with Duty Support, during Into the
Beast's Maw, quest 514, which unlocks it; one death and a walk back in), `1fac2416` visit 0.15 (a Duty Finder run
with three other players, 10.6 minutes) and `2528a32d` visit 0.14 (another, 9.2 minutes, which checked everything
below: the same webs, objectives, adds, tail, eggs and spots), read with `questkit chronofoil --battle` and the visits' packets (numbers
only). The script's name, `f1r1_re`, is the ContentFinderCondition's ShortCode (row 1, checked against the sheet) and
the drop-in's LGB is `bg/ffxiv/fst_f1/rad/f1r1/level/planmap.lgb` (TerritoryType 1039's `Bg` folder; the LVB's own
list not checked: the server log says "Loaded dropin" if it matched).

**Enemies.** `questkit chronofoil --dropin 1039` over the three captures gave the 50 battle NPCs seen (level 24; trash 1340
HP). The bosses' adds and eggs (260, 271, 572: one layout ID per kind, spawned again and again) and the last boss (259)
are `nonpop`; the room bosses (270) stand from the start, untargetable (their display flags, 0x8, as retail's spawn).
The last boss's tail (266) had no layout ID on retail (it comes off the boss); Kawari spawns by layout ID, so it has
the fork's 99000266 in the drop-in. Every kind has a timeline from the two runs (`TotoRak*_<base>.json`): the casters
(1356, 1358) cast every 3.1 s instead of auto-attacking, 1353, 1357, 1359 and 1360 use a weaponskill every 4.4-7.8 s,
1355's 364 and 1360's 345 poison (status 18, 15 s), the room bosses' 1014 every 6.4 s round themselves poisons everyone
(status 2089, 15 s). Retail's ActionEffect for an action that only poisons gives the tick with the status (kind 14,
status, tick, 50: 57 on the player, 19 on a Duty Support member for 1014); such an action's `recorded_amounts` is now
its tick (`action.rs`, `set_npc_periodic_damage`; a DoT is otherwise scaled as its hit was, and these have none, so it stayed
what the script worked out). New action
scripts: 345, 346, 364, 697, 698, 701, 702, 704, 730, 1014 (344, 390, 968, 970 and 977 were there).

**The webs.** Six webs close the way (the director's map effects 0-5, set up as Kawari does every InstanceContent's);
each burns away (DirectorMapEffect, state 1, timeline 2) as the last of the pack guarding it falls, its health at 0,
whoever that was, in all three runs: 9074838-9074840, 9074846-9074849, 9074872-9074875, 9074881-9074883, 9074888-9074890,
9074898-9074900. The second and fourth open a room, and with them its boss (270) becomes targetable (ActorControl 54 in
the same tick, `set_targetable`). The web's collision isn't known to
Kawari's: party NPCs get past a web by walking on through a wall after 2 s, as they do any wall in a duty.

**The objectives.** Toto-Rak counts its progress with the duty's objectives (InstanceContent 1's six, InstanceContentText
33300-33305), not DirectorVars (sent once, all 0): ContentDirector events 0x80000016 `[done, 1]` and 0x80000015 `[next,
0]` (`director:objective`), the same in all three runs: entering the first room (0), its boss (1), entering the second (2),
its boss (3), entering the last (4), the last boss (5, with no next). A room counts as entered as the first player
reaches it, about its line: 23.3 and 23.7 yalms from the first boss (a position at 23.7 didn't, before), 22.1, 22.3
and 22.1 from the second (24.0 didn't), 41.0, 41.7 and 40.7 from the last (43.0, 43.6 and 43.1 didn't), whoever it was
(another player in both Duty Finder runs): `reach` 23.5, 22.5 and 42.0.

**The rooms** (`boss_room`: sealed 15 s after the boss's pull, log 2012 (PlaceName, 15) then 2013, the walls hidden at
the start as retail spawned them; opened at its death, log 2014):

| Boss | PlaceName | Wall / line / barrier (layout IDs) | Retail |
|---|---|---|---|
| 270 (3642541, 6248 HP) | 523 | 9089607 / 9089609 / 9087967 | The battle music (37) at its pull, off at its death; the barrier on the far side (EObj 2002872, standing from the start) hidden at its death. 1014 0.1-0.7 s after its pull, then every 6.4 s. Coffers 22 and 21 |
| 270 (3642543, 6248 HP) | 522 | 9089610 / 9089612 / 9087976 | The same, and two adds (271, both layout 3656529, 467 HP) at 50 % (49.8, 45.7, 48.2 %), always at the same two spots. Coffer 23 |
| 259 (3446839, 10451 HP) | 612 | 9089456 / 9089470 | See below. Coffer 27 |

**The last room.** Reaching it: objective 4 done, cutscene 95 (scene 3 with 95, 1, 38, 1, 0; flags 0x8502403),
the weather 19 (forced, 20 s fade) and the boss 2.5 and 2.8 s later; at its death the cutscene 173 (1, 18, 0, 0), the
weather 2 (4 s), coffer 27, the duty complete. The boss, from its pull (both runs to a few tenths): 697 (instant, on its
target and those in front) at 7.6-9.1 s then every 27.6; 701 (2.2 s, round itself) at 16.1-17.4 then every 36.6 (30.7
to 51); 698 (1.2 s) at 25.1-25.3 then every 27.8, on someone other than its target, and 4.7 s after it began an egg
(572) lands where they stood (`onActorCast`'s target position); 5.0 s later the egg casts 730 round itself (2.7 s: a
hit, status 2089) and it dies 2.1 s after that (`kill_bnpc`). Two adds (260, layout 3862492) at 75 % (74.7, 73.9, 74.5 %)
and two at 30 % (29.5, 28.6, 30.0 %), at the same four spots every time. At 55 % (it came at 54.2, 47.1 and 52.1 %:
retail waited for what the boss was doing, and in the third run its 701 ended just after the health fell past 55) 704 on itself, then 702 2.7 s later: as it begins the tail (266, 1278 HP) comes off where
the boss stands, the boss gets ActorControl 31 `[0, 0, 0, 1]` and 30 `[0, 1, the tail's actor ID, 0]` and log 2016
comes; while the tail stands 702 again every 30.8 s; the tail's death: ActorControl 20 `[64]`, 30 `[0, 2, the tail, 1]`
and 31 `[0, 0, 0, 0]` on the boss (`bnpc_control`). What 30 and 31 do isn't known (Kawari has no name for them).

**The slime** (`server/status_floor.rs`, `resources/data/status_floors.json`; Bob's bundle 20261030-171016: it gave
nothing). The slime at the last room's entrance (x about 199 to 207.5, z -137.5 to -144) and in patches on the boss's
platform (about (228, -150)) gives status 67 with param 30 while a player stands on it: ActorControl 20 (GainEffect)
`[67, 30, 0]` and a StatusEffectList with it (source 0xE0000000, no time limit) as they step on, ActorControl 21
(LoseEffect) `[67, 30, 0xE0000000]` and the list as they step off, within a quarter second of the position update
that took them there; a jump over it gave nothing until the landing. 17 times in the three runs (5 to the recording
player). It's a surface of its own, raised above the floor: on it, retail's players stood at y -38.98 to -39.13, beside
it on the platform at -39.29. So Kawari tells it by its collision material: each triangle of a zone's collision now
keeps its PCB polygon's material (`kawari-navimesh`, collision file version 3; version 2 files still read, without
them, and a zone with status floors has its navmesh made again), and the floor's materials are those under eight
points recorded on it, checked against eight beside it ("Status floor 67 (param 30) in 1039: materials [...]" in the
server log, or a warning that it was left out). A player in the air (no floor within half a yalm) keeps what they
had. Any duty can have such floors: an entry in `status_floors.json` with retail's points.

**The exit.** Toto-Rak's exit is EObj 2000683, not 2000139 (whose EObj Data, GimmickAccessor 5, it shares): retail spawned
it hidden and showed it (SetEventState 0) as the duty was complete. Kawari now hides every event object whose gimmick is
a duty exit (GimmickAccessor of the DutyExit kind, `Zone::exit_eobjs`) and shows them all with `complete_duty`
(`LuaDirectorTask::ShowExits`); it only knew 2000139.

**Coffers** (`treasure_loot`): 22 held 7035 or 31446; 21 2749 both times; 19 3584 both times; 29 3093 or 3095; 23
3093, 3095 or 31442; 25 2159 or 1696; 27 38470, 31443 and 1907, or 2117. 19, 29 and 25 stand from the start: each came
into view as the players came near (25 3.7, 4.0 and 10.1 s after the fifth web burned, so not the director's). No wiki
pools yet.

**Duty Support.** The trials' three: the Marauder (40), the Thaumaturge (42) and the Conjurer (43), at level 24 with
842, 583 and 588 HP (`party_npc::DUTY_LEVELS`; the Lancer, 41, wasn't there: 639 is a guess). Their story lines: the
tank's 14331 18.1 s in, the Conjurer's 14336 as the first room was entered, the tank's 14337 10.6 s after the last
room's cutscene began. Chatter: the Marauder's 13951, 13952 and 13953, the Thaumaturge's 13972 (now among their lines).

**Not here:** the shortcut (2000700, GimmickAccessor 74; shown by the time of the Duty Finder run's wipe, after the
second room; its pop range needs the game's layout files), what 30 and 31 on the last boss do, the event object retail
put near it 4.0 s into each 702 (EObj 2000404, the director's, not in the layout: hidden as the tail died, deleted 3.4 s
later; `spawn_eobj` can now spawn one the layout hasn't, since Haukke Manor, but this script doesn't yet), the item every player got as the duty was complete (log
789 and 1232 with it: 3095, 31443 and 2013 in the three runs), the webs' collision, status 9 (an auto-attack's, twice).

## Haukke Manor

From Bob's Chronofoil captures of 2026-11-02: `5d9c7d7f` visit 0.2 (48 minutes with Duty Support, during Skeletons in
Her Closet, quest 801, which unlocks it; one death and the shortcut back) and `e7580e0d` visits 0.1, 0.3 and 0.5 (Duty
Finder runs with three other players: twice as the tank, once as the healer, 9-12 minutes each), read with `questkit
chronofoil --battle` and the visits' packets (numbers only). The script's name, `f1d2_re`, is the ContentFinderCondition's
ShortCode by analogy with `f1d1_re` (not checked against the sheet: the server log says if `content/f1d2_re.lua` isn't
found); the drop-in's LGB is `bg/ffxiv/fst_f1/dun/f1d2/level/planmap.lgb` (Bob's dump of it, 2026-11-02, has the
event objects, pop ranges, event ranges and coffers named below).

**Its invisible walls.** The edge of the sunken space by the west wing (z 45, x -32 to -21) is closed by BgParts whose
collision is a simple shape (3819851, 3819852: boxes 2.4 yalms wide, 5.4 high; 3867912: 3.1 wide, 3.9 high), from
Bob's `bg.lgb` (2026-11-02). Kawari's collision has them since collision version 4; before, the tank bot and three
enemies walked off that edge to the cellar ([Party bots](party-bots.md)).

**Its doors.** The layout places one door shared group (`sgbg_f1d2_a1_door1.sgb`, `_door2`, `_door4`; the cellar's
`sgbg_f1d2_b1_door*.sgb`) in each doorway, most of them open (`BG_a1_open_door`: the hall's east doors at x ±49, z ±36;
x 16.5, z 69.3 and 84.6; x -23.3, z 0; x -16.5, z 69.6) and some shut for good (`BG_a1_close_door`). Those an event
object controls (the keys' doors, the bosses') follow the director. Kawari had every one shut; since collision version 5
the open ones are open ([Party bots](party-bots.md)).

**Enemies.** `questkit chronofoil --dropin 1040` over the two captures gave the 57 battle NPCs seen (level 28; trash
2420 HP, 276 1210). The pair (273, 274) and the last boss with its adds (14504, 14505, 14506) are `nonpop`: the
director spawns them; the first boss (272) and the floating eyes (275, 14698) stand from the start. Every kind has a
timeline from the four runs (`HaukkeManor*_<base>.json`): the casters (1368, 273) and the eye 275 cast every 3.1-3.2 s
instead of auto-attacking; the first boss casts 489 and then 855 every 18.4 s and 705 on a player every 50.8 s; the
last boss's rotation (`from_pull`) was the same to a few tenths of a second in all four runs. New action scripts: 378,
488, 489, 510, 514, 705, 855, 859, 860, 28640-28649, 29709, 29710, 29776 (`HaukkeManor*`).

**The keys and doors** (GimmickAccessor events, 0x000F00xx). Something to pick up has no prompt: the event starts, an
EventAction 21 runs 2 s, then log 2031 with the item, the object hidden (ActorControl 54 0 and SetEventState 7) and the
event finished. A door is a prompt (scene 1, flags 0x2001), then EventAction 24 for 2 s, log 2059 with a parameter of its
own, the door hidden the same way. Every run the same. Kawari ends the bar with ActorControlTarget EventAction `[0, id]`
on the object since 2026-11-07 (`QueuedTaskData::CastEventAction`), as retail does for a quest battle's (In the Eyes of
Gods and Men's rosary) and as the quests' bars always were:

| EObj | What | Retail |
|---|---|---|
| 2000302-2000305 | the keys lying about (item 2000260) | each counts one more key held (director data 0) |
| 2000329, 2000337, 2000343, 2000344 | the plain doors | each uses up a key (log 2059 `[757]`) |
| 2000324 | the first boss's key (2000263) | dropped where it fell (spawned as it died, args2 1282): data 1 \|= 1 |
| 2000355 | the door it opens | log 2059 `[655]`; the key isn't used up |
| 2000325 | the cellar's key (2000264) | data 1 \|= 4 |
| 2000356 | the cellar's door | log 2059 `[756]`; the pair come out 0.4 s later |
| 2001235 | the pair's key (2000259) | dropped where the last of the two fell (spawned, args2 66818, not in the layout): data 1 \|= 2 |
| 2001233 | the stairs up | without the pair's key, its own log 2004 and the event refused (EventFinish result 0x65), no prompt; with it, the prompt, EventAction 24 and log 2023 `[0]` |
| 2012969 | the way back up from the cellar | shown as the pair fall; a prompt (yes answers 0, no 1), then its own log 2049 (from GimmickAccessor 0x41A's handler) and the party at the entrance (pop range 9228207); no does nothing (Kawari warped either way until 2026-11-03: Bob's bundle 20261103-130104) |

The rest of the keys' series (2000306-2000308) and of the doors' (2000331, 2000339, 2000345), never used in the four
runs, are taken to work the same; 2000338 stood open (spawned in state 7, every run). The script shows every closed
door at the start (as retail spawned them, state 0), so they're the director's gimmicks: bots and enemies don't walk
through them before they open (Bob's bundle of 2026-11-02: the tank bot went up through the locked stairs). The director's variables
(DirectorVars, sequence 1 throughout) are those two numbers: 0, 0 at the start; 1, 0 with a key; 0, 0 through a door;
1, 1 with the first boss's key; 2, 1, 1, 1, 1, 5 and 1, 7 as the rest come. The script sends the same (checked with
lupa, the Duty Support run's steps).

**The first boss** (272, 17136 HP, standing in its hall; arena wall 2001605, line 2001604, PlaceName 604): its pull
seals the hall (log 2012 `[604, 15]`, 15 s later the wall and log 2013), starts the battle music (37) and shows the
shortcut. Its death: log 2069 `[423, 2000263]` (its BNpcName, the key), both wall and line hidden and 2001236 (the way
on, standing from the start) too, log 2014, the music off; coffers 73 by it and 70 and 71 in the cellar.

**The pair** (273, the caster, 7068 HP; 274, the fighter, 7768 HP; wall 2001607, line 2001606, PlaceName 609): out of
the cellar's door, both going for the party together (8 s later, as it came in); the room opens as the **last** of them
falls, whichever it is (273 in one run, 274 in three): log 2069 with that one's BNpcName (426 or 427) and the key,
2012969 shown, the walls hidden, log 2014, coffers 77 by them and 69 upstairs. Kawari: `boss_room` called for each of
them with the same wall now makes one room of them (sealed by either's pull, opened as the last dies:
`DirectorData::on_actor_death`).

**The eye at the last room's door** (275, 8568 HP, layout 3633689, in the corridor before it): it never dies. Below
60 % (retail's four runs: 59.9, 58.1, 57.5 and 57.9 % by the hit that crossed it) it gives up the fight: ToggleWeapon off
and SetBattle 0 from it, SetBattle 0 to the party, an unknown packet (opcode 942, `[the eye, 1]`), its cast cancelled
(CancelCast `[537, 1, 514, 0]` in the run it was casting), its target dropped, its health back to full over the next
second; it runs (speed 60) along the corridor to x 24.5-25.4, z 0 (1.7-2.6 yalms short of the door, at 22.8), 1.8 to 8 s
depending on where it was. As it gets there the door (2000357) opens (SetEventState 7) and the director's cutscene
starts at once (scene 3: 170, 1, 38, 1, 0); it drifts on through the doorway at a walk (speed 20) and is deleted 1.1-1.4
s later. Kawari (`f1d2_re`, since 2026-11-03): below 60 % `set_invulnerable`, `set_notice` off and `retreat_bnpc` to
(24.5, 17.07, 0); within a yalm of there (`onUpdate`'s `info`) it's held, walks on to x 23.3 (`move_bnpc`, speed 20),
the door opens with the cutscene, and it's despawned 1.3 s later. Killed some other way, the door opens all the same.
Before, the script waited for a player to come into an event range by the door, which they couldn't reach with it shut
(Bob's bundle 20261103-121655: the eye killed, the door never opened).

**The last room.** The door opening with the eye plays the cutscene (above); the last boss (14504, 21063 HP) and 14505
(714 HP, untargetable by its display flags) are there 2.4 s later. The boss's pull seals the room (log 2012 `[608, 15]`,
then the wall 2000357 again and 2013); 14505 joins in 15.4 s after the pull and 14506 (2142 HP) comes 34.0 s after it,
the same to 0.1 s in all four runs whatever the boss's health (88, 47, 43, 55 %). Its death: log 2014, the walls
(2000357, line 2001080) hidden, the exit shown, the clear rewards (log 9393 `[39000]`, the first clear's EXP, and 2163
`[4300, 3800]`, the first-timer bonus), cutscene 171 (1, 18, 0, 0), 14505 gone, coffer 79.

**The last boss's fight** (since 2026-11-03; Bob's Chronofoil captures, the four runs of 2026-11-02 and 25342d59 of
2026-11-03, the same to a tenth of a second whenever it got that far): its timeline (`HaukkeManorFinalBoss_14504.json`)
has each action at its cast's start, every 63.1 s from 37.2 s: 28646 on a player, 28640, 28649, then 28644 and 28643 as
28649 lands, 28645, 28644 and 28640 (until 2026-11-03 the times were when each landed, so every cast came about 4 s late
and 28644 and 28643 came before the 28649 they follow; the first boss's 855 and 705 too, 3 and 4 s). The director
(`f1d2_re`'s `onActorCast`) plays the rest:

| Retail | Kawari |
|---|---|
| 28640 (4.0 s cast, on itself): 5.1 s after its cast began, the eye (14505) is put by the room's middle (-2.5, 17, 4: ActorSetPos, then ActionTimeline 7747 on it); 5.2 s later the eye casts its gaze (28648, 4.7 s bar) and 8.1 s after that plays 7737 | `warp_bnpc`, `play_action_timeline`, `actor_use_action` on the eye, held (`hold_bnpc`: it neither moves nor acts on its own; its timeline has no rotation now, it had a gaze every 34.2 s) |
| Its second 28640: 14506 comes 5.3 s on, unseen, and shows 0.85 s later (ActorControl 36 with ActionTimeline 158, 54) | `spawn_bnpc`, `appear_bnpc(…, 158, 0.85)`, `set_hate` (it was a fixed 34 s after the pull, and never shown) |
| From the third 28640 they take turns: the eye by a wall, at (-4.5, 17, 22) or (-4.5, 17, -14) (three runs and two), its gaze 7.2 s after, then by the middle again | the same, the wall at random |
| 28644 (instant, no target): the first as it's pulled; then each one leaps it (SnapNextMove, ActorMove speed 90) 0.8 s on beside the eye by the wall (x -0.5, the eye's z), where it stands 4.9 s, or 0.7 s on back to the middle (-7.52, 17.26, 3.98) | `jump_bnpc`; `root_bnpc` (new) for the 4.9 s |
| 28643 (instant, everyone in 100 yalms) 1.4 s after that 28644: the two Seduced statuses, and each player walked to it for 3.0 s, while the eye's gaze is cast | `effects:walk_to_caster(3.0, 4, 1132)` ([Combat: walked to the caster](combat.md)); the gaze lands 1.7 s after the walk ends, on those still facing the eye |

**The shortcut** (2000700): shown as the first boss is pulled, taking the party outside its hall (pop range 11438017;
retail's warps put them at (-41.2, 0, 12.5)), and from the pair's pull outside theirs (11438018, (-30.8, -18.8, 0.4)).
Outside the last room (11438019) from its cutscene isn't seen on retail. Kawari's shortcut gimmick now takes a pop range
of its own when its GimmickAccessor has one (Param1) and isn't the duty's shortcut, with its line (Param2) from its own
handler; if 2012969's isn't a shortcut, the script sends the party up itself (`director:warp_to_pop_range`).

**Coffers** (`treasure_loot`): 66 and 68 stand from the start; 73 held 31464, 31464 and 4122, or 31456 and 4112; 77
31459 and 4451, or 31451 and 4445; 79 9198 (the Duty Support run's, alone), 31466 and 2165, or 31460 and 1844; 68 4116.
70, 71 and 69 were never opened. No wiki pools yet.

**Duty Support.** The trials' three: the Marauder (40), the Thaumaturge (42) and the Conjurer (43), at level 28 with
1026, 710 and 717 HP (`party_npc::DUTY_LEVELS`; the Lancer, 41, wasn't there: 779 is a guess). Their story lines: the
Marauder's 14339 24.7 s in and 14345 as the first boss is pulled (retail: 3.9 s before, as the party came into its
hall), the Conjurer's 14344 32.8 s in and 14349 12.6 s after the last room's cutscene began, the Thaumaturge's 14347 as
the last of the pair fell. Chatter: the Marauder's 13951, 13952, 13953 and 13961 (now among its lines), the
Thaumaturge's 13972.

**Not here:** the stairs' locked log comes from the director after a prompt (retail: from the gimmick, with no prompt);
the exit's log 1534 `[6]`; what 28640, 28644 and 28649 (on the last boss itself, no effects) and the eyes' gazes do; wiki loot
pools. (The director events seen there are the time left, 0x80000004, re-sent every 300 s, and the duty's time flags,
0x40000007, both sent: above.)

## Brayflox's Longstop

From Bob's Chronofoil captures of 2026-11-03: `44df02fc` visit 0.20 (34 minutes with Duty Support, during The Things
We Do for Cheese, quest 832, which unlocks it at its sequence 3) and `c9145fdc` visit 0.14 (14 minutes, the Duty Finder
with three other players), read with `questkit chronofoil --battle` and the visits' packets (numbers only).
ContentFinderCondition 8 (ShortCode `s1d2_re`, from the sheet), territory 1041 (`ffxiv/sea_s1/dun/s1d2`), InstanceContent
8; the drop-in's LGB is `bg/ffxiv/sea_s1/dun/s1d2/level/planmap.lgb`. Bob dumped it and `bg.lgb` on 2026-11-03 (read
with physis' `Lgb`, numbers only): the event ranges, pop ranges and SharedGroups below are its. Retail's sequence was
1 throughout; both runs' DirectorVars were the same.

**Enemies.** `questkit chronofoil --dropin 1041` gave the 57 battle NPCs seen (level 32; trash 2258 HP). What the
director brings (new actor IDs on retail) is `nonpop`: the first boss (423) and its adds (424, 425, 426), the enemy and
goblin after it (1046 at 3992769, 420), the two ambushes (1044s 3977699-3977701, 3977704-3977705), the second boss
(990), its add (991) and the goblin who fights it (422), the third boss (427), its blobs (1064) and the dragon (429), the
last boss (14533) and its fourteen helpers (BNpcBase 9020, no layout ID on retail: the fork's 99009020), and three
goblins after the clear (4107001, 4107000, 4106998, from the Duty Finder run). Event NPCs: the key's (ENpcResident
1004346, layout 4000399) from the start, three (1043371, 1043373, 1043374) on the terrace after a Duty Support clear.
The goblins (420, 421, 422) carry retail's character flag 0x2 but are BNpcBase battalion 0, on the party's side. Every
kind fought has a timeline (`Brayflox*_<base>.json`: `players` from the Duty Finder run's four, `npcs` from the Duty
Support members); new action scripts: 322, 365, 448, 498, 505, 506, 508, 519, 564, 920, 979-982, 984, 985, 990-992,
1010, 1393, 28656-28660, 29617, 29618 (`Brayflox*`). 982 gives status 60 and no damage; 505, 506, 508, 448, 498, 29618 and
28660 caught nobody in either run.

**The way through** (EObj IDs; doors are GimmickAccessor events 0x000F00A2-A6). Retail's DirectorVars: data 0 the key
held, data 2 and 3 the progress (1 the key, 2 the first boss, 4 the second, 8 the terrace door; data 3 alone 16 at the
clear): 1, 0, 1, 1; 0, 0, 1, 1; 3, 3; 7, 7; 15, 15; 15, 31. The script sends the same (checked with lupa). Where the
runs differ, both are given.

| What | Retail |
|---|---|
| The dragon by the entrance (989, untargetable) | ActionTimeline 1385 3.7 s after DutyCommence, gone 10.3 s later |
| The key's event NPC (ContentNpc 1, handler 0x190001) | scene 4 (flags 0x2000); on its return log 2031 `[2000521]`, EventFinish, the variables; at once (0.4 s, 0) the first boss and three 425s in the pond. Another player's talk reaches everyone as the log and variables |
| 2001462, the pond's door | a prompt (scene 1, 0x2001), EventAction 24 for 2 s, log 2059 `[759]`, state 7, map effect 7 (state 1, timeline 2) |
| The first boss (423; wall 2001584, line 2001585, PlaceName 687) | log 2012 `[687, 15]` as it and its adds were pulled, the shortcut (2000700, by the entrance at (113.3, -1.2, 59.1)) shown, BGM 37; 2013 15 s later. Its waves: log 2052 and three adds 60.1 s after the pull (both runs), then every 55 s, each going for the party at once; the kinds a new mix each time (425, 425, 426; 426, 425, 425; 425, 424, 426 twice), the first wave at the same three spots in both runs |
| Its death | log 2014, 2059 `[760]`, 2001463 opened, map effect 8, BGM 0, coffer 109; an enemy (1046) and a goblin (420) running at it (143 twice, about 5 s later; 148 or 149 and ActionTimeline 957 3.6-4.1 s after the enemy fell, which drops coffer 105); the tank's line 14354 8.4 s later; the second boss 13.4 and 14.1 s later; the goblin on the ledge (4155136) calls 145 every 15 s from 18.9 and 23.0 s on |
| The ambushes | three 1044s by the goblin 4000414 as a player entered the event range 4000437 (both runs: 0.15 and 0.42 s after the first position update inside it), two by 4000410 as one entered 4000429 (0.4 s after; the Duty Support run only: the other party never went that way, and they never came), going for the goblins (145 from each; 146 15.8 s later from the first once); the first pack cleared drops coffer 106 (the second in one run, the first in the other) and its goblin cheers 3.3-3.5 s after (148 or 149, 957) |
| The second boss (990; wall 2001586, line 2001587, PlaceName 688) | at 80 % (both runs) its add (991) and a goblin (422, level 20, the party's side), fighting each other; boss and add hold the room together: it opened as the last of them fell (the boss in one run, the add 12 s after the boss in the other). The boss's 984 only after the add fell (3.7 s after, every 30.8 s). The goblin's lines: 150 18 s in, 151 with its 991 and 156 4 s on, 155 with its 990 and 157 6 s on, 158 5.0-6.3 s after the room opened |
| The room's opening | log 2014, 2059 `[761]`, 2001464 opened, map effect 9, coffer 110, the healer's 14357, the third boss spawned |
| The third boss (427; wall 2001588, line 2001589, PlaceName 689) | a 1064 2.6-2.9 s after each 979 where its target stood; at 20 % (both runs) the dragon (429), spawned unseen, Appear 0.6-0.8 s later with 564 on everyone, log 2055 at 4.6-4.8 s, 29618 at 13.1-13.3 s; it leaves as its health falls below 71 % (at 70.7 % 24.2 s in, and between 71.6 and 67.2 % 15.9 s in): untargetable, ActionTimeline 1385 1.4-2.3 s later, log 2056 7.0 s later, deleted 12.1-12.2 s later; the room opened (log 2014, 2059 `[762]`, 2001465, map effect 10, coffer 111, the healer's 14359) as it was deleted, the boss having fallen 4.6-4.9 s after the dragon came: **the dragon kills it**, Kill and SetMode dead with no hit, at 18 % in capture 44df02fc (`BOSS3_CRUSHED_AFTER`, 4.85 s after the spawn, since 2026-11-10; Kawari's lived on until the party wore it down, Bob's bundle 20261110-111747). 2001465 refused a player before that (EventFinish 0x65) |
| 2001466, the terrace door | no prompt, EventAction 24 for 2 s, log 2059 `[691]`, state 7, the variables 15, 15 |
| The last boss's cutscene | scene 3 (184, 1, 38, 1, 0) as a player entered the event range across the top of the slope (4105944: 0.03 s after the first position update inside it, at (-67.4, 33.4, -234.5)); the boss (14533; wall 2002872, line 2002735, PlaceName 690) and 14 helpers 2.1-2.4 s later; the Thaumaturge's 14360 32.4 s after |
| The clear | log 2014, scene 3 (185, 1, 18, 0, 0), coffer 112, the exit (2000139) shown; with Duty Support the three event NPCs 3.1 s later, in the Duty Finder three goblins 25.4 s later |
| The exit | a prompt; on yes the director's log 1534 `[8]` (the InstanceContent, as Haukke Manor's `[6]`), then the player out where they had queued (both runs: by quest 832's NPC in Eastern La Noscea) |

Kawari: `content/s1d2_re.lua`. The ContentNpc event is new (`ContentNpcEventHandler`, the director's `onContentNpc`),
as are `leave_boss_room` (the dragon; the second boss's add if the boss falls before it comes) and `map_effect`'s
state; `onCommence` now reaches a dungeon's script too, and a duty's exit sends retail's log 1534 for every
InstanceContent (`handle_director_messages`). The ambushes and the last boss's cutscene go by the layout's event
ranges: any player (`info.player1`...) inside one's box (its middle, turn and half-sizes, copied from planmap.lgb into
`EVENT_RANGES`), and for the cutscene also `onGimmickRect` if the server knows 4105944 as a GimmickRect, as Sastasha's
last boss's is.

| Layout object (planmap.lgb) | Where | Used for |
|---|---|---|
| EventRange 4000437 | (43.42, 7.76, -77.21), turned -1.366, half-sizes 3 × 3 × 4 | the first ambush |
| EventRange 4000429 | (61.4, 7.25, -84.34), turned -1.406, 4 × 3 × 12 | the second ambush |
| EventRange 4105944 | (-66.72, 35.36, -234.73), turned 0.251, 1.5 × 3 × 9 | the last boss's cutscene |
| EventRange 9059667 (LVD_Boss3_Gimmick_Remake) | (-26.44, 35.0, -235.98), a cylinder of 20 yalms (10 high) | the last boss's floor (`spawn_boss`'s arena): the party bots and party NPCs don't dodge off it. Retail's party went no further than 19.4 yalms from its middle in either run; Kawari's ran 27 out (Bob's bundle 20261104-204423) |
| PopRanges 11438223-11438226 (LVD_zone_01) | (82.7, 0.8, 27.5), (15.8, 7.4, -65.0), (-115.1, -2.4, 34.1), (-61.1, 34.0, -234.4): outside the four boss rooms | the shortcut's destination, the next as each boss is pulled (`update_shortcut`) |
| SharedGroups 9068345, 9070173-9070182 (LVD_Boss3_Gimmick_Remake, `sgbg_s1d2_a0_gmc01.sgb`) | the seven puddle spots | their map effects (`map_effect_at`) |

Not used: EventRanges 4000419, 4000434, 4186387, 4186389 and 3998421 (the entrance: InstanceContent 8 names it), the LVD_Faith ranges (9394119-9394121, Duty Support's),
and the gimmick layer's pop ranges by the boss walls (4086919-4086922, 7373172-7373182); `bg.lgb` has the rooms' own
geometry, nothing the director needs.

**The last boss's puddles** (`onActorCast`): seven spots, a map effect each (0-6), two helpers on each. With each 28656
(3.0 s, on itself: 16.2-16.3 s into the fight, then two 5.1 s apart every 48.2 s from 57.7-58.6) four or three spots'
helpers cast 28657 (5.0 s) at once; 5.5-5.6 s later those spots' map effects go to state 1 (timeline 2) and their other
helpers cast 28658 (9.0 s, 10 yalms); 8.9 s after that the map effects go to state 4 (timeline 8). The first 28656
marks the middle (0) and set A; each pair after it the middle and one set first (A in three of five pairs over the two
runs), then the other. Each spot is one of the layout's SharedGroups (within 0.04 yalms of its helpers), and the
director names its map effect by it (`map_effect_at`): the server finds its index in the duty's
ContentDirectorManagedSG (the list retail's DirectorSetupMapEffects follows), so no guess is left; the indices seen on
retail (the middle 0, A's among 2, 4, 6, B's among 1, 3, 5) are what's used if a layout ID isn't in the list. Its 28659 (5.0 s, lock-on 218, status 2104 for 15 s; 362 on the tank)
5.1 s in and every 41.7-48.4 s; 28660 (a cone) 36.6 s in, every 47.5-48.4 s.

**Coffers** (Treasure rows; one item each opening): 109 31476 or 31473, 105 4462, 106 3608, 110 3610 or 3609, 111 3382
or 3380, 112 31472.

## The Bowl of Embers

From Bob's Chronofoil capture b8432613 of 2026-10-27, visit 0.16 (6.3 minutes with Duty Support, during Lord of the
Inferno, quest 343, which unlocks it; Bob a level 22 Conjurer): two attempts at Ifrit, the first a wipe with the
Infernal Nail standing, the second won. Read with `questkit chronofoil --battle 0.16` and the visit's packets (numbers
only), with Cactbot's ifrit-nm timeline (see [Sources](sources.md)) for the loops neither attempt finished. The
ContentFinderCondition's ShortCode (`w1fa_re`) and territory 1045's LGB (`bg/ffxiv/wil_w1/fld/w1fa/level/`) are
XIVAPI's (2026-10-27).

**Enemies** (drop-in `w1fa_re_planmap.json`, all `nonpop`: the director spawns them): Ifrit (BNpcBase 207, layout
4126276, level 20, 12885 HP) at (15, 0, 0) facing west; the Infernal Nail (208, 4126281, 1652 HP) in the middle,
spawned hidden and brought into view; his helpers (401, all layout 4126284, hidden; retail spawned twenty with him,
Kawari nine, the most that cast at once).

**Ifrit** (`IfritBowlOfEmbers_207.json`, `from_pull`; both attempts alike to a few tenths): his auto-attack 872 every
3.0 s; from the pull Incinerate (453, a 10-yalm cone, on the tank) at 7.2 s, Vulcan Burst (454, 16 yalms round him, a
knockback, the Knockback sheet's row 1 on every one hit (58 in 15 uses), that did 1; sent since 2026-11-11) at 15.0 s and every 41.6 s, Incinerate 7.9, 20.5 and 33.6 s after each. Below 80 % (79.9 and
79.5 % as he spoke) his line 2601 (battle talk under BNpcName 1185, no portrait, 5 s) and a new phase: Incinerate 1.2
s on, Eruption (455) 7.0, Vulcan Burst 13.6, then Incinerate and Eruption every 16.5 s from 20.5 and 26.3. Below 50 %
his line 2602 and the next: ActionTimeline 1398 (summoning) 4.0-4.3 s on, the Nail 7.8-8.2 s on (Appear 142 and
targetable 0.7 s later), Incinerate at 8.9, Vulcan Burst at 16.7, Incinerate at 24.6. The Nail's health at 0: status
775 on him (9.8 s), his line 2603, ActionTimeline 140; 2.6 s later ActorSetPos to the middle facing north and 141; 3.4
s after the Nail Hellfire (458, 1.7 s, 30 yalms round: 230 to the player, 166-183 to the Lancer and Thaumaturge, 74 to
the Marauder); 775 gone with his line 2604 9.8 s after the Nail; no auto-attack for 10.8 s. Then from Hellfire's cast
Incinerate 7.6 s on, Eruption 14.4, Radiant Plume (456) 23.0 and 31.4, every 32.2 s. At 0 his line 2605, the duty
complete (the director's 0x40000003, then 0x40000007 (0, 0) and (1, 0)) and the closing cutscene (scene 3: 87, 1, 18,
0, 0). The director begins each phase (`restart_timeline`), as his phases follow his lines and the Nail, not times.

**His helpers:** each Eruption (455, cast on himself, 1.9 s) is a helper's 733 (2.7 s, 8 yalms round, 185-227 to the
player) under someone of the party 0.1 s on: the Lancer, the Thaumaturge or the Marauder in all nine (never the player,
which may be chance; Kawari picks anyone of the party). Radiant Plume (456) is four helpers' 734 (2.7 s, 8 yalms round)
8 yalms from the middle (north, south, east, west), then the next one eight 20 yalms out (those and the diagonals),
in turn (181-227 to the player). Retail aimed them at the ground (TargetArea, the helpers never moved); Kawari puts a
helper there and has it cast on itself.

**Not killing the Nail:** the first attempt wiped 20 s after it appeared (the Marauder had fallen to Incinerate and
Ifrit turned on the player). Cactbot has Hellfire 44.3 s after the 50 % line whatever happens; Kawari does Hellfire
then too, the Nail gone (what retail's does to the party then isn't recorded).

**The Duty Support members' lines** (NpcYell): at the pull the Thaumaturge's 14326 (first attempt) or the Lancer's
14327 (the second), the Thaumaturge's 13693 0.3 s before the Nail appears (both), and her 13981 as Ifrit fell below 4 %;
the Marauder's chatter 13952. See [Party NPCs](party-npcs.md) for the members (40-42). With a player tank (Bob's
capture c99fe374 of 2026-10-28, visit 0.33: the Conjurer, 43, in the tank's place, a wipe then a win) the Conjurer said
14328 at the first pull and 14330 0.2 s before each Nail, the Thaumaturge neither, and nobody 13981; the Lancer's 14327
at the second pull as before (`content/w1fa_re.lua`: the Conjurer's lines when it's there, the Thaumaturge's otherwise).

**The wipe** (`server/wipe.rs`, any InstanceContent): every player down (the members were still standing) and 1.0 s
later the director's PartyWipe (0x40000005); 4.1 s after the fall 0x80000029, 0x40000013, the time left (0x4000000F,
3489), everyone sent back to the start alive (PrepareZoning to the same territory with warp type 25, `Event`, the
character hidden, flags 2; ActorSetPos with the same warp type; SetMode normal), 0x40000011, the duty's enemies and
the party's NPCs spawned again where they began and the entrance circle shown again; 11.3 s after the fall
DutyRecommence (0x40000006: the time left, 0, 2) and the entrance circle hidden. Kawari sends the same, gets the
party's NPCs up beside their player 6.1 s after the fall (once the player has arrived), drops what the script had
queued and calls its `onPartyWipe` (Ifrit, the Nail and the helpers taken away and Ifrit brought back) and
`onDutyRecommence`. Before, nothing happened until the player chose to return, and the fight went on without them.
Since 2026-11-07, as everyone is sent back, every enemy that was fighting or hurt goes back where it began, whole,
out of battle and with no one hated (`npc_behavior::reset_after_wipe`: an ActorSetPos, SetBattle 0 and no target from
each; its cast, and the director's `busy_bnpc`/`root_bnpc` hold on it, gone), and every sealed or sealing boss room
opens again (`reopen_rooms_after_wipe`: its wall hidden, log 2014, the pending seal dropped; its line stays while the
boss lives), and the party's NPCs come back beside the ones they follow at once, out of the fight (those still
standing had fought on, and the reset boss took one up again a second later: Bob's bundle 20261108-145830), their
actions and the reset enemies' under way called off (since 2026-11-10: one landing just after the reset put a bot back
on an enemy's list, and two 1672s came for the party's NPCs at the entrance at once, bundle 20261110-134029), as
retail's Stone Vigil did after each of its three wipes (log 2014 4.3 s after the fall, the bosses
whole where they began). Before, only a script's own `onPartyWipe` reset anything, and the Stone Vigil's first boss
stayed in battle and chased the party to the entrance (Bob's bundle 20261107-212704).
Since 2026-11-10 a Player NPC (a Duty Finder bot, shown as a player) goes back as retail's party members did, not
as its Duty Support members: three wipes in parties of players (Bob's Chronofoil captures 1aac5be2, 84cdbfb1 and
dd09ac61) had no DeleteActor or SpawnPlayer for any member; 3.3-3.4 s after the director's PartyWipe each member's
statuses went (ActorControl 20s), then ActorControl 212 with 1, their status list, an ActorSetPos with the player's
own warp type and argument (25, 2), ActorControl 2 with 1 (mode normal), 60 and 1529, and 0.35 s later ActorControl
200 with 1 (ZoneIn); no PartyList was sent again. The player's own conditions came with it, three times, without
Casting or InCombat (BoundByDuty and 28 alone). Kawari took the bots away and spawned them again, the likeliest cause of
the client's party list breaking (Bob's bundle 20261110-141944: "on reset the party list broke"; not yet played since): `party_bot::return_beside`
moves them now (`back_to_the_start` picks by kind; Duty Support's members are still spawned again, as retail's
were), and the players' Casting condition is taken off as they're sent back.
Since 2026-11-09 the player's position is the start's from the moment they're sent back (`do_change_zone` keeps the
ActorSetPos's spot): the server kept the spot they had fallen on until their client moved, so the party's NPCs got up
there, in the arena, beside the boss brought back (the Navel: 10 yalms from the new Titan, who took them up at once,
his Tumult 2.5 s after the reset and Rock Buster on one of them, before DutyRecommence; Bob abandoned the duty; bundle
20261109-195426). Those NPCs were also got up a second time at the recommencement (taken away and spawned again):
only those that fell since are now.


**Fixes from Bob's bundles of 2026-10-28** (his first runs; untested since):
* *Facing at the entrance:* the InstanceContent has no entrance rect and the entrance circle faces north, so Kawari
  turned players north; retail turned them to 1.571, toward Ifrit, both times. A duty script's `ENTRANCE_ROTATION`
  now says, where there's no rect (`change_zone_warp_to_entrance`), for coming in and after a wipe.
* *The next attempt after a wipe:* the old Ifrit's health was still there for an update after `onPartyWipe`, so his
  80 % and 50 % lines and the Nail came again 8 s into the next attempt; the script now waits for the new Ifrit at
  full health. The members got up at a fixed 6.1 s, before the player's client had said where it arrived, so they
  stood up where the player had fallen, in the arena; they now get up once the player's position has moved from where
  they lay (or at the recommencement).
* *Too much damage:* Ifrit's hits on the player matched retail (Incinerate 163 against 166, Eruption 219, Radiant
  Plume 208, Hellfire 224), but the members took far more: they stood in every Eruption and Plume (the helpers aren't
  hostile, and only hostile casters' areas were dodged; now a director's held helpers' are too), the Lancer stood in
  front of Ifrit and took 15 Incinerates where retail's took 2 (only after the tank fell; melee bots now stand behind
  what the tank holds, `Placement::behind`), and everyone stood inside him (their fighting distance was from his
  middle; it's from his edge now, as retail's 6.5, 7.6 and 13-15 yalms against his 3.5 hitbox). So the party fell
  and the player with it.
* *Leaving:* retail sent the player on to Camp Drybone (145, ZoneInit pop range 4156164, the quest's POPRANGE1, at
  (-386.72, -59.0, 133.89)) during Lord of the Inferno, not back to Southern Thanalan: the quest's `onDutyCleared`
  sets it (`set_duty_exit`), so only for that step of the story.

## The Navel

From Bob's Chronofoil captures of 2026-11-06, during Lord of Crags (quest 857, which unlocks it): `650dbfd8` visit 0.1
(5.7 minutes with Duty Support, Bob a level 36 arcanist), `0fd8bce0` visit 0.3 and `48aaf6fe` visit 0.2 (the Duty
Finder with three other players), each won at the first attempt. Read with `questkit chronofoil --battle` and the
visits' packets (numbers only), with Cactbot's titan-nm timeline (see [Sources](sources.md)) for what the runs don't
show. ContentFinderCondition 57 (ShortCode `s1fa_re`), territory 1046 (`ffxiv/sea_s1/fld/s1fa`), InstanceContent
20002: Bob's `content-index.json` (ControlPanel's *Build the content index*, 2026-11-06). The drop-in appends
`bg/ffxiv/sea_s1/fld/s1fa/level/planmap.lgb`.

**Enemies** (drop-in `s1fa_re_planmap.json`, all `nonpop`: the director spawns them; level 34): Titan (BNpcBase 246,
layout 4039257, 25124 HP) at (0, 0, -16) facing south, toward the entrance at (0, 0, 24) (players come in facing
-3.142, `ENTRANCE_ROTATION`); his helpers (434, all layout 4145900, hidden; four, as retail); the granite gaol (1444,
layout 4249552, 571 HP, spawned hidden); the Heart of the Mountain (1507, 5139 HP; no layout ID on retail, which
spawned it: the fork's 99001507).

**Titan** (`TitanNavel_246.json`, `from_pull`; the three runs agree to a tenth or two), his auto-attack 872 every 3.0 s
throughout (131 to the players' tanks, 71 to the Duty Support Marauder):
* *From the pull* (his line 3800, battle talk under BNpcName 1801, no portrait, 5 s): Tumult (642, round him, 175 to
  players) at 2.1 s and Rock Buster (641, on the tank, 357) at 8.3 s, each every 10.25 s.
* *The first leap*, below 80 % and not while he casts (untargetable at 79.3, 75.5 and 79.9 %, 0.9-1.1 s after his
  health fell below; with a Landslide being cast, 2.1 s after its hit): ActorControl 54 (untargetable) and
  ActionTimeline 140; 2.1 s on his line 3804, ActorSetPos to the middle facing south and Geocrush (651, 4.2 s, round
  the middle: 971-1017 to players 4.7 yalms out, 347-480 at 19-22, a line through all 17 hits: `by_distance`); 9.0 s
  after the leap targetable again. Cactbot's 85 % isn't what the runs show.
* *Phase 2*, from his being targetable: Tumult 2.1 s on, Rock Buster 7.3, Landslide (650, 2.7 s, a line before him,
  634 and the Knockback sheet's row 37) 13.6, each every 18.6 s.
* *The second leap*, below 50 % (49.4, 46.6, 49.4 %), the same, and 9.1 s after it the Heart: his line 3801,
  ActorControl 31 `[0, 0, 0, 1]` and 30 `[0, 1, the Heart, 0]` on him, ActionTimeline 1439, and the Heart at his chest,
  2.3 yalms before him the way he faces, moved with him as he walks and turns (`attach_bnpc`): retail sent Titan's
  ActorMove with each of the Heart's, both with his facing (the Heart's model sits in his chest only as long as the
  client has him facing that way). Since 2026-11-09 Kawari does too; it sent the Heart's alone, so when Titan turned
  to a target with no ActorMove of his own (Rock Throw at the player), the clients saw the Heart jump to his other
  side, out of his body, toward the player (Bob's bundle 20261109-195426). Retail spawned it as **a part of Titan**:
  BattleNpcSubKind Part (1), Titan's actor ID in the spawn's `pet_id`, no layout ID, display flags 0x40003, MP 1080,
  his facing, its target the player (all three runs); the client then draws and targets it in his chest. Kawari
  spawned it as an ordinary enemy, whose target ring the client put where it stood, on the ground before him (Bob's
  bundle 20261109-201914); since 2026-11-09 it's spawned as retail's (`director:spawn_bnpc_part`). He stays untargetable
  (and took no damage) but fights on: Rock Throw 7.9 s on (once), Landslide 14.2, Tumult 23.3, Rock Buster 28.5, every
  22.6 s. The Heart fell 24.7, 50.0 and about 27 s after it came.
* *The Heart's fall*: 30 `[0, 2, the Heart, 1]` on him; 3.2 s on ActionTimeline 140, 5.3 s ActorSetPos to the middle
  and 141, 7.3 s his line 3802 and Earthen Fury (652, instant, on everyone: 630 to players), 9.7 s ActorControl 31
  `[0, 0, 16, 1]`, 12.2 s 31 `[0, 0, 16, 0]`, targetable, his line 3803 and his last phase. If it still stands 73.6 s
  after the second Geocrush began (Cactbot's "Enrage"), Kawari takes it away and Earthen Fury comes the same way; what
  retail's does then isn't recorded.
* *Phase 4*, from his being targetable again: Tumult 2.1 s on, Weight of the Land 8.2, Rock Buster 15.4, Landslide
  21.6, Rock Throw 32.9, every 41.0 s (Cactbot's "Tumult x2" was one hit each time here).
* At 0 his line 3805, the closing cutscene (scene 3: 245, then 1, 18, 0, 0) and the duty complete; 2 s later he dies.
* The director's variables (DirectorVars, sequence 1 throughout, all three runs): 32, 0 at the start; 32, 1 with the
  first Geocrush's line, 33, 0 4.9 s later; 33, 4 with the second's, 39, 0 4.9 s later.

**Rock Throw and the gaols** (six throws): instant, on someone of the party other than his target (the timeline's
`other`), hurting no one; 2.8 s on status 292 on them (ActorControl 20); 4.0 s on the gaol spawned hidden where they
stand, 4.8 s on brought into view (Appear 142, targetable); the party breaks it and the status goes as it does
(ActorControl 21 `[292, 0, 0xE0000000]`, `director:lose_effect`). Gaoled, the Duty Support members did nothing for its
11-22 s: 292 is among the statuses that stop an NPC (`modifiers::INCAPACITATED`, party bots too). **A gaoled player**
(retail, captures 650dbfd8 and 48aaf6fe, the player gaoled each time, 13.7 and 8.8 s): as the status comes, ActorControl
54 (SetTargetable 0) on them, Condition with SufferingStatusAffliction and SufferingStatusAffliction2 (its first
byte 0x02 → 0x1A), then ActorControl 20 (292); as the gaol breaks, 54 (1), the conditions cleared and 21 (292). The
two conditions are what stop the client moving and acting; since 2026-11-09 Kawari sets them (and the targetability)
on any player with a status in `INCAPACITATED` and clears them as it goes (`server/mod.rs`); before, a gaoled player
walked out of the gaol (Bob's bundle 20261109-195426). Retail sent the same Condition (0x1A) for status 2955 too.

**Weight of the Land** (eight casts): his 644 (2.7 s on himself) and, as it begins, two helpers' 973 (3.2 s, round
them: 485 to players) under two of the party other than the one he fights, never his target. Retail aimed them at the
ground (TargetArea); Kawari puts a helper there and has it cast on itself (as Ifrit's).

**The Duty Support members** (the third set, 44, 47, 46 under ActorControlSelf 276 10008, 10011, 10010, at 34 with
1607, 1103 and 1113 HP: `party_npc::DUTY_LEVELS`): the Marauder's 14361 at the pull, the Conjurer's 14366 3.0 s after
the Heart fell; the Thaumaturge's 13975 three times and the Marauder's 13955 once were their chatter. They left Titan
alone while he was untargetable (their targets "no one" through each leap) and broke the Heart and the gaols:
`director:set_targetable(…, false)` now keeps bots off an NPC until it's targetable again
(`Instance::untargetable_npcs`). For both Geocrushes they went to the arena's edge, the same spots each time, 3-4 s
into the 4.2 s cast: the Marauder (0, -19), the Conjurer (0, 19-21), the Thaumaturge (19-21, 0) (capture 650dbfd8).
Geocrush covers the arena and hurts less the farther out, so nobody leaves it; the director gives these spots as being
inside it (`director:party_spots(…, true)`, [Party Bots](party-bots.md#how-it-fights)), and the party's NPCs and bots
go there (since 2026-11-09: before, they found nowhere out of it and stayed by the player, Bob's bundle
20261109-201914).

**What Titan deals, checked** (Bob's bundle 20261109-201914, two runs as a level 36 conjurer with 1035 HP, the party's
healer): Tumult 131-179, Geocrush 307-532 (the second time nearer him), Earthen Fury 606-655, Rock Buster 344 (once, on
him), as retail's. Retail's level 36 arcanist (capture 650dbfd8) had 963 HP, 999 with the party bonus (not given by
Kawari: [Known Issues](known-issues.md#the-navel-2026-11-06)); Earthen Fury takes about two thirds of that, so the party
needs to be near full health when the Heart falls.

**Leaving** after the clear during Lord of Crags puts the player by the beastman aetheryte in Upper La Noscea (the
quest's `set_duty_exit`, [Quests](quests.md)).


## The Howling Eye

From Bob's Chronofoil captures of 2026-11-08, during Lady of the Vortex (quest 519, which unlocks it): `6a5244ec`
visit 0.6 (Duty Support, Bob a level 44 conjurer), `09ecf8e7` visit 0.2 and `6c495fc4` visit 0.4 (the Duty Finder with
three other players), each won at the first attempt (149, 182 and 281 s from the pull). Read with `questkit chronofoil
--battle` and the visits' packets (numbers only); Cactbot has no timeline for it. ContentFinderCondition 58 (ShortCode
`r1fa_re`), territory 1047 (`ffxiv/roc_r1/fld/r1fa`), InstanceContent 20003: Bob's `content-index.json`. The drop-in
appends `bg/ffxiv/roc_r1/fld/r1fa/level/planmap.lgb`.

**Who's there** (drop-in `r1fa_re_planmap.json`, from `questkit chronofoil --dropin 1047`, all `nonpop`: the director
spawns them; level 44): Garuda (BNpcBase 239, layout 4246177, 44176 HP) at (1.14, -1.95, -18.0) facing south, toward
the entrance (players come in facing -3.14, `ENTRANCE_ROTATION`); her helper (1570, 4246419, hidden) in the middle; the
four monoliths (237, layouts 4246138-4246141, 7800 HP, battalion 0, display flags 0x40208: unseen and untargetable) at
about 8 yalms from the middle; the razor plumes (238, all layout 4246290) and satin plumes (688, 4246291), 200 HP.

**Garuda** (`TrialGaruda_239.json`, `from_pull`): auto-attack 870 (281 to players, 166 to Duty Support's members);
656 at 2.3 s and every 17.2, 657 at 9.1 and every 15.2, 658 at 16.6, 659 (2.2 s round her, a 4 s stun) at 31.8, all
three runs to a tenth. The plumes and monoliths change how they're
drawn by ActorControl 31 (since 2026-12-31; all four runs): a plume `[0, 0, 0, 1]` 19.65 s after it came and back at 0 as it
falls, a monolith 118 in the third place as it cracks and the rest of 118, 116 and 112 as it crumbles. Every big move begins with her **vanishing**: untargetable, ActionTimeline 1415 (ActorControl
407), and 3.6 s later back (targetable, 1416) where it's cast from, the cast 0.7 s after, her timeline starting again
from then (anchor 1416: 656 3.9-7.1 s on, 657 10.8-12.4, 658 18.8-20.3):
* *Below 80 %* (1.7-3.4 s after her health fell below, not while she casts): **Mistral Shriek** (667, 3.7 s; 4.5
  once) from the north (-0.02, -1.85, -21.71), on everyone but those behind a monolith, and the monoliths themselves
  (1216 to players, 719 to a monolith). Duty Support's members gather at (-8, -4), behind the monolith at (-6.37,
  -6.36) and 0.5 yalms off the line through it, and were never hit; the Thaumaturge says 14382 as it begins. 13.0 s
  after it began her 1412 and six razor plumes where she stands, two at a time a second apart. While she's above 50 %,
  again 64.8 s after she vanished (the Duty Support run; the others were below 50 % by then).
* *Below 50 %*: her line 3701 at once (0.3-1.1 s after), 1.0 s on she vanishes; back, 1412 0.7 s on and eight razor
  plumes at the eight spots round the arena (about 20 yalms out), two every 2 s from 1.3 s on, in a different order
  each run.
* *Below 40 %* (0.6-0.7 s after, 3.0 once): back in the middle, her line 3702 and **Mistral Song** (662, 3.7 s, everyone:
  1061 to players, all twelve hits); her line 3703 11.0 s after it began; 16.1 s after it her 1411 and **Feather Rain**
  (664, her helper's, 2.7 s in the middle every 5.2 s to the end, which hit no one in 32 casts); 33.0 s after it
  **Aerial Blast** (660, 3.7 s) from the middle; 11.4 s after that 1412 and eight **satin plumes** at the eight spots, a
  second apart, each going for the player; 51.1 s after Aerial Blast began **661** (3.7 s) from the north. Only the
  Duty Support run got past Aerial Blast; what comes after 661 isn't recorded.
* At 0 her last line (3705), the closing cutscene (scene 3: 253, then 1, 18, 0, 0) and the duty complete.

**The whole fight, checked** (2026-11-11, on Bob's request to flesh it out): all three runs are duty-sim fixtures
with every battle talk, ActionTimeline and plume of the fight (`58-09ecf8e7`, `58-6c495fc4`, and the Duty Support run
`58-6a5244ec`, 35, 39 and 49 events), and the script does each within 3 s. What that brought out and what changed:

* **Her thresholds** are 80 % and 40 % as her health in whole percent reaches them (retail vanished at 80.1 % and at
  40.2-40.4 %, which `< 80` / `< 40` missed: the song came 18-20 s late), 50 % below it (her line after 49.0-49.1 %,
  never at 50.5-50.8 %).
* **At 40 % she can't be hurt** from her vanishing until her line 3703 (every hit on her shows Invincible, effect 7, in
  both runs that got there; her health stood at 40.2-40.4 % for 17-20 s.)
* **The monoliths**: below 65 % each shows its cracks (ActionTimeline 1713, once: four times in two runs, between 69.5
  % and 60.6 %); 5.5 s after Mistral Song began all four crumble (1715, all three runs to a tenth) and are gone 2.2 s
  later. After a wipe they stand again whole.
* **Her own timeline** after each return depends on what she did (all three runs, TrialGaruda_239): after a cast
  (Mistral Shriek, Mistral Song, 661; anchor 1416, from the cast's end) 656 at 7.7 s, 657 12.6, 658 19.4, 659 begun
  35.2; after coming back at 50 % with no cast (anchor 1412) 656 3.9, 657 10.8; after Aerial Blast (anchor 660) 657 at
  2.4, 659 begun 11.6, 656 17.7, 658 28.0. One set of points for all of them had 656 come 2-4 s early after a cast.
* **Eye of the Storm** (664, her helper's every 5.2 s from 16.1 s after Mistral Song): a ring 12-25 yalms round the
  middle (Boss Mod's T03GarudaN), the arena's edge, which its Action row doesn't draw (`action_areas.json`'s `rings`).
  Nobody stood further than 10.9 yalms from the middle in any of its 32 casts, and none was hit; whoever stands in it
  now takes a magic hit (1061, as Mistral Song: a guess, `TrialGarudaHelper_1570.json`). It was only an animation.
* **The monoliths are in her way, not her enemies**: retail's Garuda chose a player or a Duty Support member as her
  target every time; the monoliths took only her area attacks (656, 657, 658, 667) and the plumes' blasts (665), and
  the razor plumes' own targets. Kawari's went for one as soon as she was out (Bob's bundle 20261111-125206: "Garudo
  attacks the pillar"): nothing notices an NPC that can't be targeted now ([Combat](combat.md), aggro).
* **After 661** (one run, at 3 %) nothing more is recorded: here Aerial Blast again 33.0 s after 661 began, then the
  satin plumes and 661 as before, over and over (a guess from the spacing of Mistral Song and Aerial Blast.)

**The plumes** (`TrialRazorPlume_238.json`, `TrialSatinPlume_688.json`): no auto-attack; it stands where it
came till it's first hurt, 4.9 s at the most, then a razor plume runs at one of the monoliths, any of them (until 2026-12-31
the nearest here: 18 of 84 on retail), whoever hits it, a satin plume at the player ([the hard one's](#the-howling-eye-hard));
one left standing blows (665, round itself: 705 to a
monolith, about 200 to the party) 24.7 s after it came and falls 2.3 s later (ActorControl Kill; the director's
`kill_bnpc`). 3 of 42 razor plumes and 1 of 8 satin plumes did.

**Sheltering**: an area attack can spare whoever a living NPC of a given BNpcBase stands in front of
(`action_areas.json`'s `sheltered_by`, read by `gamedata::action_sheltered_by`; `server/action.rs`'s `is_sheltered`,
with a test): Mistral Shriek and the monoliths, 2.0 yalms either side of the line from her to them (a guess at their
width). The party's NPCs go behind one as she casts it (`party_spots`).

**The Duty Support members** (the third set, 44, 47, 46 under ActorControlSelf 276): the Conjurer's 14381 at the pull,
the Thaumaturge's 14382 as the first Shriek begins; the Marauder's 13955 and the Thaumaturge's 13978 and 13985 were
their chatter.

**Leaving** after the clear during Lady of the Vortex puts the player at Ul'dah's airship landing (the quest's
`set_duty_exit`, [Quests](quests.md)).

## The Stone Vigil

From Bob's Chronofoil captures of 2026-11-07: `1cefedf4` visit 0.1 (39 minutes with Duty Support, during In Pursuit
of the Past, quest 952, which unlocks it at its sequence 2; three wipes: at the first boss once, at the last twice)
`341808b0` visit 0.2 (16 minutes, Bob's tank through the Duty Finder with three other players) and `f842581d` visit
0.1 (17 minutes, his conjurer through the Duty Finder; the client crashed as it left by the exit), read with
`questkit chronofoil --battle` and the visits' packets (numbers only), and the public guides (Sources below), which
agree on the bosses' moves. ContentFinderCondition 11 (ShortCode `r1d1_re`), territory 1042
(`ffxiv/roc_r1/dun/r1d1`), level 41 (synced 43); the drop-in's LGB is `bg/ffxiv/roc_r1/dun/r1d1/level/planmap.lgb`,
which Bob dumped with `bg.lgb` (read with physis' `Lgb`, numbers only): the event ranges, pop ranges and map ranges
below are its. Retail's DirectorVars were the sequence 1 alone throughout; the duty's objectives went as the bosses
fell (ContentDirector 0x80000016 `[0, 1]` then 0x80000015 `[1, 0]`; `[1, 1]`, `[2, 0]`; `[2, 1]` at the clear: the
script's `objective`), BGM 37 as the first and second bosses were pulled and 0 as they fell (none for the last).
Kawari: `content/r1d1_re.lua`, drop-in `r1d1_re_planmap.json` (`questkit chronofoil --dropin 1042`: 48 battle NPCs),
timelines `StoneVigil*`, action scripts `StoneVigil*`.

**Seven more runs** (Bob's capture 216f28eb of 2026-11-17, visits 0.1, 0.4, 0.6, 0.8, 0.10, 0.14 and 0.16: Duty
Support, a Paladin synced to 43 with the Conjurer, the Thaumaturge and the Lancer, 19 to 22 minutes each, no wipes;
`duties/11-216f28eb-*.json`). What they added:

* **Isgebind's first round**: Rime Wreath 8.1-8.2 s after the pull, Frost Breath 9.1-9.2 s after it, the Sheet of
  Ice 17.3 s after it (16.4 in later rounds: the 16.4-17.5 below), and two looks at its health, 21.9 and 29.8 s
  after the Rime Wreath (30.0 and 38.0 s after the pull): below 85 % at the first it flew then (four pulls: 84.3 to
  84.8 %), else at the second (two: 85.5 and 85.0 % at the first), not as soon as it fell below. One pull was
  below 85 % before the Sheet of Ice and flew at once (25.4 s), as in the earlier runs. Flights are 44.1-44.3 s
  apart while they follow each other (14.0 s to targetable, the next round 4.1 s on, its decision 26.0 s after that),
  61.4-61.8 s after one with the Sheets of Ice.
* **Below 50 %**: at a Frost Breath's or Sheet of Ice's time it began a new round 4.0-4.1 s later instead (below
  before the Frost Breath: the next Rime Wreath 13.1-13.2 s after the last, two pulls; below 12.3 to 13.4 s into the
  round: 20.3-20.4 s, four), and it looks once between the two as well: below at 11.3 s, the new round came at 16.3 s,
  when the Sheet would have (one pull; see the five runs below).
* **The whirlwinds' helpers** (14544, 9061123) are there from the start: the four were sent with the second boss as
  the party neared it, 118 to 181 s before its pull, in all seven. The script brought them out at the first Typhoon;
  now in `onSetup` (`bringWhirlwindHelpers`), until the boss falls.
* **Lines without a tank of theirs**: [Party NPCs](party-npcs.md). `party_npc_yell`'s other role and line give the
  Thaumaturge's 14372 for the tank's 14371 and the Lancer's 14377 for its 14376; the start's is one of 14367, 14368,
  14369 and 14370, from whoever is there.
* **Five more the same day** (his capture d1f99707, visits 0.3, 0.5, 0.7, 0.9 and 0.11: a Summoner synced to 43
  with the Marauder, the Conjurer and the Thaumaturge, 20 to 21 minutes each, no wipes; `duties/11-d1f99707-*.json`)
  put three of these right:
  * **The first flight comes at one of Isgebind's moves, not as it falls below 85 %.** All five were below 85 %
    14.0 to 16.1 s into the first round and flew at 17.3 s, when its Sheet of Ice was due (25.4 s after the pull;
    so did the one of the seven above that flew "at once"). The script took off as it fell below, 1 to 3 s early;
    that path is gone, and the check at each move is what's left.
  * **Its look below 50 %** is 11.6 to 12.3 s into a round (below at 11.4 and 11.6 s in two of the five: the new
    round at 16.3 s). `LOOK_AFTER` is 11.6.
  * **The start's line comes as a player sets off**, 0.7 to 1.1 s after their first step in all twelve runs (Bob
    stood 8 s in one; he watched the opening cutscene for 29 s in the five), not 4.3 s after the duty began: the
    script says it when a player is 5 yalms from the entrance (`LINE_START_FROM`). The Marauder has one too, 14367
    (three of the five; the Thaumaturge's 14368 the other two).
  * **The dragons' and ice walls' ranges** are 4 yalms deep, and in one run the player was 0.36 yalms short of the
    first dragon's at one update and 0.24 past it at the next: `anyoneIn` counts halfway between a player's last
    two positions too.
* With those the script is within 1.6 s of all twelve (48 NPCs and 78-82 events a run: the perched dragons' and
  Isgebind's ActionTimelines, the ice sprites, the music, the objectives).

**The entrance.** Its entrance circle is EObj 2001869 (layout 4239683, layer LVD_gimmick), bound to the SharedGroup
4239670 at (0, 4.8, 306) where retail put the players (all three runs; hidden at DutyCommence, shown again after each
wipe), not one of the circles Kawari knew (2000182, 2001710, 2007457): with none found, every entry and every return
after a wipe went to a random pop range of the duty (Bob's bundle 20261107-205303: "teleporting in completely wrong
spots"), and the circle never hid. `ENTRANCE_CIRCLE_IDS` (core, `common/game.rs`) now has it too; players face
-3.1416 (`entrance_facing.json`).

**Enemies.** What the director brings is `nonpop`: the last boss (1455, 4001014), the second boss's whirlwinds
(14536, 9061122) and their helpers (14544, 9061123), the nine ice sprites (1465) and the last boss's eight helpers
(BNpcBase 9020, no layout ID on retail: the fork's 99009020). The four perched dragons (1460, not hostile) stand from
the start; the first two bosses (1461 at 4000969, 14535 at 9061121) are the layout's. New action scripts: 507, 518,
901-903, 1021-1027, 28730-28732, 29053; statuses from the captures' EffectResults: 902 267 for 15 s, 1026 268 for
15 s, 507 18 (50) for 30 s, 28731 2656 for 4 s; 1027 knocks back (row 1). Swinge (903) has no omen: 60 degrees wide
(`resources/data/action_areas.json`: it caught members up to 28 degrees off its facing and none at 40 or more).

| What | Retail |
|---|---|
| The perched dragons (1460; layer LVD_gmmick_wyvern) | each once, as a player first came into the range ahead of it (4240064, 4240075, 4240078, 4240080): ActionTimeline 7749, its 1021 (an instant line ahead) 1.96 s later, ActionTimeline 7739 2.09 s after that |
| The ice walls (EObjs 2001881-2001883; LVD_gmmick_ice) | as a player first came into the range in front of one (4240100, 4240136, 4240137): ActorControl 106 with 0 from it, and its three ice sprites 0.2-0.4 s later at it |
| The first boss (1461; wall 2001873, line 2001872, PlaceName 877) | Swinge 14.4 s after the pull (14.2-14.6, three pulls), then about every 31 s (26.6-36.6); before each it runs (ActorMoves every 0.31 s, 2.8 yalms apart, speed byte 90: `sweep_bnpc` at 9 yalms a second; a single ActorMove to the spot, `move_bnpc`, snapped it there on the client, Bob's bundle 20261107-212704) to one of three spots at the room's edge ((0, 130), (15, 116), (-15, 116); never the one it's at) and casts as it arrives, facing into the room (all 13 first Swinges 0.02-0.72 off the way to the middle, (0, 116): at its target, kept within that), and keeps facing that way through the cast (`sweep.rs` sends nothing more once the run has reached its end: one more ActorMove facing the way it ran turned it back to the wall on the client, so the cone the client and Bob's plugins drew pointed away from the one that hit, Bob's bundle 20261110-134659); below half its health it Swinges again from there 6.3-6.4 s later at its target (every double at 45-49 % or below, every single at 68 % or above). Lion's Breath (902) and Rake (901) its timeline's. Swinge spared those beside or behind it, inside its hitbox, as every cone does now ([Combat](combat.md)); Lion's Breath (0.7 s) hit its target 24 times of 25, and nobody dodges it ([Party Bots](party-bots.md)) |
| Its death | log 2014, the way on (2001878) state 7, coffers 179, 180 and 182, the tank's 14371 (the Thaumaturge's 14372 with a player tank) |
| The second boss (14535; wall 2002872, line 2002735, PlaceName 878) | its round of 44.9 s: Typhoon, Spiked Tail (28732) 30.2 s later, Sonic Storm (29053) 37.4 s later; the first round shorter (Spiked Tail 5.1-5.2 s after the pull, Sonic Storm 12.4, Typhoon 20.5-20.7, the next 37.7 s after it), both runs |
| Its whirlwinds | 1.5 s after each Typhoon ends, at x 57 in lanes z -72, -77.5, -82.5, -88, a helper riding with each (ActorSetPos to it, then its 28731, a 3-yalm circle, every 0.58 s from the first pair's setting off until its own arrives). Two set off 3.9 s after they came, the others 7.1 s after them, at 3.0 yalms a second (ActorMove every 0.31 s, speed byte 30) to x 30.4; gone 23.5 and 30.5 s after they came. Each hit someone once (damage, status 2656 for 4 s, which throws them into the air, and an effect of kind 62 with 173, 64) and left them alone while 2656 lasted (all eleven hits in the three runs: `action_areas.json`'s `spares_while`). The first Typhoon's were three: -72 and -82.5 then -88 (the first two runs), or -77.5 and -88 then -82.5 (the conjurer's); after it four, in pairs: -72 with -82.5 and -77.5 with -88, either first, or -72 with -77.5 and -82.5 with -88, either first (all four orders seen over the three runs) |
| Its death | log 2014, the way on (2001879) state 7, coffers 181, 183 and 184, the Thaumaturge's 14375 |
| The last door (2001880; GimmickAccessor 0x000F00DB) | EventAction 24 for 1.9 s, state 7; the room's cutscene (249, params 1, 38, 1, 0) as a player crossed the range past it (4239894), the boss and its helpers 2.2 s later |
| The last boss (1455; wall 2001877, line 2001876, PlaceName 879) | its round on the ground: Rime Wreath (1025), Frost Breath (1022) 9.2 s later, Sheet of Ice (1023, on one of the party) 16.4-17.5 s after the Rime Wreath, its flight (or the next round) 26.0 s after it (30.1 in the round after the pull; the first Rime Wreath 8.1-8.2 s after the pull, the next 4.1 s after it lands or doesn't fly) |
| Its flights | the first as soon as it was below 85 % with its round's Frost Breath or Sheet of Ice still to come, once it wasn't casting (the tank's and conjurer's runs: 0 and 1.8 s after it fell below), else at the round's end (2.8-7.1 s after, three pulls); one more between 50 and 70 % at a round's end (59.7-66.0 % three times; at 48-55 % it didn't, three times); then at every round's end below 40 % with the Sheets of Ice. Falling below 50 % with a move of its round still to come, it began a new round at that move's time instead (the conjurer's run: a Rime Wreath 13.2 s after the last, no Frost Breath or Sheet of Ice between); in the other pulls it fell below 50 % after its round's last move. SetTargetable off and ActionTimeline 1385; over a dive's spot 4.1 s later (ActorSetPos, ActionTimeline 142 0.1 s later, Cauterize, a 3.7 s line across the room, 0.7 s after), the next dive 7.8 s after; home (0, -248) 7.8 s after the last, Touchdown (1027) as it lands, targetable 2.2 s later. With the Sheets of Ice its helpers cast 1024 (2.7 s) at each of the party 5.8 s in and again where they stood 3.0 s later, and two dives from 13.7 s in. The dives: (23.7, -262.5) and (23.7, -233.5) facing -1.57, (0 or ±14.5, -271.8) facing 0, at random, the two of a flight different |
| The clear | log 2014, logs 9393 `[75400]` and 2163 `[8400, 5100]` ([Clear rewards](#clear-rewards)), cutscene 300 (1, 18, 0, 0), coffer 185, the exit (2001871) shown; leaving it during quest 952 sent the player to New Gridania (the quest's `set_duty_exit`, [Quests](quests.md)) |
| Wipes | everyone back at the start; the bosses whole again; after the last door the last boss back in its room at once (1.9 s, both times). With Duty Support it's a wipe as the player falls, the members still standing (1cefedf4: 489.5 s in) |

| Layout object (planmap.lgb) | Where | Used for |
|---|---|---|
| EventRanges 4240064, 4240075, 4240078, 4240080 (LVD_gmmick_wyvern) | ahead of each perched dragon, half-sizes 8 (6) × 6 × 2, the last three turned 1.5705 | the dragons' breaths |
| EventRanges 4240100, 4240136, 4240137 (LVD_gmmick_ice) | in front of each ice wall | the ice sprites |
| EventRange 4239894 (LVD_gimmick) | (0, 7.42, -226.05), half-sizes 10 × 8 × 2 | the last room's cutscene |
| EventRanges 9394127, 9394128 (LVD_Faith) | the second boss's way in; the last room's floor before the boss | the Duty Support members' lines 14374 and 14376 |
| PopRanges 11438278-11438280 (LVD_Zone_01) | outside each boss's room | the shortcut, the next as each boss is pulled |
| MapRanges 4322871, 4322974, 4322979 (LVD_Maprange_01) | round each boss's room | the floors the party keeps to while dodging (`boss_room`/`spawn_boss`'s `arena`) |

Not used: the other LVD_Faith range (9394126, by the entrance), PopRange 6543370 (in the last room), the LVD_Faith
layout's four event NPCs (none came after either clear), and ContentDirector event 0x40000007 (the duty's time flags, sent since 2026-11-11: above).

**Since 2026-11-10** (Bob's bundle 20261110-182408, on `b0a1044b`): the whirlwinds throw whoever they hit
(`effects:toss(64, 173)` in `StoneVigilHelper_28731.lua`: kind 62 in the hit and ActorControl 220 from the one hit,
[Combat](combat.md): tossed into the air; before, only the status was given, and nobody left the ground), and the
last boss's placed attacks show where they're aimed, not in the middle of its room ([Combat](combat.md): where a
cast is aimed). His "can't execute command whilst casting" after a reset there was the death mid-cast fixed in
`315a808`, which his build didn't have.

**The Duty Support members' spots** (all from the first run, every time the same): for Swinge, Cauterize, the
Sheets of Ice and the whirlwinds, as [Party NPCs](party-npcs.md#getting-out-of-area-attacks) gives them; the script
hands them to the dodging (`director:party_spots` in `onSetup`, `director:party_positions` as each flight and
Typhoon goes), and the whirlwinds go by `director:sweep_bnpc` ([Party Bots](party-bots.md#how-it-fights)).

**Coffers** (one item each opening, the first run's; the others' where the coffer is known): 179 7033, 180 31530, 182
10500, 181 31533, 183 31518, 184 31525, 185 10438 and 7033, 7033 and 2176, or 7033, 31528 and 1927. The tank's run's
first boss gave 10438 and its second 31518 and 31527, the conjurer's 1927, and 31519 and 31520, from coffers not told
apart. The conjurer's run's exit can't be read (the capture ends in the loading screen to New Gridania).

## Castrum Meridianum

ContentFinderCondition 15 (ShortCode `w1d4_re`), territory 1043, director 0x8003000F, during Rock the Castrum (quest
3873). Built on 2026-11-17 (Bob: "start on the bosses now … between 3 runs") from Connor's Chronofoil capture
af05916c (visit 0.8, a healer; his party fell twice at the last boss) and Bob's 9ba7d981 (visit 0.12, a damage
dealer) and 50e72631 (visit 0.3, a healer), all with Duty Support's fourth set. **Untested in game, and built without
the duty's layout**: its event ranges aren't known, so what the party sets off by walking somewhere is set off by
where they were when it happened in the runs (the script's `WHERE_*` lines; Bob's two runs agree to a yalm or two).

**Who's there** (drop-in `territory_1043.json`, `questkit chronofoil --dropin 1043` over the three captures: 82 battle
NPCs). The enemies on the way stand from the start, as the three runs met them; `nonpop` (the director's) are the
first boss's three waves, the five that come out of hiding, the last boss and the helpers. Their timelines
(`CastrumMeridianumEnemy_<base>.json`, sixteen kinds) are what each did in the runs (`questkit sources --duty 15`).
Five non-hostile ones (BNpcBases 6358, 14580, 14618, 14671, 14672) stand as retail's did and do nothing; 14580
(BNpcName 1486) is who the duty's talks are under.

**The way** (all three runs; seconds are 50e72631's, from the duty's start):

| What | When |
|---|---|
| Talk 33506 (with the director's 0x80000007 `[42]`), 33507 7.0 s on | As the party sets off: 8 yalms from the entrance (1.4 s; 31.1 s in the run Bob stood) |
| Map effects 2 and 3 (timeline 2, state 2) | West of x = 208 (6.9 s) |
| Map effect 0 (2, 1) | The six of layouts 9088382-9088387 dead (122.2 s) |
| Map effect 1 (2, 1), 2 and 3 (4, 4) | The five of 9088400-9088404 dead (246.2 s) |
| Objective 0 done | Into the first boss's room (252.9 s, 2.2 s before its pull) |
| The first boss and its four (layouts 9060841, 9169252, 9169255-9169257) come out, `nonpop` (Bob's mark of 2026-11-20: "not spawned after the wall barrier blocking entry to them is removed instead their always there"; retail's came 0.3 to 0.4 s after map effect 1 in every run where the party was in range) | With the five above dead (246.2 s) |
| The first boss: music 37 at its pull, its wall (EObj 2000587) shut 15 s on (EventLogMessage 2012 with PlaceName 434) | 255.1 s |
| It fallen: music 148, 0x80000007 `[42]`, objective 1, talk 33508, map effect 4, the wall and line (2000588) open, EObj 2000597 usable (SetTargetable, state 0); talk 33509 7.0 s on | 445.5 s |
| EObj 2000597 used (EventAction 23, 1.0 s): PrepareZoning and everyone at (-11.0, 56.4, 205.9) | 452.8 s |
| Talk 33510 (0x80000007 `[42]`) | South of z = 230 after it (467.0 s) |
| Map effects 8 and 9 (2, 2) | West of x = -36 there (473.2 s) |
| Map effect 5 (2, 1) | The three of 9088917-9088919 dead (589.4 s) |
| Map effect 6 (2, 1), 8 and 9 (4, 4) | The two of 9088929 and 9088930 dead (711.5 s) |
| Objective 2 done; music 37 at the second boss's pull 2.0 s on, its wall (2000589) shut 15 s on (PlaceName 433) | 719.9 s |
| It fallen: music 148, 0x80000007 `[42]`, objective 3, talk 33511, map effect 7, map effect 10 2.1 s on, talk 33521 7.0 s on | 856.5 s |
| Three come out of hiding by the first boss's room (9088949-9088951: spawned unseen, Appear with ActionTimeline 142 0.7 s on, targetable a second after that) | Someone north of z = -18 there (869.3 s) |
| Talk 33512; 3.0 s on map effect 11 and EObj 2007457's ActorControl 409 `[1, director]` | The three dead (950.7 s) |
| Talks 33513, 33514 | Past z = -77, then west of x = -42 (957.8, 968.1 s) |
| Two more come out (9088956, 9088957), talk 33522 as they appear | Three of the six of 9088952-9088955, 9162432, 9162434 dead (1024.1 s) |
| The cutscene: scene 3 with cutscene 275 `[0, 151, 0, 0]`; EObj 2012983 opened; map effects 12-14 a second on; the last boss and its 50 helpers there | 2.1 to 2.4 s after the last of **all eight** fell (1099.3 s). The two alone looked enough in three runs; in the fourth (6320ae56) one of the six outlived them by 4.9 s and the cutscene waited for it |
| Everyone at (-83.9, 72.0, -35.2) (PrepareZoning, ActorSetPos); objective 4 done 1.8 s on | The cutscene's end (1213.1 s) |
| The last boss (wall 2000593, line 2002735, PlaceName 428); it fallen: the way out (EObj 2000596), the duty complete, scene 3 with cutscene 277 `[1, 18, 0, 0]` | 1221.1 to 1431.4 s |

No coffers came in any of the three (Duty Support, the story's first clear). Retail's objectives are five (0 to 4);
nothing is marked at the clear.

**The first boss** (9060841, BNpcBase 14538, 66977 HP; `CastrumMeridianumBoss1_14538.json`): one clock from its pull,
talk 33523 (the three runs to 0.3 s): 28773 at 5.3 s, 28774 at 14.6 (talk 33524), 29268 at 23.0, 28775 at 30.3, 28774
at 40.8 (talk 33525), 28773 at 69.1, 28774 at 78.3 (talk 33526), then 28773, 29268, 28775 every 31.5 s from 106.6,
119.0 and 129.5. Four soldiers stand with it; each 28774 brings a wave a second after it lands: six (three of base
14539, three of 14540), two of base 14668, then six (two of each). 29268 is followed by three helpers' 29269 on
everyone (286 to a player) 5.1, 5.6 and 6.2 s after it begins; 28775 lands where someone stands. It fell at 192 to
197 s.

**The second boss** (9060849, BNpcBase 14541, 77022 HP; `CastrumMeridianumBoss2_14541.json`): its first 28778 comes
10.6 to 11.4 s after its pull and the rest follow it to 0.5 s: 28780 at 17.4 s, 28785 (on its target) at 27.5, then a
round of 53.8 s: 28778, 29146, 28783, 28780, 28785 (41.1, 53.3, 60.8, 69.4, 82.6 s). A helper's 28779 (7 s, a circle
of 20: 743) comes from one of three spots ((-5.1, 19.3), (-20.9, 42.7), (-24.7, 23.1): no order to them) 4.9 s into
each 28778; helpers' 28781 and 28782 (a circle of 10 and a ring from 12.5: 1288) from the middle with each 28780; a
helper's 28784 (a circle of 5) under each of the party 6.4 s into each 28783.

**The last boss** (9060634, BNpcBase 14542, 119560 HP; `CastrumMeridianumBoss3_14542.json`): one clock from its pull,
talk 33515, in five pulls (to 0.2 s): 28033 at 5.1 s, 28788 (it goes, and is in the middle 0.7 s later) at 17.3,
28786 at 19.0 with eight helpers' 28787 on a ring of the room and 29163 in the middle, 28798 (on its target) at
32.5, 28791 at 45.9, then from 91.3 s a round of 74.2 s (28788, 29357, 28789, 28798; 28788, 29357, 28795; 28788,
28786; 28033). After 28791: **four volleys** 2.5 s apart from 47.4 s, each a helper's 28793 at the room's edge and
six 28794s in three pairs 0.2 s apart marching across the room (four fixed lines; the first two came in either
order), the boss showing itself (ActionTimeline 7747) four times from 55.5 s and using 28792 as each lands; two
28797s in the middle at 61.9 s (its 28796 at 63.9) and with each 28795. With 28789 six 28790s (three sets of spots
seen) and 29164 in the middle. 9.6 s into each 29357, 29356 from two opposite spots of the ring (any pair), four the
next time, two the time after. **Below 20 %** (the talk came at 20.0, 15.6, 20.0 and 11.7 %: at once when it was
free, 3.1 and 3.3 s after its 28798 when it was casting) talk 33520 and its last part: 28788, 29354 at 1.9 s, 29352
at 8.0 and 25.3, three 29353s at 14.8 to 18.5. It fell 19 to 31 s into that.

**A fall with Duty Support** (Connor's two, and Bob's two as a Paladin on 2026-11-18, capture 6320ae56 with Kawari
Witness): no PartyWipe or DutyRecommence came from the director. The player's fall (ActorControl 14, SetMode 2,
ActorControlSelf 511 `[1]` and 512); 3.0 s later the screen faded (ActorControlSelf 263 `[1]`), and 4.5 s after the
fall the player was **at the duty's entrance** (248, 87, -94), whole again (ActorControlSelf 236, then 200, 511
`[63]`, 263 `[0]`, 253, 260 and three 276s; SetMode 1 3.4 s on), the members revived with them (ActorControls 266 at
+2.9 s, then SetMode 1, 60 and 1529 on each at +4.4 s). Both times he walked to **the shortcut by the entrance** (an
object whose event is GimmickAccessor 74: scene 1, flags 0x2001, 1.4 s) and it put him outside the last room at
(-67.9, 69.5, -38.4) facing -1.396, the members at his side; the boss and its 50 helpers were new 0.4 s after he came
(11.5 and 9.7 s after the entrance; Connor's 31 and 73 s were his walk too). Kawari's wipe (`server/wipe.rs`) sends
everyone to the entrance as in any duty; the script takes the boss away, brings it back at `onDutyRecommence`, and
from the last room's cutscene on points the shortcut at that spot: **`director:update_shortcut_spot(x, y, z,
rotation)`** (new: the shortcut's `update_shortcut` takes a pop range, and this duty's aren't known;
`DirectorData::shortcut_goes`, test `a_shortcut_goes_where_it_was_last_pointed`). **When it shows** (2026-11-19): the
shortcut is EObj 2000603 (layout 9088364, at (241.5, 87.4, -90.7) by the entrance), and retail spawned it hidden
(state 7) in all five runs, still hidden 414 s in, shown (state 0) by 1308.8 s and 1529.3 s, after the last room's
cutscene: what `update_shortcut_spot` does. Kawari only knew 2000700 as a shortcut and showed 2000603 from the start
(Bob's mark: "shortcut showing when it's only suppose to show once reaching the last boss"). A duty's shortcut is now
2000700 or any EObj whose event is the same GimmickAccessor as 2000700's (`zone::is_duty_shortcut`; 74, which
2000603's is too): spawned hidden, all of them shown by `update_shortcut`/`update_shortcut_spot` (`ShowShortcuts`,
`Zone::shortcut_eobjs`), and taken where the director points. Where it goes before the last room isn't known: it was
only used there.

**The fourth run** (Bob's 6320ae56, visit 0.1, 2026-11-18: a Paladin, so the enemies went for a player; 1963.9 s,
two falls at the last boss) fits the three otherwise: the first boss's casts to the round's 31.5 s through 196 s, the
talks, waves and objectives. New from it: the cutscene's eight (above); the fall and the shortcut; **BNpcBase 14574's
29178 is a heal** (747 on one of its own side at 4 % of its health, a 1.2 s cast begun with it at 4 to 9 %; it had
been read as an attack that hit no one; when and on whom is the fifth run's, below); the soldiers' status 290 (28777) has no timer (what it does: [Combat](combat.md), Damage Up); and what the attacks that
had hit no player do to one: 29170 114-157, 29169 136-188, 28785 939 and 1044, 28798 1202-1620 (2255 to the members
it turned on), a helper's 28787 802. Those are a Paladin's: he took 1/1.75 of what Bob's damage dealer and healer
had from the same enemies' auto-attacks and about 1/1.5 from the duty's spells, so the timelines' `players` amounts
for them are the Paladin's times that (236, 298, 1488, 2112, 1203), an estimate.

**Who's out when** (2026-11-20, Bob's marks: "why is cid here he is not suppose to be in this fight at this moment"
at the first boss). Cid (BNpcBase 14580, BNpcName 1486, layout 9089788) and 14618 (9091115) come out with the second
boss's fall: retail showed 9091115 1.5 to 1.7 s before its death came and Cid only after it (once the party was within
about 105 yalms: 4.9 to 44 s on), in all five runs. The two by the last room's door (14671, 14672: 9206933, 9206934)
come out with the last cutscene (never seen before it). All four are `nonpop` now (`AFTER_BOSS2`,
`AT_THE_LAST_ROOM`); Cid's talks before then go out with no actor, as retail's did (`DirectorPopupMessage` with
actor 0). The fixtures allow Cid's appearance 50 s (`tolerances`): retail's client saw him only as the party came near.

**After a wipe** (Bob: "his dialogue is still happening after a wipe"): the Black Eft was still hurt and had a target
as the party went back, so the script took him to be pulled again at once and his opening talk (33523) and the rest
came 0.5 s after the party was sent back. A boss is now pulled again only once it has been home, whole and with no
target (`resetting`, `onPartyWipe`).

**His health against retail's** (Bob: "his health is in no way falling as expecting from what I saw in retail"): in
that run he was at 76.6 % 94 s after the pull (65217 to 51290 from 12 s on, the party's hits on him 14.5 thousand);
retail's five were at 70.0 to 78.2 % at 105.6 s and 70.4 to 81.8 % at 82 s, from 12.9 to 17.6 thousand in their first
93 s. So his health fell as retail's did up to the wipe; past it there's nothing to compare.

**Clock or health** (2026-11-20, Bob: "every event for the Black Efts fight is based on his health status, the new
spawns, his dialogue during those spawns, and check for this behavior more often"). `questkit triggers` puts each
event's seconds from the pull beside the boss's health in every run ([QuestKit](questkit.md#triggers)). For the first
boss (the Black Eft, BNpcBase 14538) the five runs say **the clock**: its three waves' talks and 28774s came at
12.3 to 15.4 s, 38.5 to 41.3 s and 76.0 to 78.6 s from the pull, with its health at 96.8 to 99.1 %, 87.5 to 94.7 %
and 74.1 to 82.9 %; the waves themselves 5 s after each (the third: 81.2 to 83.6 s, at 70.4 to 81.8 %), and every
later cast to 1.1 to 2.4 s across the runs while its health spread 12 to 45 points (the slow White Mage's run
healthiest). So the waves stay on its clock. The second boss's casts are its clock too (to the last, 22 points of
health apart), and the last boss's rounds; its last part is its health (talk 33520 below 20 %), as the script has
it. Only the deaths' talks and map effects go with health (at 0).

**The bombardment** (2026-11-20, Bob's mark: "the random AOEs that appear during the first stretch have a set
placement, and do not directly target players their suppose to resemble cannon bombardment"): BNpcBase 14572's
29176, a 2.7 s cast on a spot, which Kawari cast at its target every turn it was free (51 in his run). Retail's, nine
in five runs: each 14572 that cast it did so once, 43.3 to 46.4 s into its fight, so a group's came within half a
second of each other, each on the spot one of the party stood on as it began (0.0 to 0.1 yalms off: the tank, the
player or another member, not always its target), 0.8 to 8.9 yalms from the caster. Its timeline entry is now
`at_random_foe`, `not_before` 43, `every` 600 ([Combat](combat.md)). The map effects 2 and 3 west of x = 208 (the
scenery's) came as retail's did. The first stretch's Player NPCs: [Party bots](party-bots.md#at-a-wipe-2026-11-10).

**The fire on the road** (2026-11-21, Bob's mark on `738fd72` at (-30.59, 64.90, 235.51): "no random AOE fall in this
area like in retail"). Past the first boss, four unseen launchers (BNpcBase 6358: 44 HP, battalion 4, no HOSTILE
flag; layouts 9089359, 9089363, 9089367, 9089374, one stretch of road each) rain 29154, a 2.7 s area, on a few fixed
spots while the party is near: every 4.9 or 5.9 s (117 and 100 of the times between casts in the five retail runs),
never twice running on the same spot (219 of 220), each beginning within 3 s of the player's coming within 12 yalms
of its spots and going on while someone was; retail put the launcher on the spot (its position updates, 0.2 s before
each cast) and it cast on itself, catching the party 4 at a time. Kawari spawned them and they stood idle. Now
`launcher.rs` with `resources/data/launchers.json` (each launcher's action, times, nearness and retail's 11 to 27
spots). Not checked in game.

**The Black Eft's room** (2026-11-21, Bob's mark on `b4a981b`: "enemies are not suppose to leave the wall barrier
and allies are still struggling to enter the black efts boss arena"). Read through the harness: the boss's four
noticed the party at the room's door, 11 s before the boss was pulled, and walked out through the way in after
them; the Player NPCs stopped at it, and were outside when the room's wall went up. Two causes. The way in is a
barrier map effect 1 takes down as the five before the room fall, and no event object owns it, so it had been built
into the collision and navmesh for good: the bots held at it, and the enemies "walked on through" it after their
patience. It's now a gimmick (`map_effect_barriers.json`: 0, 1, 5 and 6 with timeline 2, state 1), sealed until the
map effect, gone after: the same for everyone, the navmesh's paths through it. And retail's five were pulled within
2.1 s of each other as the player came 7 to 11 yalms inside the room's line (24 yalms from the middle), none going
more than 10.7 yalms out, in all five runs: `director:keep_in_room` (only whoever is inside is noticed, the rest
pulled with the first, nobody followed out), called for the five in `onSetup`. Not checked in game.

**The Magitek Vanguard F-1 and the walls** (2026-11-22, Bob's run on `8642b957a`: "walls are still blocking NPCS",
"allies and boss left the damn arena", "Magitek Vanguard F-1 does not follow his timeline in retail well, and he
needs to be in center of arena for his large area of effect attack", "his attack timeline has overlapping attack
patterns"). Read through the harness (capture zone-1795359118, the server's log) against retail's 281f92fb:

* *His attacks overlapped, as Bob saw, and retail's never did.* His own twelve casts came in retail's order (28778
  Thermobaric Strike, 28780 Hypercharge, 28785 Cermet Drill, 28778, 29146 Overcharge, 28783 Targeted Support, 28780,
  28785, then round again) and each within half a second of retail's times, with nothing else but 15 auto-attacks.
  But his helpers' attacks keep the script's clock and his casts the timeline's, both in half-second ticks, and they
  crossed: Targeted Support's marks (28784, 2.7 s) came 6.5 s after it and were still down 0.5 s and then 1.0 s into
  his Hypercharge, and Thermobaric Strike's 28779 landed in the same tick as his Overcharge began. Retail's (281f92fb):
  the marks 6.0 s after Targeted Support, landing as Hypercharge began (0.1 s), and Overcharge 0.6 s after 28779 landed.
  I first told Bob his overlaps were retail's own pacing (wrong: read from his casts' starts alone, not where each
  attack landed). Now each attack holds his timeline until its helpers' have landed (`holdTimeline`: Thermobaric
  Strike 4.9 + 6.7 + 0.6 s, Targeted Support 6.0 + 2.7 s, Hypercharge 4.7 s); what falls due meanwhile comes then,
  while he auto-attacks as ever. The marks come 6.0 s in (they were 6.4, from the notes of the November runs, which
  aren't in the captures here to read again; with 6.4 retail's own Hypercharge would have come with them down).
* *He holds his arena's middle.* Retail's walked to (-13.0, 31.0) in the 3 s after his pull and never moved again,
  every cast and auto-attack from there (281f92fb, 413.8 to 424.2 s). Kawari's chased his targets: his Hypercharge came
  from (4.3, 5.8), 30 yalms off the middle, while its helpers' circle and ring (28781, 28782) went off round the empty
  middle. His timeline has `fights_from` now (combat.md): he walks there and stays, turning to whom he fights.
* *The bots dodged out of the arena and walked through its walls, and he followed.* Out past the ring (12.5 to 30 from
  the middle) is off the arena everywhere, but no arena was named, so the bots went for it; held by the arena's east
  side (x = 6, 2 s), they and he "walked on through" it again and again. Now a wall the navmesh goes round stops
  everyone for good (`npc_behavior::navmesh_lets_past`, combat.md), and the three bosses' floors are given as shapes
  (`BOSS*_FLOOR`, Boss Mod's arenas; `director:boss_room`'s arena as a shape, `ArenaFloor`): the bots' spots and dodges
  keep to them. The second's is square to the axes: Boss Mod's has a third number (20), but the walls Kawari's bots
  and boss were held by ran along x = 6 to 7, its east side so.
* *The barriers never came down for the bots.* Map effects 0, 1, 5 and 6 took down their SharedGroups (9077746 to
  9077749) without any "gone from this instance's collision": the collision didn't have them as gimmicks. A bot stood
  held 80 s at (-38, 125) after map effect 5, and another walked through barrier 1's spot after its patience.
  `kawari-navimesh` reads the duty's ContentFinderCondition to find them, and read it with no language, which can't be
  read (it has text); it then left them built in without a word. It reads it in the server's language now, says why
  whenever it finds none, collision version 8, and a version 7 file is made again for a zone with barriers
  (`Collision::may_lack_barriers`, since 2026-11-24 `barriers_differ`). The server warns at the duty's start if one still isn't a gimmick.

**Bob's run of 2026-11-23** (on `329afa044`): "enemies with tethers between eachother should all be alerted and
aggro'd when a enemy with a tether connected to them is aggro'd", "I had to manually aggro each", and "reinforcements
from the black eft fight don't auto aggro when spawned". The lines between the packs by the first boss are the
client's own for a *link family* (SpawnNpc's `link_family`, `link_range`, `max_links`, from the zone's data, which
Kawari sent but never acted on): retail's two families there went for the party each at one moment (281f92fb: family
1, five, limit 4, range 50, at 33.8 s; family 2, six, limit 5, at 41.0 s). Now one fighting pulls the rest of its
family within its range (`npc_behavior::link_target`, combat.md). The Black Eft's three waves went for the tank the
moment they appeared (14 of 14); the framework's waves join their boss's fight now (`join_fight`). Not because the
tank was the boss's target, as I first wrote: an add that appears has pulled no one, so it goes by the party's enmity,
and the tank holds the most (its stance and enmity actions; Bob, 2026-11-23). A wave takes on the party's enmity on
the boss, each as much as they hold there (`fight_enmity_of`), so a healer the boss turned on for a moment stays
second. Tests `a_link_family_is_pulled_together`, `a_bosss_wave_takes_on_the_partys_enmity`.

**Bob's later marks of 2026-11-23** (on `329afa044`):

* *"thermobaric strike is doing no damage when it should"*: its 28779 is a helper's, and the helpers are level 1, so
  a level 50 player was 49 levels above it and missed 40 % of the time (`npc_miss_percent`): 7 of its 12 hits that
  run were misses. Retail's hit 8 of 8 (281f92fb), and retail's helpers hit players 79 levels above them 888 times in
  924 across every capture at hand. In a duty with a level sync both sides now count at the duty's level
  (`action::levels_for_a_miss`, [Combat](combat.md)). Its damage fell off with distance as retail's (Kawari 471-703,
  retail 357-1356.)
* *"characters are in the air"* (at the Vanguard's room's way in): the bots walked 0.38 to 0.5 yalms over the road,
  on the surface over it ([Party bots](party-bots.md), "On the ground their player walked on"); put down from 0.25 now.
* *"cid is staionary he should move to a specific location wait for us then begin moving to target the field
  generator"*: he stood where he came out. Retail's, the same in four runs (af05916c, 6320ae56, deea324c, 281f92fb,
  to a tenth of a yalm): with talk 33513 (0.1 to 0.3 s after it) he runs west at 8.0 yalms a second from (6.55,
  71.16, -97.47) along the road, round its corner (-32.0, -96.0) to (-51.8, 68.9, -90.3), and waits there facing
  north, 3.2 to 14.3 s; he runs on as the party goes by (0.3 to 2.9 s after one of them was north of z = -70 there),
  to (-51.38, 68.53, -23.15), takes 9091115 (BNpcBase 14618, the generator) as his target 0.1 to 0.6 s later (SetTarget
  alone, no other ActorControl) and hits it with 29159, 29159, 29160 every 2.05 s, each a Miss, its health untouched
  (266 in the four runs), until the cutscene before the last room. Now the framework leads him (`D:lead`: legs that
  run, wait, or wait for the party) and the script fights for show (`director:aim_bnpc`, `director:show_attacks`).
  Whether he waits for the party or for something else at the corner is read from where they were: in one run the
  player was 26 yalms off and only the Duty Support members went by. Test `CastrumCidTest` (questkit).

**Bob's marks of the afternoon of 2026-11-23** (on `5e9e306`):

* *"cid stopped at the location he was suppose to but didn't face the way he would in a retail run"*: retail's
  turned to -0.287 (north) 0.3 s after he got to the corner, all four runs; a `D:lead` leg's `rotation` turns him
  there now (`move_bnpc`). *"he should move much sooner"*: going on as one of the party was north of z = -70 had him
  wait while Bob stood past him at z = -74.6. He goes 4.0 s after the first of the party is level with him (north of
  his z, -90.3), the shortest of the four runs (4.0 to 6.0 s after; it was 0.3 to 2.9 s after z = -70).
* *"player NPCs didn't go with me on teleport"*: the cutscene before the last room sends the party in
  (`warp_players`), and only players went; the bots stayed outside its walls, 24 yalms off (inside the catch-up
  distance) and walled for 110 s. `warp_players` takes each player's bots too now ([Party bots](party-bots.md)).
* *"the machinist doesn't seem to be using any moves"*: [Party bots](party-bots.md), its GCD.
* *"Livia sas junius is having the same leap issue that cape westwind's boss had ... her position in some of the
  area of effect attacks aren't exactly right"*. Retail's, four runs (af05916c, 6320ae56, deea324c, 281f92fb):
  * every 28788 is an AoeEffect8 at no one, its lock 1.1 s, then SnapNextMove and an ActorMove there 0.67 s later
    facing as she was (as Cape Westwind's 28872): in `cast_aims.json`'s "none" now, aimed (`aim_action`) where she
    comes down. The server sent an ActionEffect1 naming her, so the client had no leap to play;
  * the one after 28791 doesn't take her to the middle: to the first volley's 28793 spot ((-94.29, -13.66) when the
    second row's volley comes first, three runs; (-79.09, -36.7) when the first row's, one). With each 7747 (1.48 to
    1.57 s after each 28792) she's put (ActorSetPos, facing as she was) at the next volley's spot, and after the last
    back in the middle. Kawari kept her in the middle through them (`warp_bnpc`'s new `keep_facing`);
  * the last two volleys come in either order too (2 1 4 3 three times, 2 1 3 4 once; the script had them 3 4);
  * she holds the middle all fight but for those (three runs; one walked off 15 yalms once): the server's walked after
    the tank and cast 28798 from up to 14 yalms off the middle. Her timeline has `fights_from` the middle now, rooted
    where she's pulled until her first 28788 (retail's stood 2.0 to 4.4 off until then) and through the volleys.
  Her timeline's `animation_locks` give retail's: 28788 1.1 s, 28792 1.6 s (capture 281f92fb). Tests
  `CastrumLiviaTest` (questkit), `a_leap_lands_on_no_one`.

Retail's Black Eft held where its tank met it (it lunged 4 yalms at the tank and came back, 1.9 yalms from where it
was pulled, not its arena's middle): no `fights_from` (`questkit chronofoil --spots`). Test
`castrum_meridianums_vanguard_holds_its_middle_and_nobody_walks_through_its_walls`.

**The Imperial casters' area attacks** (2026-11-21, Bob's run on `259c65d`: "far too common, not even attached to the
enemy, the enemies aren't waiting to cast their area of effect action before moving"). Three things, all against the
five retail runs (`questkit rates`, [Combat](combat.md)). *How often*: the drafted timelines had no `every` for an
attack retail's NPCs used once or twice a fight, so it came every free turn (14570's 29171: 29 casts in 240 s by each
caster on the server, 1 to 2 by each in retail's, from 14 to 46 s in). Each now has retail's `every`, retail's own first-use times (`first_uses`: each caster draws one each fight, so a
pack doesn't all cast at once), and `chance` where only some of a pack cast it: 14569's 29173 (13.4 to 44.6 s in,
0.67), 14570's 29171 (14 to 42.8 s, once), 14571's 29172 (11.2 to 88.4 s, 0.57), 14573's 29174 (11.3 to 77.7 s,
then 97.3 s on), 14577's 29175 (16.6 to 30.8 s, 0.47), the first boss's soldiers' 28777 (14539 25.3 to 29.7 s,
14540 22.3 to 31.7 s). 14578, 14663 and 14664 take one turn every 17.2 to 17.4 s for their two (29181 or 29182;
29183 or 29184, 43 to 18): `slot`, first at 10.1 to 14.9, 13.2 to 19.8 and 12.3 to 19.2 s. *Where*: 29174 is placed on the
caster's own spot in every retail cast, and Kawari had aimed it at its target, 3 to 4 yalms off
(`ground_at_caster`). *Moving*: a cast began on the tick the caster took a step, so the client walked it into its
cast bar; it now begins the next tick, standing. The same holds for the Praetorium's 14557, 14558, 14559, 14560,
14562, 14563 and 14565. Not checked in game.

**The fifth run** (Bob's deea324c, visit 0.1, 2026-11-19: a White Mage of 2657 HP, "ran it very poorly … dragging
out a terrible play … so you could see how much damage a healer takes"; 2096 s, the bosses alive 245, 149 and 239 s,
one fall at the last) fits the script as it stood (`15-deea324c`: 163 events). What the long fights showed:

* **The first boss's round goes on, 31.3 s long**: 28773 seven times to 232 s, 29268 six and 28775 five, 31.1 to
  31.6 s apart (31.5 in the timeline until now, from two rounds). The second boss's 53.8 s round and the last's
  74.2 s round each came a second time, as written.
* **The last part past 25 s**: 29352 again 17.4 s after the first and the three 29353s 17.3 to 17.4 s after theirs,
  as guessed; the part ran 40 s here (19 to 31 s before).
* **When BNpcBase 14574 heals** (29178; three uses in the five runs: 736, 747 and 715, always by the one of layout
  9088912, whose twin 9088910 falls first). Not by an ally's health alone, as the fourth run had it read (below
  10 %): the cast began 43.3, 43.4 and 45.3 s after its own first cast, in the first of its spell's turns from 43 s
  on, though its twin had been at 6 to 8 % from 25 s; the two that lived 42 and 45 s never used it. On whom: allies
  at 9, 21 and 31 % of their health, the last with another at 23 %, so not the most hurt; each time the lowest
  layout ID of those below half (the others stood at 59 % and more). Not again in the 19 s one fought on with allies
  at 3 to 34 %. So the timeline's entry is `not_before` 43, `ally_hp_below` 50 (the first of them by layout ID) and
  `every` 43, the last a guess ([Combat](combat.md)).
* **What a healer took** is what the timelines' `players` amounts already were (a damage dealer's: 28779 717 for
  743, 28794 1210 for 1170, 28033 907 for 937, the soldiers' auto-attacks within 5 %), so only a tank takes less.
  New amounts, where an attack had hit no player or only the Paladin: 28781 1279, 28784 1298, 28787 1176 (the
  estimate from the Paladin's was 1203), 29173 552, 29174 524, 29181 653, 29182 589, 29183 644, 29184 569.
  28785, 28798, 29169 and 29170 still have only the Paladin's, times 1.5 or 1.75.
* **Stun**: the last boss (14542) refused it (Holy, 13 s in; Kawari Witness's `refuses:2`), so it's with the kinds
  that refuse outright; the other 172 Holys on enemies went as `status_resistance.json` says but three (refused
  2.4 s after a quarter, the known edge), and an enemy still refused 39.5 s after its last.
* **The fall** at the last boss was the fourth run's again: no director wipe, the screen's fade 3.0 s after he
  fell, the boss casting until then (fixture `wipes`, by hand).

**Not known, so guessed or left out** (also in `known-issues.md`): the event ranges; the rounds past what the runs
show (they go on); the last part past 40 s (its casts every 17.3 s, seen twice); when 14574's heal comes again;
where 28788 takes the boss the once it wasn't
the middle; what 0x80000007 `[42]` and EObj 2007457's ActorControl
409 are; the damage of 28773 and 29146 to a player (29146 hit a member for 1098 in the fourth run); the
shortcut before the last room.

**Tests**: duty fixtures `15-af05916c`, `15-9ba7d981`, `15-50e72631`, `15-6320ae56` and `15-deea324c` (`questkit
duty-sim`: 224, 105, 105, 225 and 163 of retail's events: the talks, music, objectives, every NPC brought out, the last boss's
ActionTimelines, the clear; and a rehearsed wipe at each boss). Connor's and Bob's two falls each are in their
fixtures by hand (`wipes`: the fall and the boss's coming back), as the director sent nothing for them;
`a_shortcut_goes_where_it_was_last_pointed` (`director.rs`), `a_heal_waits_for_its_time_and_an_ally_hurt_enough` (`rotation.rs`), `some_enemies_refuse_stun_outright`
(`resistance.rs`).

## The Porta Decumana

ContentFinderCondition 830 (ShortCode `w1d5_battle`), territory 1048, director 0x80034E72: the trial at the end of The
Ultimate Weapon (quest 4522), two fights with a cutscene between them. Built on 2026-11-17 from two retail runs with
Duty Support, both won: Connor's Chronofoil capture af05916c (visit 0.12, a healer with the Marauder, the Thaumaturge
and the Lancer) and Bob's 9ba7d981 (visit 0.18, a damage dealer with the Marauder, the Conjurer and the
Thaumaturge); `questkit chronofoil --battle` and the visits' packets. **Untested in game.** A third run the same day
(Bob's 50e72631, visit 0.7, a healer again) was read against the script: it kept the same clock, and corrected three
things, marked "third run" below.

**One clock from the pull.** In both fights every cast, instant, talk, map effect and ActionTimeline of the two runs
came at the same second from the pull (to 0.3 s), up to three places where the boss's health decides. So the script
(`content/w1d5_battle.lua`) is that clock: tables of `{ seconds, what, … }` rows (Connor's run's numbers) run from
the pull, the bosses' own casts in their timelines (`PortaDecumanaBoss1_14587.json`, `PortaDecumanaBoss2_14592.json`,
`from_pull`), everything round them the director's.

**Who's there** (drop-in `territory_1048.json`, from `questkit chronofoil --dropin 1048`, all `nonpop`):

| Layout | Base | BNpcName | HP | What |
|---|---|---|---|---|
| 9088367 | 14587 | 2137 | 262421 | The first boss, at (-781, -600) facing east; the arena is 20 yalms round (-772, -600) |
| 9088369, 9088368, 9088371 | 14589, 14588, 14591 | 2140, 2141, 2139 | 2589 | Three that stand unseen in the middle (display flags 393224), each shown by an ActionTimeline for its casts. **Nobody hits them** (no action of retail's ever named them): `set_targetable(…, false, true)` keeps the bots and every area action off them (since 2026-11-28: Bob's bots killed all three within 27 s of the pull, and Titan's going and Garuda's part never came) |
| 9088370 | 14590 | 1804 | 2589 | Four, brought in for one long cast |
| 0 | 9020 | 2137 | 44 | Helpers: 25 in the first fight, ten in the second on retail; 13 here (twelve cast at once at the most) |
| 9088373 | 14592 | 2137 | 244634 | The second boss, at (-713, 480); the arena is 20 yalms round (-704, 480) |
| 9088374 | 14593 | 2142 | 2589 | Ten at a time: the rows |
| 9088375 | 14594 | 2138 | 2589 | Four at the second arena's corners |

**The first fight** (seconds from the pull, talk 33200; the boss's auto-attack 29004 every 3.0 s throughout):

| When | What |
|---|---|
| 8.1 | 28628 (no cast, at no one as every retail one: `cast_aims.json`'s `none`): the boss goes, and comes out 1.7 s later at (-784, -600) facing east (SnapNextMove). The same at 103.4, 158.5, 233.2, 284.3 and 5.1 s into the chain |
| 10.5 | Talk 33207, its 28977 (4.7 s), ActorControl 70 `[8201055]`; base 14589 shown (ActionTimeline 7747) and its 28998 from the middle at 11.3 (1674-1723 to a player), hidden at 21.3 (7737) |
| 25.7-38.3 | 14589's 28999 (4.7 s, 546-589) then 29000 (2.7 s) from a spot on the edge, 15 yalms out; the boss's 28981 (2.7 s, facing someone) at 37.8; again at 66.0-78.5 from another edge spot |
| 47.0, 51.1 | Ten helpers' 29001 (2.7 s) on ten spots, then on ten others; again at 87.4 and 91.5; the two sets in either order each time (third run: the other set first at 47.0) |
| 105.8 | Talk 33208, its 28987 (3.7 s), a helper's 28988 on each of the party. **As 28987 lands (109.8) the whole party is gaoled**: status 3249 on the player and every Duty Support member (no timer, from no one), each untargetable (ActorControl 54) and doing nothing, the player's Condition with SufferingStatusAffliction and SufferingStatusAffliction2, till the four fall at 134.9 and it goes (`gaolParty`, `modifiers::PORTA_DECUMANA_GAOL`, since 2026-11-28: Bob's mark, "all was entombed"); the boss's status 325 from 110.8 to then |
| 111.3-135.1 | Four of base 14590, **one on each of the party where they're held** (to the tenth of a yalm, all three runs; Appear with ActionTimeline 142 0.6 s on); from 116.0 their 28989 and the boss's 29435 (32.7 s casts); 0.89 s into it each has the one it holds on its list (the player's ActorControl 503 naming theirs, `set_hate`) and at 1.07 s turns to them (SetTarget: since 2026-11-28; on 2026-11-27 Kawari named no one, misreading the packet's parameters for its target); 119.9 map effect 4 (timeline 2, state 1), weather 105 and the lines under BNpcName 2183; 132.0 a helper's 28511 on the party and 28992 on itself; 132.9 the map effect off (8, 4) and weather 2; **134.9 both casts stopped** (ActorControl 15 `[537, 1, 29435]`, `[540, 1, 28989, 1]`) and the four fall, the party free; 135.0 14589 put where the boss comes out (ActorSetPos (-784, -399.735, -600) facing east) and 0.09 s later gone for good (ActionTimeline 4575), its 28994 (status 3010 off it) at 135.1. Each of the three goes so (`threeGoes`, since 2026-11-28: 14588 at 262.75, 14591 29.6 s into the chain) |
| 160.6-226.5 | Talk 33201, its 28976, ActorControl 70 `[8201054]`; base 14588 shown (4561) and hidden (4573) round its 28996 from the middle (162.0: 1593-1715) and three 28997s from edge spots (180.2, 195.2, 219.4); the boss's 28979 at 173.9 and 213.1, each followed by a helper's 28980 from the middle every 5.1 s (five, and four before the boss goes) |
| 235.7-263.0 | Its 28984 (status 3012 on it), then 28510 (27.7 s) at 244.8: the map effect and weather at 249.7, the party's 28511 at 259.8 (a helper's, on the whole party: `on_party`, since 2026-11-27), **the cast stopped at 262.7**, its 28993 (status 3009 off) and 14588 gone (4576) |
| 286.4 | Talk 33213, its 28978, ActorControl 70 `[8201056]`; base 14591 shown and its 29002 from the middle at 287.8 (1625-1735) |
| 301.7 on | **The rounds**: its 28982 (1.9 s) at 301.7, 306.0 and 322.3, with three helpers' 28983 15 yalms from the middle and one in it (three ways round seen) the first two times and eight 17 yalms out the third; 14591's 29003 (533-540, and everyone thrown to the edge: Knockback 67) 14.9 s into the round (shown 1.3 s before it and hidden 6.1 s after it began: once shown it hides even if the chain has begun meanwhile, as in the fourth run, 0.4 s after the chain's talk). The round again every 40.9 s |
| below 36 % | Once the rounds have begun, whatever the round is at (**third run**: it began a second round at 36.7 % and the talk came 9 s into it, between its second and third 28982; the first two runs, read alone, looked like a 40 % line asked only as a round ended or began). The talk came 1.6 s after 35.95 %, as 36.3 became 35.97 %, and 3.2 s after 35.94 %, at 342.6, 367.5 and 356.4 s. **The chain**, from talk 33214: 28628 at 5.1 s, talk 33215 and its 28990 (31.7 s) with twelve helpers' 28991 at 7.6, the map effect and weather at 17.5, the party's 28511 at 26.6, the casts stopped at 29.5, its 28995 (status 3011 off) at 29.6 and 14591 gone (4578), talk 33218 and ActorControl 70 `[8201058]` at 41.8 |
| below 22 % | (21.96, 21.7 and 21.9 % 0.1 to 2.4 s before it, 62.0, 71.1 and 50.0 s into the chain.) **The cutscene**: the director's scene 3 (flags 0x08502403) with cutscene 120 and `[0, 150, 0, 0]`; every NPC of the first fight is taken away as it begins, the helpers let go first (ActorControl 417 `[0xE0000000]` 0.04 s in, all 15; the second fight's 10 the same as the closing cutscene begins: `letHelpersGo` since 2026-11-27) |

**Which primal is which** (the Action sheet's names, read through the harness on 2026-11-28): the first part is Titan's (base 14589; the boss's 28977 with his 28998, then Geocrush 28999, Landslide 29000 and the helpers' Weight of the Land 29001, and the gaol: 28987, the four's 28989, 29435), the second Garuda's (14588; 28976 with 28996, Mistral Shriek 28997, the helpers' Eye of the Storm 28980, Vortex Barrier 28984 and the long 28510), the third Ifrit's (14591; 28978 with 29002, 29003, the helpers' 28983 and the chain's 28990 and 28991). **The boss's own 28981 is a Landslide too** (the same row shape as Titan's 29000: cast type 12, 40 by 6): retail's Ultima Weapon cast it himself 4.7 s after each of Titan's, twice a part, in all four runs (ActorCast from base 14587 at itself, an AoeEffect8 on no one in 9ba7d981 and 6320ae56), so Kawari's does (Bob's mark of 2026-11-28 asked whether only Titan should).

**Since 2026-11-28, from Bob's marks and a full read of the second fight's run:**

* **The boss's 28993, 28994 and 28995 work.** Each called `effects:lose_effect(STATUS)` without the stack count, a Lua error that stopped the world's whole tick every time (four "panicked handling the tick" in that run's log): statuses 3009 to 3011 never left him, and whatever else that tick was doing was dropped. `lose_effect`'s count is optional now and an action script's error is logged, the action doing nothing, instead of stopping the tick.
* **Vortex Barrier (3012) goes as its long cast is stopped** (ActorControl 21 `[3012]` the instant 28510 is stopped at 262.7, 0.13 s before 28993): it stayed on him.
* **The second arena's barrier goes** 5.9 s after the boss comes (event object 2007457, layout 9088357: ActorControl 106 `[7]`, 5.85 and 5.98 s in the two runs, 2.8 s after the client was in). Kawari never took it away, so the party stood walled in where the cutscene left it and the second fight couldn't be pulled (Bob: "the last act ... is not starting this is a soft lock"). Its way out (2000139, layout 9088358) shows as the closing cutscene begins (106 `[0]`).
* **Lockons** (ActorControl 34 from the one marked): 218 over its target as each 29023 begins (the timeline's `lockon`), 140 over every one of the party with the helpers' 29012, 62 over the one 29014 is on.
* **Helpers**: 15 with the first boss and 10 with the second, as retail (13 each before); the party's bots leave a director's helper be (one of Bob's felled a helper 2 s into the twelve casts: `party_bot`'s engaged list goes by `action::beyond_area_actions` now).
* **As the second boss falls**: ActorControl 414 with its ActionTimeline 73 a second after; then the layout's event NPCs, the director's: 1042679 (layout 9269361) 1.5 s after it falls and, 2.0 s later, one for each Duty Support member who fought (BNpcBase 14658 to 14661 are ENpcBase 1043395 to 1043398, layouts 9303322 to 9303325; `nonpop` in the drop-in, `bringThoseAfter`; a party entry's `base_id` is new). A party of Bob's own bots has none of the members'.
* **Not understood, so not sent**: the player's ActorControl 1540 `[0, 300-330, the boss or the player]` every 3 s or so through the second fight.

**The ally's help** (since 2026-11-28), on the whole party from no one, every time in Bob's 9ba7d981 and 6320ae56: as the ally's line comes (33204 at 125.9, 33210 at 253.7, 33217 20.5 s into the chain, 33226 26.3 s into the second fight's last part) status 3013 with no timer and its count 1, then 2 at 2.01 s and 3 at 4.01 s; as the helper's 28511 lands (0.49 s after it) 3013 goes and 3014 comes for 5 s, and as 28542 lands (0.59 s after) for 50 s, lost as the closing cutscene comes (`allyGathers`, `allyShields`). **3014 is three times the damage dealt** (since 2026-11-28, `modifiers::DAMAGE_DEALT`; Bob's mark: "I think there was a DPS boost of some kind given by the game during this segment"): everything the party did hit for three times as much while it was on them, to the unit where there's no variance (the Duty Support members' 17235: 1 before, 3 with it; 17058 9.4 to 28.6; the player's auto-attack 64.6 to 196.9), the party's damage a second 595-650 before and 1506-1830 with it, and the boss down 26 and 34 s after it came; 3013 changes nothing.

**At each pull** (since 2026-11-27) the helpers draw their weapons and go into battle with the boss, ActorControl 0 `[1, 1]` then 4 `[1]` (the first fight's 15 at its pull, the three of base 14588, 14589 and 14591 0.04 s later; the second fight's 10 at its), as every one of them did in Bob's 9ba7d981 (`intoBattle`).

**Between the fights**: as the cutscene ends (279 and 281 s in the runs) PrepareZoning to the same territory and an
ActorSetPos put the player at (-689.55, -185.73, 480.35) facing west, the members beside them (`warp_players`; the
members catch up as party NPCs do), and the second boss and its helpers come 3.9 and 1.9 s later. A wipe from then on
sends everyone back there (`director:set_start`, new; retail's wasn't seen).

**The second fight** (seconds from its pull, talk 33219, which came 39.4 and 10.4 s after the cutscene's end):

| When | What |
|---|---|
| 8.1 | Its 29023 (4.7 s) on its target: 920-1285 to the tank. Again at 200.0 and 303.2 |
| 16.5, 18.9, 21.2 | Its 29005, 29006, 29007 (no cast), each with a helper's 29008, 29009, 29010 (1.9 s) from where it stands: **29008 the way the boss faces, 29009 45 degrees to one side, 29010 45 to the other** (all nine sets of the three runs; the third run showed the pattern, and 29010 before 29009 once). Again from 170.4 and 273.6 |
| 27.7 | Its 29011 (3.7 s) with a helper's 29012 (4.7 s: 925-1001) on each of the party. Again at 133.5 and 236.6 |
| 38.8 | Talk 33220, ActorControl 70 `[8201057]`, its 29022 (4.7 s: 907-1046 to everyone). Again at 157.2, 207.1, 260.3 |
| 51.0-67 | 28628 to the middle; 29015 (3.7 s) throws everyone to the edge (Knockback 13, no damage); 0.8 s after it lands **four of base 14594** at the corners (14.1 yalms out each way), which set off for the middle 5 s later at 1.7 yalms a second: the first to reach one of the party bursts round itself (29016 at itself, 159-195 to whoever is by it, with ActorControl 2 `[2, 2]`; Kill 1.0 s later) and **the one at the corner across from it fades that moment** (ActorControl 47 and 607 `[itself, 1, 0, 100]`, 0.09 s before the burst): corners 1 and 4, 2 and 3 of `SPOTS_CORNER` are the pairs. **All four go so, none is felled** (corrected 2026-11-28: each run had two bursts and two fades, every Defeated naming no one): retail's Duty Support members went out to meet them, one burst 5.8 s after the four came, 2 yalms from its corner, and the next at 9.6 s (9ba7d981), or two at once at 6.0 s (6320ae56), each catching one or two of the party. They walk 1.94 yalms a second from 4.9 to 5.1 s after coming (0.6 yalms every 0.31 s). `director:party_positions` sends the tank to one corner and the damage dealers to its neighbour for 12 s (Duty Support members only: Bob's own Player NPCs keep to dodging by the shapes, as he asked on 2026-11-09, so with them the four reach the party in the middle and each burst catches whoever is there: six hit on 2026-11-28, retail's three and two) |
| 71.5 | Its 29013 (3.7 s) with a helper's 29014 (4.7 s: 829-948 to all four) on one of the party. Again at 144.6 and 247.7 |
| 83.1, 128.6, 172.4, 231.6, 275.8 | **The rows**: ten of base 14593 come where the boss stands; 4.8 s later they leap (29018 at no one, an AoeEffect8 with no targets: `cast_aims.json`'s `none` since 2026-11-27, 300 of 300; then SnapNextMove) to ten places 4 yalms apart on a line through the middle and cast 29019 (3.7 s; 1140 the once it caught a player) across it; 7.7 s after the first leap another row; 7.4 s after that a third leap; 1.02 s after it they fade (ActorControl 607 `[itself, 1, 0, 100]`, all 50 in 9ba7d981; since 2026-11-27) and they're gone 22.2 s after coming. The rows were the east-west line (every other one facing the other way), a diagonal (each half its own way), or two half rows crossed: line and diagonal, diagonal and line, diagonal and crossed, diagonal and line, diagonal and crossed. Its 29020 (4.7 s) comes 5.2 and 3.3 s before them or 9.4 s after: the rows keep the fight's clock, not the cast's **As retail's since 2026-11-28** (one of the first ten of 9ba7d981, each the same to the tick): 29018 at 4.96, 12.68 and 20.59 s from their coming, and 0.45 s after each the SnapNextMove and ActorMove that put it at its new spot (Kawari had both as the action went out); 29019 (a row 40 long and 4 wide before each) begins at 6.47 and 14.47 s; the third leap takes them back to where the boss stands; 607 at 21.61, gone at 22.91. Nobody can hit them (`set_targetable(…, false, true)`: no action of retail's named any of the 50; Bob's bots' area attacks did). **Their facings stay within a half turn**: on one diagonal the five facing the other way were at 3.93 radians, which a packet's u16 cut off at 3.14, so those five and their casts' markers showed 45 degrees off where the attacks landed (Bob's marks of 2026-11-28, "area of effect was off from its ground markers, and helpers"); `write_quantized_rotation` wraps any facing now, for every packet (test `a_facing_past_a_half_turn_wraps`). |
| 119.2, 188.8, 222.2, 292.1 | Four helpers' 29021 (6.7 s: 135-248 a hit) 20 yalms north, south, east and west of the middle; map effects 0-3 (timeline 2, state 4) 1.9 s into the cast |
| 310.3 | **Below 30 %** (28.0 % Connor's, 29.7 % the third run): the last part. Otherwise its 29022, and the question again every 7.6 s: Bob's first run (32.9 %; 30.7 % at 7.6 s) went on 15.5 s later at 29.4 %, his run of 2026-11-18 (32.5 %) 7.1 s later at 29.5 %, as the 29022 and its lock were over. One 29022 in each; here again every other look, a guess |
| the last part | 28628 to the middle, 2.2 s on 29024 (a 70.7 s cast), talks 33223 and 33224 at 4.2 and 11.2 s, map effect 5 (2, 1), weather 106 and talk 33225 at 20.3, talk 33226 at 26.3, the map effect off (8, 4) and weather 2 at 32.3, a helper's 28542 on the party at 32.4, talk 33227 (BNpcName 2664) at 53.3 (and 33228 at 63.4 in Bob's) |
| its health at 0 | (54 and 63 s into 29024.) The cast stopped (ActorControl 15 `[540, 1, 29024, 1]`), the duty complete (the director's 0x40000003, then 0x40000007 `[0, 0]` and `[1, 0]`), the closing cutscene (scene 3 with cutscene 121 and `[1, 18, 0, 0]`), ActionTimeline 73 on it a second later |

**New facts** from the two runs:

* **A battle talk's style byte.** DirectorPopupMessage's byte after the speaker's kind was 0 for the 24 lines under
  BNpcName 2136, **6** for the six under 2183 and **7** for the two under 2664 (both runs). `battle_talk` takes it as
  its seventh argument; what the client draws differently isn't known (Bob's question of 2026-11-17 about portraits
  in battle talk: this is the one field of the packet Kawari had never set).
* **ActorControl 15 (CancelCast) from the fight itself** is `[537, 1, action, 0]` (Kawari's interrupt sends 538), and
  `[540, 1, action, 1]` for a cast its caster dies in. `director:stop_cast` (new) sends the first and drops the
  cast's task, so it never lands.
* **Action effect type 31 with a Knockback row** threw everyone to the arena's edge (29003: row 67, the members
  landing 17 yalms from the middle; 29015: row 13, 22 yalms): `effects:knockback` here, as type 32.
* **The duty's time flags** came as every other duty's (0x40000007 `[0, 1]` 300 s and `[1, 1]` 900 s after the
  start), through the cutscene.
* Duty Support's members were the fourth set: [Party NPCs](party-npcs.md).

**Not known, so guessed or left out** (also in `known-issues.md`): what 29024 does if it lands (9999999 to everyone within its sheet's 20 yalms here, which **lands since 2026-11-28**: the Lua damage took a u16 and the script's error left the 70.7 s cast with nothing at its end, Bob's mark "the attack ultima never went off would have wiped the party if it did"; `combat.md`, "Damage past 65535"); what
the four of base 14594 do at the middle (gone here; on retail the first to reach someone and the one across always went before); the first boss below 22 % before the chain (a 1 HP floor keeps it standing); the second fight past 325.7 s above
30 %; what ActorControls 20 `[325]`, 49 `[16]`, 62 and 70 on the bosses and statuses 3009-3012 do (sent and given as
retail did: **3009 to 3011 are on the first boss from the first, with no timer**, as Kawari Witness saw them when it
first saw the boss on 2026-11-18, and its 28976-28978 gave nothing but their own effect, so the script gives the
three as it brings the boss and those casts do nothing; 3012, from 28984, has no timer either); a wipe (the fight the
party fell in begins again); the damage of what hit no one (28980, 28983, 28997, 29000, 29001; 29010 hit a member
for 1108 in the fourth run). 29023 on a player: 1473 and 1511 to Bob's Paladin, taken as 2238 to anyone else (he
took 1/1.5 of what his other jobs had from this duty's attacks, nine actions compared).

**Tests**: duty fixtures `830-af05916c`, `830-9ba7d981`, `830-50e72631` and `830-6320ae56` (`questkit duty-sim`: 109, 112, 109 and 111 of retail's events; the third's tolerance is 3.5 s for the chain's talk, which retail's boss delayed 3.2 s that time; the
talks, the three's ActionTimelines, every NPC's coming, the completion; and a rehearsed wipe); the fixture's `scenes`
give the script the cutscene's end ([Testing](testing.md)); `a_cast_the_fight_stops_never_lands`
(`bundle_tests.rs`).

## The Praetorium

ContentFinderCondition 16, territory 1044, director 0x80030056, InstanceContent 86, during The Ultimate Weapon (4522).
`content/w1d5_re.lua` (the ContentFinderCondition's ShortCode by analogy with `w1d4_re`, not checked against the
sheet: the server log says if it looked for another name), built on 2026-11-18 from five retail runs with Duty
Support and **unplayed**: Connor's Chronofoil capture af05916c (visit 0.10, a healer), Bob's 9ba7d981 (0.14, left at
the last boss, and 0.16), 50e72631 (0.5) and 6320ae56 (0.3, a Paladin, with Kawari Witness). The five agree on
everything below; the seconds are 6320ae56's from DutyCommence (0x40000001 `[7200]`, 70 s after the opening scene 1,
flags 0x0C53A401). **No layout dump**, as for Castrum Meridianum: what the party sets off by walking is set off by
where they were in the runs (the script's `WHERE_*`).

| When | What |
|---|---|
| 2.1, ~50 | Talk 32920 (BNpcName 1486) ten yalms in from the entrance (2.1 s in three runs, the player already running; 9.7 and 54 s in the others), and 32921 as the last of the four by the entrance falls. Four enemies stand by the entrance (9081944-9081947, bases 14557 and 14558), and BNpcBase 14567 (BNpcName 1486, 258900 HP, layout 9168666), which isn't fought: ActorControl 63 `[48]` moved it, `[11]` cleared a render flag and `[0]` took it away (Witness) |
| 59.7-62.3 | **The lift** (EObj 2012811, GimmickAccessor 0x404): a one-second event, PrepareZoning, the screen's fade (ActorControlSelf 263 `[1]`, 236 `[1]`) and everyone 30 yalms down at (200.1, 156.5, 13.6). Five more enemies below (9081963-9081967, there as the four fall); map effect 1 (timeline 2, state 1) 4.6 s after the lift; the five dead: map effect 2 and ten more (9081969-9081978); map effect 4 further in (north of z -51.5); the ten dead: map effect 3 |
| 343.0-345.6 | **A second lift** (EObj 2012813, GimmickAccessor 0x406) to (240.8, 71.5, 0.3) |
| 355.4 | West of x 208 on that floor: objective 0 done (0x80000015 `[1]`, 0x80000016 `[0, 1]`) and **scene 3 with cutscene 280** `[5, 280, 1, 37, 0]` (flags 0x08502403; 185 s); the first boss is there 2.2 s into it |
| 541.5-653.8 | **The first boss** (9054638, BNpcBase 14450, BNpcName 2134, 62291 HP; arena 15 yalms round (192, 0)): its casts the same to 0.2 s from its pull in every run (`PraetoriumBoss1_14450.json`): 28474 on everyone at 6.2 s, 28467 (no cast: in the middle a second later) at 18.3, 28468 at 20.4 with four helpers' 28469 6 yalms round the middle and four 28470 12 out (a cross the first time; the second, a cross in two runs and turned 30 degrees in two), 28467 and 28471 at 38.6 and 40.7 with a helper's 28472 on each of the party 5.9 s in, then 28474, 28467, 28468, 28473 (a cone), 28467, 28471, 28473 from 58.9 s (every 52.7 s here past the runs). EventLogMessage 2012 `[451, 15]` at its pull (PlaceName 451), EObj 2000789 shown a second later, its wall 2000828 15 s on. 114 to 123 s. It fallen: music 149 (0x80000001), objective 1, talk 32916 a second later, EObjs 2000876, 2000828 and 2000829 gone, 2012815 and 2012819 working, and **the sixteen of the way ahead spawned** (9082001-9082005, 9082022-9082032) |
| 659.1-661.7 | **EObj 2012815** (GimmickAccessor 0x40E): everyone at (146.9, 102.0, -37.5). Talks 32917 and 32918 12.6 and 19.6 s after 32916 |
| 674.8-842.2 | **The armour** (EObj 2012819, GimmickAccessor 0x40A): a one-second event and **Mount 17**; the player uses **action 1128** from it (39 times) (4500 to each enemy it hits, every time) on the sixteen. The last five dead (9082028-9082032): map effect 5, and the way's end (a ramp by (231, 66)) takes everyone below with a PrepareZoning (739.0: (108.7, -106.0, 0.5), still mounted) to seven more (9168161-9168164, 9168175-9168177, there as the party is). A player north of z -29.5: map effect 8 and the first of four of base 14566 (9082092; it dead: map effect 12, timeline 1); the three of 9168162-9168164 dead and a player west of x 54.5: map effect 9 and the second (13); all seven dead and a player west of x -16.5: map effect 10 and the third; it dead: map effect 11 and the fourth 0.6 s on; it dead: map effects 14 and 18 and base 14616 (9089992, 34951 HP) |
| 842.2 | Base 14616 dead: **cutscene 392** `[5, 392, 1, 0, 0]` (107 s), map effect 6 (timeline 1, state 4) with it and 7 (4, 4) 2 s on; the mount goes 1.6 s into it (SetMode 1 and ActorControl 930) |
| 960.3 | West of x -130: objective 2 and **cutscene 283** `[5, 283, 1, 151, 0]` (240 s); the second boss there 2.3 s in |
| 1208.2-1348.2 | **The second boss** (9054847, BNpcBase 14451, BNpcName 2135, 77877 HP; arena 20 yalms round (-164, 0)): talk 32900 4.1 s after its pull in all five runs (map effect 0, timeline 2 state 1, with it), 32902 and 32901 9.2 and 29.6 s after that, 32903 as its health goes below 20 % (19.8 to 19.9 % in four runs, 18.4 in one). Its casts the same to 0.4 s (`PraetoriumBoss2_14451.json`, to 148.8 s: 28483 on its target, 28477 shared, 28482 and 28478 cones, 28476 on everyone, 28481 round it, 28475 with no cast before some of them: where it goes then wasn't read); 0.9 s after each 28479 lands one of base 14452 (9054848, the Death Claw) comes at one of the four edges, tethered to one of the party (see [below](#the-praetorium-against-its-runs-2026-11-24)), with its 28480. EventLogMessage 2012 `[454, 15]`, wall 2000822. 137 to 160 s. It fallen: objective 3, map effects 0 (8, 4) and 15, **cutscene 284** `[5, 284, 1, 149, 0]` (103 s) |
| 1465.9 | **EObj 2012817** (GimmickAccessor 0x408; spawned as cutscene 283 began): objective 4, map effect 16, **cutscene 118** `[5, 118, 0, 152, 1]` (278 s); as it ends everyone at (-550.2, -268.0, 220.3) and the last boss there |
| 1750.7-1995.3 | **The last boss** (9055066, BNpcBase 14453, BNpcName 2136, 93255 HP; a room 15 by 20 round (-562, 220)): talks 32904 (the pull), 32906, 32905, 32907 at 39.5, 62.1 and 80.5 s; [its fight](#the-praetoriums-last-boss) below. It doesn't fall: at 1 HP the duty is complete (0x40000003), **cutscene 374** `[5, 374, 0, 18, 0]`, then everyone out at (-764.7, -344.0, 0.5) |

**A fall on the way** (Bob's, 157 s after the first pull, the members still up): no wipe; he was at the entrance 4 s
later and took the lift again. What a fall at a boss does wasn't seen here.

### The Praetorium's last boss

`PraetoriumBoss3_14453.json` has its own casts (the same to 0.4 s from its pull in four runs): 28495 on everyone at
7.1 s, 28494 on its target, 28493 shared, and the ones the director answers:

* **28496** (no cast, 15.3, 60.9, 79.3 and 109.2 s): it's in the middle a second later.
* **28486** (17.2 s, no cast): a helper's 29779 in the middle (5.7 s) and, 3.1 s on, three of BNpcBase 14456's
  28487 across the middle, 4 yalms apart, all the way the boss faces. A 14456 comes for one cast (1.9 s before it)
  and goes: 28 of them a run.
* **28484** (25.3 and 80.6 s): 3.1 s after it begins the five of BNpcBase 14454 (there with the boss from the first,
  untargetable) go to the room's west edge (28485), 8 yalms apart, at one of two sets of places 4 yalms off each
  other (at random each time); 1.8 s on their 28486, 3.8 s on ActionTimeline 7737, and 4.9 s on five 14456s' 28488
  from those places (a rectangle 40 by 4 each: 1370 to a player).
* **29051** (62.1 and 110.4 s): from 3.9 s in, four rows of three helpers' 29052 2 s apart, north to south or south
  to north (either, in the runs).
* **28491** (116.6 s): 3.9 s in, a helper's 28492 on each of the party.

**The second part** begins 139.7 to 142.9 s in (7.0 s after its 28495 began in two runs, 10.0 in two; its health 11
to 15 %: 141.2 s here): talk 32919; 5.0 s on it can't be targeted (ActorControl 54) and leaves (28496, then 28497
and ActorControls 20 `[2552, 388]`, 62 `[0, 1]` and 63 `[27]`), and **four of BNpcBase 14455** (7715 HP, there from the
first too) take places at the corners of a rectangle 15 by 20 round the middle and fight. Seconds from the talk:

| At | What |
|---|---|
| 7.5 on | The **gauge**: the director's 0x8000000C `[58, n]` once a second, n up 111 a second, **while any of the four is above 1 HP** (it stopped at 65.5 to 76.5 s in the runs, as the last of them got there) |
| 11.8, 34.9, 63.0 | Each of the four still there casts 28498 (4.7 s) on one of the party |
| 16.8, 48.9, 68.0 | The 14454s and the 14456s' 28488 again (the cast 4.2 s after they go to their places) |
| 27.8 | Their 29051, and the rows of 29052 from 31.5 s, south to north in all four runs |
| 49.9 | Their 28491, and the 28492s 3.9 s in |
| | **Each of the four doesn't fall**: at 1 HP it goes (ActorControl 54 `[0]`, ActionTimeline 7737) once it's free: at once, or 2.2 s after the cast it was in (all sixteen in four runs) |
| 67.9 or 77.9 | **It ends**: talk 32908 and ActorControl 70 `[8201036]`. 67.9 s in the one run where all four were at 1 HP by then (66.1 s), 77.9 in the three where the last got there at 68.4, 70.1 and 76.7 s: a look every 10 s here (67.9, 77.9, 87.9), and at the gauge's full (97.5 s) |
| 97.5 | **The gauge full**: it stays full until the last of the four goes; the part then ends as below (looked for every 10 s after 87.9), with the boss's 28500 in place of 28499, which wipes the party (2026-11-26, Bob: "if at 100 the next big attack that happens immediately after the phantoms are all killed should wipe the party otherwise deal damage"; Harmony's visual guide the same; no run let it fill: the full, 10000, and 28500's area and amount, more than anyone's HP, are guesses). Before, 28500 came at the full with any of the four up and nothing looked again: with the four down 99.5 s in, Bob's fight stood still |
| +2.1 | Its 28499 on everyone (605 to 1650: what scales it wasn't read) |
| +5.1, +7.4 | ActorControls 70 `[8201619]`, then 62 and 63 `[0]`; the gauge gone (0xFFFFFFFF) at +9.1 |
| +12.2 | Talk 32909, it can be targeted, and fights on: 28495 7.1 s later. It was at 1 HP 7 to 12 s after that cast began |

**How the swords and the four come out, and go** (2026-11-26, Bob's marks: "Phantom Gaius is not acting as they should
like they would in retail", "he doesn't spawn the same either, and there seems to be 4 extra versions that do not have
name tags and aren't selectable"; read from his retail capture 35e30205 against the server's capture of his run on
`ab990f215`):

* Retail's packets, all five swords at once each time (and the four the same way): an ActorSetPos of all of them to one
  spot, the swords to the room's middle (-562, 220), the four to the boss's own spot ((-566.2, 213.0) that run); 0.09 s
  later 28485 at no one (an AoeEffect8 with 0xE0000000, 24 of 24); 0.49 s after the ActorSetPos a SnapNextMove
  (ActorControl 239) and an ActorMove each to its place. The swords' 28486 (an ActionEffect1 at itself) 1.9 s after
  the ActorSetPos, their ActionTimeline 7737 (ActorControl 407, the vanish) at 3.96 s. Kawari put them straight at
  their places with a 28485 at themselves (an ActionEffect1), and sent **no 7737 ever**: the director's
  `play_action_timeline` looked its NPC up by layout ID only, and the swords are actor IDs (`spawn_bnpc`'s), so the
  five stood at the west edge for the rest of the fight. `resolve_bnpc` (an actor ID or a layout ID) is now what every
  director task by NPC uses (`set_invulnerable`, `use_action`, `play_action_timeline`, `yell`, `battle_talk`,
  `set_attack_range`, `keep_near`, `stand_behind`, `set_hate`): the same failure gave "Failed to find actor 9055066 for
  ActorUseAction!" in the log. `swordsCome` and the second part now do retail's (`APPEAR_SNAP`); 28485 is in
  `cast_aims.json`'s "none".
* The four in retail's run sent only turns from the corners (ActorMoves with the same spot), never an auto-attack, and
  cast only 28498 (on a member each), 29051 and 28491. Kawari's were let go (`release_bnpc`) and auto-attacked whoever
  hated them. Now they're let go into the fight (the party goes for them) but rooted (`root_bnpc`, 120 s) with their
  auto-attacks held (`hold_attacks`), facing the middle.
* The boss, untargetable, leapt to the room's middle 1.2 s after its 28496 (SnapNextMove and an ActorMove to
  (-562, 220) facing east), cast 28497 at itself 0.27 s later, and stayed there; Kawari's stayed where it was.
* Each of the four at 1 HP: ActorControl 54 `[0]`, its 7737 0.09 s later, its DeleteActor 1.2 to 1.5 s after that
  (1.3 here, `PHANTOM_GONE_AFTER`; 1.5 before). Their spawns match retail's in everything the client draws (display
  flags 0x20008, the same model, name and position (-575, 228/232)); retail's character flags are 3 where Kawari's are
  2, and it fills their MP (2800): neither shows.
* Retail's party took them down 21, 27, 47 and 53 s into the part; Kawari's bots took 51, 105 and 144 s, the fourth
  never, and the party wiped: the bots were dying (below).

**What stalled the second part, and the bots' part in it** (Bob's marks of 2026-11-26 on `e89e114a7`: "the battle is
stalled after the death of the phantom gaius's", "they don't seem to see them as a threat", "bots did not wait for all
players to leave the cutscene before attacking"):

* `actor_use_action` looked its actor up by actor ID only, and the script names the boss by layout ID: every one of the
  boss's 28496, 28497, 28499 and 28500 failed ("Failed to find actor 9055066 for ActorUseAction!"). It takes either now
  (`director::actor_or_bnpc`, as `actor_control` did). Test `a_directors_action_names_its_npc_by_layout_too`.
* The four reached 1 HP 33, 61, 90 and 100 s into the part, past the gauge's full: the look at the full saw them up,
  sent the (failing) 28500, and nothing looked again. Now the part's end is looked for every 10 s until the four are
  down, the gauge stays at its full meanwhile, and the end's attack is 28500 if it got full (`gauge_full`), 28499 if
  not. Tests `PraetoriumSecondPartEndsTest`.
* The four had no one on their hater list till someone hit them, so the bots (who fight what has one of the party on
  its list, `party_bot`'s `engaged`) stood by; retail sent a FirstAttack from each as they came and the party's
  HaterList went to five. Now each is set on one of the party as it comes (`set_hate`, the one its 28498 goes for).
* After cutscene 118 the director moves the party to the last room (PrepareZoning, as retail); Bob's ZoneIn came 5.1 s
  later, and the boss, there 1.5 s after the cutscene, fought the bots through his loading screen. A player a
  director moves (`warp_player_within`) is now `arriving` until their ZoneIn (20 s at most), and meanwhile the enemies
  and the party's bots wait as before the duty begins (`Instance::everyone_waits`). And a director's cutscene ends for
  its script (`onSceneFinished`) once the last player it went to has finished it (`cutscene_watchers`), not the first.
  Test `everyone_waits_for_a_player_arriving_and_a_cutscene_ends_with_the_last`.

**After the second part** (Bob's mark of 2026-11-27: "Gaius did nothing after his final attack just stood until we
killed him"): the script let the boss go with `release_bnpc`, which is only retail's ActorControl 417, so the hold of
the part (`hold_bnpc`) stayed on: no auto-attack, no 28495, 67 s till it fell. Now `hold_bnpc(BOSS3, false)`; its
timeline goes on from talk 32909 (28495 7.1 s in, then every 30 s: retail's parties had it down 7 to 12 s after the
first, so nothing else is known of it there). The four stay held as before (they only cast as the director says); the
`release_bnpc` they had did nothing.

**Where the duty lets out** (same day: "this is the ending segment of the trial porta decumana not the transition area
where we can interact with the entrance to it"): the Ultimate Weapon (4522) let both its duties out at POPRANGE2 of
territory 1053, (-690, -185.73, 480), from Connor's capture after the Porta Decumana. Bob's three captures (9ba7d981,
50e72631, 6320ae56) put the Praetorium's end at POPRANGE0 (ZoneInit's pop range 9168838, position (-817.5, -344.13,
0.0), the client's first rotation 0.409), by the way into the Porta Decumana; the script does that now
(`PRAETORIUM_EXIT`). Test `UltimateWeaponExitsTest`.

**The four in turn** (2026-11-27): the party takes them one at a time round the room, (-554.5, 210), (-569.5, 210),
(-569.5, 230), (-554.5, 230) (`PHANTOMS_IN_TURN`, `focusNextPhantom`, the next as each reaches 1 HP); Bob's bots split
over them and the gauge filled before the last (`party-bots.md`, "They fight as experts"). Retail's party of players
had them down 21, 27, 47 and 53 s in: in pairs.

**The last room's floor isn't in the navmesh** (same marks: "bots are falling left and right"): the floor the last boss
is fought on is the gimmick of event object 4334405 (EObj 2001766, its bound shared group 4175265), which sits in a layer
of the old Praetorium's layer set (82292, territory 224), so neither Kawari nor retail spawns it; its shared group is in
the territory's own layers and the client has it. `kawari-navimesh` left every gimmick's triangles out of the navmesh,
so the room had no navmesh at all (the harness's navmesh file: its tiles there hold only slopes 50 yalms over and under
it): the bots, which dodge only to somewhere on the navmesh with a path along it, dodged nothing in the whole fight
(29052 14 times, 28488 6, 28492 13), and paths failed with "start poly: 0". Now the floors of an unspawned object's
gimmick are built into the navmesh (`spawned`, `unspawned` in `kawari-navimesh`), and the collision (version 11; a
version 10 file of a zone with such floors is made again: `Collision::lacks_unspawned_floors`) keeps them. With a
navmesh, the dodges get out of every row and every line from anywhere on the floor
(`dodge::tests::the_praetoriums_rows_can_all_be_dodged`, `the_praetoriums_lines_can_all_be_dodged`, a dodger run
through retail's casts at the slowest reaction).

**What was built for it** (2026-11-18): `director:mount_player(actor_id, mount)` (a player put on a mount by an
object as a quest's event does, `ZoneConnection::mount_by_event`, or taken off it with 0: `FromServer::MountByEvent`);
`info["actor" .. id]` in `onUpdate` (every living NPC by its actor ID too: several from one layout are one entry by
layout); the lifts and the other objects are `onGimmickAccessor` with event action 23 and `warp_players`, as Castrum
Meridianum's device, each working only from its own floor; action 1128 is `PraetoriumArmor_01128.lua` (a set 4500).

**Not known, so guessed or left out**: the event ranges; why the second part began at 139.7 or 142.8 s, and what a
gauge that fills does (28500, an enrage by Boss Mod's name, was never used); which edge 28475 takes the second boss to (one of
the four at random: see below); the bosses' clocks past what the runs show (the rounds go on); **a fall at a boss** (not seen: the
party goes back to where the last lift or cutscene put it, `set_start`, the first two bosses' rooms reset themselves
and the last boss comes back whole with its own; a fall on the way was the entrance on retail, 4 s later, with no
wipe); whether the 14455s attack between their casts (they do); the members during the ride (they walk; retail's
weren't read); whether the server lets a mounted player use 1128 (nothing forbids it, untested); ActorControls 20, 62,
63 and 70 on the last boss (sent as retail did); the knockback of 28482 (its row wasn't read: damage only); BNpcBase 14616, which
retail spawned as not hostile, is hostile here so that it can be fought.

**Who's there** (drop-in `territory_1044.json`, from `questkit chronofoil --dropin 1044` over the four captures: 55
battle NPCs of 18 kinds, all `nonpop` but the four by the entrance and base 14567; three helper objects with made-up
layouts 1, 2 and 3 for the bosses' helpers, which retail spawned with layout 0). Timelines `PraetoriumBoss1_14450`,
`PraetoriumBoss2_14451`, `PraetoriumBoss3_14453` and `PraetoriumEnemy_<base>` (fourteen kinds, from the drafts), and
`Helper_9020.json`'s amounts for 28469, 28472, 28492 and 29052.

**Tests**: duty fixtures `16-af05916c`, `16-9ba7d981`, `16-50e72631` and `16-6320ae56` (`questkit duty-sim`: 137, 127,
137 and 137 of retail's events: every talk, objective, NPC brought out, the 14454s' and 14455s' ActionTimelines, the
clear; and a rehearsed wipe at the first two bosses). One known difference (`known.json`): in 6320ae56 one of the
four reached 1 HP 0.3 s before the others' 28491 and went at once; the script's second part runs 1.6 s ahead of that
run's, so there it was already casting.

### The Praetorium against its runs (2026-11-24)

Bob's first run (on `5e9e306`): "Cid is suppose to move to the terminal as we draw aggro, but he just stays where he
started", and a full look at the rest before the next. The five runs read again for everything the script hadn't
played (scratch: each actor's moves, ActorControls, NpcYells, casts and effects); what came of it, all in
`w1d5_re.lua` unless named:

* **Cid** (layout 9168666) runs to the terminal 0.2 s after talk 32920, at 6 yalms a second, by retail's seven
  waypoints from (155.8, 186.1, -4.3) to (196.8, 186.1, -4.8), turns to -0.526 there and ActorControl 63 `[48]` as he
  arrives (`D:lead`, `CID_TO_TERMINAL`; 11.2 s in every run). 63 `[18]` as the four by the entrance fall (the lift
  opening). On the first boss's floor he's put at (210.1, 76.0, -2.0), facing -1.592, 2.3 s after scene 3, with 63
  `[11]` then and again 2 s on; the boss dead, he runs 0.25 s later by (192.1, 76.0, 0.1) to (173.0, 76.0, 0.0) and
  turns to -1.571, and from then 63 `[0]` every 2 s till the duty's over (retail's pulse, all five runs).
* **The members' lines** (`party_npc_yell`: the first role that's in the party says it): 14395 (healer) or 14394
  (melee) 1.5 s before talk 32920; 14397 or 14396 (tank) at the first boss's pull; 14398 (ranged) 11.5 s after the
  hangar; 14400 or 14399 1.1 s after cutscene 283; 14402 or 14401 at the last boss's pull.
* **The bosses' yells** (`yell`, once each a pull): the second boss's 13639 with its first 28478 and 13640 with its
  second 28475; the last boss's 13643 with 28486, 13644 with 28484, 13645 with 28493, 13642 2.9 s after its 28499.
* **The second boss's leaps** (28475, no cast, an AoeEffect8 at no one where it lands: `cast_aims.json`'s "none",
  `aim_action` 0.5 s before): at 45.1, 65.9, 109.4 and 133.2 s, then 176.7 and 200.5 every 67.3 s; the odd ones to an
  edge 20 yalms out on x or z (one at random: the runs' four went to four), the even ones back to the middle, landing
  1.1 s in (`jump_bnpc`, keeping its facing); ActorControl 70 `[8201044]` 1.4 s after the first. The first and last
  bosses' 28467 and 28496 the same way to their middles (lock 2.1 and 1.1 s, the timelines' `animation_locks`).
* **The launchers**: the ten of BNpcBase 6358 (2589 HP, not hostile, never moving; layouts 9082875-9082878,
  9082880 and 9083019, 9083030, 9083041-9083043) each cast 29049 on its own spot every 9.5 to 13.2 s (600 to a player,
  `Launcher_6358.json`; unique damage), **only while their stretch was fought**: the first five from map effect 4
  to the ten's fall, the other five from the first six of the ride's sixteen falling (9082022-9082027) to map effect
  5, though the party was near before and after in every run. `launchers.json`'s 1044 entries, the director putting
  them on and off (`director:launcher`, [Quest battles](quest-battles.md)).
* **Damage types** (the Action sheet's, the effect's byte): 28473, 28493 and 28494 slashing; 28498 and 29174
  piercing; 28477, 28480, 28481, 28483, 29175, 29185 and 29186 blunt; Castrum Meridianum's 6498 piercing. Their
  scripts had made them magic.
* **Knockbacks** (the effect's `1F` and its row, as retail sent): 28476 and 28481 row 156, 28480 row 70, 29185 and
  29186 row 3.
* **Already as retail's**: the bosses' casts and their order in all five runs (their timelines). **Left out**: the
  enemies' battle chatter (BNpcNames 2124-2130 yell one of three lines every 8 s about half the time; which one and
  when looks random), Cid's 13805 during cutscene 280 (no one sees it).

Tests `PraetoriumTest` (Cid's run and 63 `[48]`, the launchers' stretches, the second boss's leaps out and back) and
`the_praetoriums_launchers_cast_only_while_the_director_has_them_on`. **Unplayed.**

**Bob's run on `f3c32e2`** (2026-11-24, four marks, read through the harness), and the points of Harmony's visual
guide to the dungeon checked against the five runs:

* **The first boss's room was sealed before anyone came** ("the arena that lead to the cutscene was blocked before
  entering ... the dungeon is literally impossible to play"): Kawari spawned its wall (EObj 2000828, at x 209) shut
  (event state 0) and Bob stopped against it at x 208.3. Retail spawned both rooms' walls open (state 7: 2000828 and
  the second's 2000822) and shut each with ActorControl 106 `[0]` 15 s into its fight, opening them with the lines
  (106 `[7]`) as the boss fell (captures 6320ae56 and af05916c). The script now opens both at setup, as every other
  duty on the framework does; `BossWallsOpenAtTheStartTest` holds every framework duty to it (Haukke Manor's last,
  a door retail spawned shut, says so: `wall_shut_at_start`). Retail's members ran in a column behind the player
  (z +1.7, 0, -1.7, about 6 yalms a second) through the wall's spot and stopped level with them as the cutscene began:
  nothing more than following through an open wall, which the bots do.
* **Cid stopped at each of his points** ("make his movement a tad stiff as he stops on each one"): one sweep a leg,
  the next only at the next update. `D:lead` now runs legs at one speed as one path (`sweep_bnpc_path`).
* **A launcher was killed**: Bob's tank bot attacked one (Heavy Swing, Tomahawk) and everyone's areas caught it.
  Kawari's spawn was retail's (battalion 4, no HOSTILE flag, display flags 0x40008); retail's ten took no hit in five
  runs. A launcher is now beyond players' areas and no bot's foe (`launcher::is_launcher`). (Display flag 0x8 alone
  doesn't say an NPC isn't fought: the last boss's four 14455s have it, and are fought.)
* **The Machinist bot stood idle mid-fight** (Fenkaa Fenlenkaar, at (221.4, 156.0, -43.9), "refused to attack"):
  the server's log has her held up by the zone's collision for 94.5 s on her way to her place by Bob (29 yalms off,
  past her 25), not attacking meanwhile, then put beside him. Fixed with Bob's next marks (below).
* **The Death Claw** (BNpcBase 14452; the guide: "This claw will tether to one player and slowly move towards them.
  If it reaches its target, it will knock them back"): retail's came at one of the four edges 20 yalms out (north,
  south, east, west, no order: the script had north then south), facing the middle, its SpawnNpc's tether target one
  of the party (a member or the player) with Channeling 17; it stood 4.9 s, walked after them alone at 3.0 yalms a
  second and, the three times of ten it got there, used 28480 on them (knockback row 70) from 3.2 to 3.7 yalms; it
  never auto-attacked. Now so (`spawn_tethered_bnpc` to a party member, `D:pursue`).
* **Augmented Uprising** (28478, "leap to the outer edge ... a massive frontal cone"): retail's went straight at the
  middle from the edge (0.00 rad off, ten of ten) and the boss stood on the edge 20.8 to 23.8 s till it leapt back,
  turning only for its 28483. Kawari kept whatever facing it leapt with and let it walk off after the tank. It lands
  facing the middle now, its 28478 `as_it_stands`, rooted on the edge till its next leap.
* **Grand Sword** (28473, "turn to face a random player"): retail's was aimed at one of the party, the tank or not
  (nine casts: a Thaumaturge, the White Mage player, a Lancer, an Arcanist...). It faced the tank in Kawari; now
  `any_foe`. Iron Uprising (28482) went at the tank every time (ten of ten), as before.
* **Veni Vidi Vici and the gauge** ("If all four phantoms haven't been destroyed before the blade energy gauge has
  reached 100%. This attack will instantly wipe the party"): the second part no longer ends at 87.9 s whatever the four
  are; with any up as the gauge fills, 28500 wipes the party (above). 28499's amounts (605 to 1650) follow each target's
  defence, not the gauge.
* **Already as the guide says**: Ceruleum Vent, Prototype Laser Alpha and Beta, Spine Shatter, Augmented Shatter,
  Augmented Suffering (its knockback from the middle), Wheel of Suffering, Horridus Bellum, Terminus Est, Phantasmata,
  Innocence, Festina Lente, Ductus, Hand of the Empire, the four's Heirsbane.
* **Not built, no data**: Iron Uprising's knockback (it hit no one in ten casts).

**The second boss, from Bob's retail run** (capture 35e30205, 2026-11-25, a party of four players; his note of
2026-11-26):

* *The ring* ("should be giving an effect electrocution when walked into"): the player out at 20.4 yalms from the
  middle (-164, 0) had Electrocution 3073 (GainEffect from himself, no end, from no one) 0.15 s on; a Lancer the claw
  knocked out to 23.3 the same. Coming back in, 3073 went and 3074 came, 15 s from no one, ticking 260-279 every 3 s
  (ActorControl 1541, ten ticks, 270 on average); nothing hit them as they touched it. The script does so for every one
  of the party while the boss is fought (`ring`, `BOSS2_RING` 20.0; `gain_effect`'s tick). Whether 3073 itself ticks
  over a long stay out there isn't known (neither stayed a second).
* *Augmented Shatter* (28477, "doesn't show its visual effect"; "more damage the less people stand near"): retail
  marked its target as the cast began, ActorControl 34 `[62]` from them (lock-on 62; the tank-buster 28483's is 218),
  and its four hits, one on each of the party stacked on the target, were 805, 981, 399 (the tank) and 896. Kawari
  sent no marker and hit each in it for the whole amount. Now the timeline gives `lockon` 62, and its recorded amounts
  are one of four's share (`RecordedAmount::shared_by`: each hit is the amount times four over how many it hits:
  alone, four times as much).
* *The Death Claw* ("does one attack that pushes its target, but never repeats until dead"; "dps should turn focus to
  it"): retail's damage dealer hit the first 2.3 s after it came and the second 4.8 s after, and both fell 8 and 11.5 s
  after coming, each after its one 28480; each stood where it struck for the 2 s it lived on. Kawari's struck and then
  stood 22 s, nobody hitting it (Bob's mark). Now its pursuit begins again after each strike, standing 4.9 s first as
  it did at the start (`clawAfter`: a guess, past what retail's lived to show), and the party's damage dealers go for
  it first (`director:focus_bnpc`, `Instance::party_focus`).
* *The way past the first two arm units* (Bob's mark of 2026-11-26, "bots are walking out of bounds"): held by the
  first at z -49 (as the bots were, at (80.5, -49.4)), retail's party went south 0.5 s after map effect 12 (the first's
  fall), and west past the second 1.3 s after 13; both are barriers now (`map_effect_barriers.json`). The bots had been
  walking through the server's wall there after their 2 s patience, out of bounds.
* *Into the stack* (Bob's mark on `18bcc9231`, "bots don't run to target of augmented shatter"): its hits on retail
  were all on the party stood 2-3 yalms apart at its target; Kawari's bots ran out of it, as from any area attack, so
  its target took it alone (four shares). Now an attack with `shared_by` is a stack (`Danger::stack`): the rest go to
  its target, set off as from a dodge, and hold once 1 yalm inside it (`party_bot::stack_spot`).
* *The knockbacks* ("nor are they effected by the knockback of augmented suffering"): 28476 (row 156, 12 yalms) and the
  claw's 28480 (row 70, 20) threw retail's party; the player's client moves its player, and nothing moved the bots.
  Now they're thrown on the server (`combat.md`, "Knockbacks on NPCs"). Retail's thrown players moved 0.84-1.02 s after
  28476's AoeEffect8 and went their 12 yalms in 0.4-0.7 s (1109.2 s into capture 35e30205).
* *The reset* ("bots gaining aggro on boss not resetting properly", "resetting was a complete failure"): after the wipe
  at 15:03:26 one Death Claw, 0x4000009E, was still there (deleted for the player 80 s later), since `despawn_bnpc` by
  layout took only one of the claws, and the director's focus on it (`Instance::party_focus`) still held, so the reset
  bots ran from beside the player back to the boss's room, where the boss's wall stopped them and the boss ("held up by
  a wall" at (-135.3, -0.5), the bots at x -132.8). Now `despawn_bnpc` by layout takes every one, and a wipe (or the
  NPC's removal) clears the focus.

* *The way west after the boss* (Bob's mark of 2026-11-26 on `f2b92b29e`: "the barrier to the next area did not lift
  when the battle of the last boss was done, also I can visibly see a shortcut that shouldn't be active yet next to the
  magitek terminal"): retail spawned 2000826 (layout 9247278, at (-216.2, -0.0)) and a second 2000789 (9058476, by the
  terminal at (-237.2, -21.6)) with event state 7 (open, not shown) and never sent either an ActorControl 106; its
  party walked west past x -207 11 s after cutscene 284. Kawari spawned both in their layout's state (shut, shown), so
  the way was barred and the other stood by the terminal. Every other EObj the duty spawned matched retail's state.
  Now `onSetup` opens both by layout ID (`OPEN_AT_START`; `hide_eobj` by base takes one copy, and each base has
  another). Test `BossWallsOpenAtTheStartTest.test_the_praetoriums_way_west_starts_open`. The state is SpawnObject's
  byte 38 (event_state), read from both captures.
  That wasn't the whole of it (Bob's screenshot of 2026-11-26 on `6cfc75108`: "Shortcut" standing by the terminal
  after the second boss, "this is not how retail had this shortcut"): the first boss's door was named by its EObj ID
  (`BOSS1_BEHIND = 2000789`), and `find_object_by_eobj_or_layout_id` takes the first object with that EObj ID among the
  instance's actors, whose order differs instance to instance. In some runs the first boss's pull showed (shut) the
  terminal's shortcut instead of the door, and the door stayed open. Retail showed the shortcut in none of its runs.
  `BOSS1_BEHIND` is the door's layout ID now (9058468), and the server warns when an EObj ID a director names matches
  more than one object there ("EObj ID … names N objects here"). Test `PraetoriumShortcutTest`.

Tests `PraetoriumClawAndEnrageTest.test_the_ring_electrocutes`, the claw's (its second strike and `focus_bnpc`),
`augmented_shatter_is_shared`, `damage_dealers_go_for_the_focus`, `the_praetoriums_blasted_walls_are_barriers`,
`the_rest_go_into_a_stack`, `a_knockback_throws_an_npc`, `a_layouts_every_npc_goes_and_takes_the_focus_with_it`.
**Unplayed.**

Tests `BossWallsOpenAtTheStartTest`, `PraetoriumClawAndEnrageTest`, the leaps' in `PraetoriumTest`,
`nobody_fights_a_launcher`, `a_path_goes_on_round_its_points_without_stopping`. **Unplayed.**

**Bob's marks on `2f0bfd4`** (2026-11-24, read through the harness): "ally player bots are completely borked in this
area" (by the first lift's floor) and "no NPC left the open hole to the outside seems the wall that was broken open
likely did not fully remove it's walls".

* **The blasted walls stayed walls.** The walls the packs blast open (map effects 2 for the five, 3 for the ten, 4
  further in and 5 for the ride's last five, timeline 2, state 1) are SharedGroups of the duty's
  ContentDirectorManagedSG no event object owns: `kawari-navimesh` built them into the navmesh and the collision for
  good, as Castrum Meridianum's way into the Black Eft's room had been, so after the client showed a hole everyone
  else still had a wall. They're in `map_effect_barriers.json` now (1044: 2, 3, 4, 5), gimmicks sealed as the duty
  begins and gone with their map effect. Bob's capture had map effect 4 sent 99 s before he left the duty.
* **Nothing made the navmesh again for them.** A zone's navmesh was made again for barriers only when its collision
  was version 7; one made after that never was when barriers were added for it. The collision (version 9) lists the
  map effect indices its build looked for, first in the file, and the server makes the zone's navmesh and collision
  again when the list isn't `map_effect_barriers.json`'s (`Collision::barriers_differ`, `is_current`; a version 8 file
  for a zone with barriers too: the Praetorium and Castrum Meridianum once).
* **Bots and enemies stood at the walls for good**: at (221.4, 156.0, -43.6), (211, 156, -31) and (226, 157, -49.5),
  "held up by a wall the navmesh goes round ... it stays", the Machinist bot of the run before among them. A walker
  stopped head-on by a wall the navmesh goes round now steps round its end, as a player does
  (`Collision::round_the_corner`, [Combat](combat.md)).

* **Bob's run on `095404aa3`** ("better, but the bots are still breaking ... if they snag anywhere and get into combat
  they go pure stupid"; mark "Orra Fenra never cleared the exit of the walkway"): the navmesh was made again with the
  barriers (2, 3 and 5 have collision, 4 none), and 2 and 4 came down with their map effects. The tank bot had gone
  out by the hole west of the walkway (by (233, 156, -33)), where Bob had gone; an enemy of the ten came north out
  of the room below towards him, and the two walked at each other through a wall for two minutes. In combat a walker
  no longer goes straight on through a wall where the navmesh stops, and a bot goes round the way its player walked
  ([Party bots](party-bots.md)). Retail's five runs never left the walkway there (x 236 to 241 from z -21 to -51),
  nor stood where the two were.

Tests `the_praetoriums_blasted_walls_are_barriers`, `a_collision_says_which_barriers_it_was_built_for`,
`a_walker_stopped_head_on_steps_round_the_end_of_a_wall`, `a_bot_cut_off_from_its_foe_goes_round_the_way_its_player_walked`. **Untested in game**; whether each of the four has
collision of its own the navmesh build says ("has no collision of its own here") on Bob's server.

**Bob's mark at the first boss on `edd693daa`** (2026-11-25, "the boss timeline seems right so far, but the bots just
walked outside the arena to avoid an unavoidable attack"): the bots ran out to (182.8, 76.0, ±18.8) from 28474 (on
everyone, a 4.7 s cast), through the room's side walls, and then had no navmesh way back. The bosses had no floor, and
a dodge's way was taken as reaching anywhere. Now each boss has its floor (`BOSS1_FLOOR` and the rest: where retail's
party stood from each boss's first action to its fall in the five runs: the first's room x 175.4 to 209.8, z -9.8 to
7.8; the second's round, to 20.1 yalms from its middle; the last's x -575 to -552, z 202 to 238), and a dodge needs a
way along the navmesh ([Party bots](party-bots.md)). Test `PraetoriumTest.test_each_boss_has_its_floor`. Untested in
game.

**The first boss's room open until his pull** (Bob, 2026-11-25: "the chamber seal for the arena ... initiates 15 seconds
after aggro is pulled on the boss of the arena ... when I got back from the cutscene the arena chamber seal was active
when it shouldn't have been"). Retail in four runs (captures 9ba7d981 twice, 50e72631, 6320ae56): cutscene 280 ends,
the boss is pulled 2.3 to 3.3 s later (the three with the cutscene's end), and in the same packet batch log 2012 ("sealed in 15 seconds") and
ActorControl 106 [0] on EObj 2000789 (closing it); 15.0 s later log 2013 and 106 [0] on the wall 2000828; at his fall
log 2014 and 106 [7] on 2000828, the line 2000829 and 2000876. 2000789 and 2000828 were spawned open (event state 7).
Kawari spawned 2000789 closed and never opened it, so the room was sealed from the start; it showed it a second after
the pull. Now it's opened at setup with the walls (`BOSS1_BEHIND`), closed at the pull, and opened again after a wipe
(no retail run wiped there). The server's own seal (2012 at the pull, the wall and 2013 15 s later) was already
retail's in Bob's run (2012 at 1201.0 s, 2013 at 1216.5 s). The second boss's room has only its wall (2013, 15 s after
2012), the last boss's no EObj. Test `PraetoriumTest.test_the_first_boss_s_room_is_open_until_his_pull`. Untested in
game.

**Prototype Laser Beta** (28471, Bob's mark of 2026-11-25: "it should have 2 indicators a ground aoe, and an overhead
symbol ... aoe markers on every player that follows the players making it unavoidable ... players who intersect with
another players position with the marker both get stacked damage"; the wiki: "Circle AoEs will be placed on every
player, requiring them to spread out"). Retail, 5.9 s into the boss's 28471 every time (captures 9ba7d981, 50e72631,
6320ae56): the four helpers were set at the room's middle (192.0, 76.0, 0.18), each began a 4.7 s 28472 naming one of
the party, and in the same batch ActorControl 34 [96, member] from each member (Lockon 96: the marker over them and the
ring under them); 5.0 s on each 28472 hit its member (one target each: none stood together). The last boss's 28492
the same, from (-562.0, -268.0, 220.0), Lockon 96. Kawari sent the casts but no Lockon, from helpers put on each
member, and landed each circle where its member stood as it began. Now `helpersOnEach` with `lockon` and `at`
(`ON_EACH_BOSS1`, `ON_EACH_BOSS3`), each circle follows its member till it goes off and catches everyone in it there
(two overlapping: two hits), and the bots keep out of each other's ([Party bots](party-bots.md)). The circle's size
is the Action sheet's. Tests `PraetoriumTest.test_prototype_laser_beta_marks_each_of_the_party`,
`a_circle_round_someone_follows_them`. Untested in game: whether the ring under the player is Lockon 96's or the
cast's own marker isn't known here.

**The hangar and the armour** (Bob's marks of 2026-11-25 on `05497d589`: "the magitek armor is not visible only it's
name tag", "the nametag can be selected but that's it ... mount it with all it's capabilities", "the player bots did not
follow me here"). Read through the harness: the hangar object (EObj 2012815, GimmickAccessor 1038) took him up
(PrepareZoning, ActorSetPos to (146.86, 102.0, -37.53)) and his bots with him; 3.5 s later they were "47 yalms behind
... put beside them" back on the first boss's floor, and each use of the armour (2012819, GimmickAccessor 1034) was
refused at once. **The server kept him where he had been**: a move within a duty (`warp_player_within`) sent the
packets but never set where the player is, and the client sends no position until it moves, so for the server he stood
on the first boss's floor (his `!mark`s said (175.67, 76.00, 2.68) from the hangar): the bots' catching up put them
beside that, and the armour works only from the hangar's floor. Now the server has a player where it sends them (the
director's `warp_player_within`, and the connection's position on any ActorSetPos for the player). **The move itself**
is retail's now too: every move within a duty in Bob's captures (30, in the Praetorium, Castrum Meridianum, the Porta
Decumana) was PrepareZoning warp type 25 (Event), hide_character 0, fade 1, and the ActorSetPos the same type 1.5 s
later; Kawari's were Normal, hidden, 2 s. Test `a_player_a_director_moves_is_where_it_moved_them`. **The armour's
model** (his marks again, after that: "megitek armor still not visible", "I can mount it though") isn't its EObj but
an **event NPC**: retail spawned ENpcBase 1042680 (layout 9083081, ModelChara 2) at (177.17, 102.21, -67.64), facing
-1.353, as the duty began, with 1043117 (9283423, at (178.59, 76.0, 0.0)) and 1043118 (9283424, at (-60.0, -103.96,
0.0)), the event NPCs of the LVD_REMAKE_GIMMICK_01 and _02 layers; all three had the director (0x80030056) as handler
and display flags 0x40008, and came and went with the player's distance (1042680 went at 746.3 s as the party was taken
below and back at 774.5 s; 1043118 came at 870.6 s, below) (capture 50e72631). Kawari sends a layout's event NPCs only
from a drop-in, and the duty's had none: they're in `territory_1044.json` now, and a duty's event NPCs carry its
director and those display flags (`Instance::give_event_npcs_to`). The SpawnObject `flag_4` difference stands
(meaning unknown). The four event NPCs of LVD_FaithLayout_re (1043391-1043394) are the Duty Support members' at the
end: retail spawned three of them at 2017.8 s, after the last boss; not here yet. **Moves on the armour**: the client's
carry jump state 3 (retail's ride: 331 moves, and 64 with 3 another 497; 64 with 1 and 2 elsewhere), which Kawari
couldn't read, so for nine minutes of riding the server had him where he mounted and his bots, standing by that, never
moved ("the bots are not in anyway follwoing me since they got here"). `JumpState` reads 3, 65, 66 and 67 now. Retail's
Duty Support members walked and fought through the ride, unmounted (their 337-380 ActorMoves each). Tests
`read_a_move_on_the_armour`, `PraetoriumTest.test_the_armours_model_is_spawned`. Untested in game. **Out of the duty
mounted** (his mark of 2026-11-25, out of the Praetorium on the armour: "when exiting a duty you shouldn't still be
mounted"): leaving a duty's or quest battle's zone now gets a player off their mount (`left_content` in
`zone_connection/zone.rs`); before, only a zone without mounts did, and Northern Thanalan has them. No retail capture
has a player leave a duty mounted. Test `out_of_a_duty_is_leaving_it`. **Gaius in the first boss's arena** (his mark
of 2026-11-25, after cutscene 280: "why is Gaius's ingame NPC here"): he's ENpc 1043117 (layout 9283423, at (178.59,
76.0, 0.0)), one of the event NPCs added above. Retail spawned him 0.4 s into each of the three runs read (50e72631,
6320ae56, 9ba7d981) and never touched him again: no ActorControl, no DeleteActor, not even when the party was taken
below (the armour's model went then). Kawari's SpawnNpc for him is retail's but for the spawn index, the hair
highlight byte (0x80 for retail's 1) and the status list's source IDs; the cutscene's packets are retail's (scene 3,
[280, 1, 37, 0, 0], the same ActorControls 0x80000016 and 0x80000015), but for the conditions: retail's director
events set condition 8 (Kawari's `Occupied33`, 143 of 147 InstanceContent and QuestBattle EventStarts in 25 captures),
Kawari's the quest events' 7. That's retail's now; it didn't hide him ("gaius is still right there", his mark on
`49667e838`). The cutscene's ending is retail's too (the Conditions, ActorControl 519 and 504, SetOnlineStatus,
EventFinish; Kawari sends 504 as ActorControlSelf where retail sent ActorControl, and its online status mask differs).
Left were the duty's opening map effects: retail's DirectorSetupMapEffects begins 6, 7, 15 and 16 at 8, 1, 8, 1 in all
four runs, Kawari began every one at 4; they're retail's now (`resources/data/opening_map_effects.json`, Castrum
Meridianum's 2, 3, 8, 9 at 1 too), and whether that's it isn't known either. Also seen: Kawari's ENpcs carry
highlights where the sheet's HairHighlight is 1 (customize byte 7 0x80; retail sent the 1 as it is). **Taken below on
the armour** (his mark of 2026-11-25: "I was dismounted in moving to this area"): the server had him mounted still,
the client got off at the move's ActorSetPos, whose `arg` was 2. Retail's is 0 for a mounted player (all 8 such moves in
Bob's 110 captures, the Praetorium's ride taken below among them) and 2 on foot (399 of 400); Kawari's is too now
(`set_pos_arg`). **Gaius's ENpcBase row** (read through the harness's sheets, 2026-11-25): 1043117 has Invisibility
0, Important false, no ENpcData, EventHandler 783 (the armour's 1042680 the same; 1043118 67), ModelChara 0, NpcEquip
597: nothing in the sheet hides him. His layer (read through the harness's layouts): LVD_REMAKE_GIMMICK_01 is active by
default, Include [264501, 82292], and its header is the armour's layer's (_02) to the flag; his EventNPC instance
(9283423) differs from the armour's (9083081) only in the CharacterInstanceObject's third word (0 for him, 1 for the
armour; Sapphire's reading, `moveAi`). Nothing in the layout hides him either. **The duty's entry against retail's** (Bob's run
of 2026-11-25 on `23467df9a`, read through the harness's captures by time; his marks: Gaius seen before, during and
after cutscene 280): retail sent Gaius's and the armour's SpawnNpc 0.4 s in, after the client's FinishLoading and
before its own SpawnPlayer, and the director's DirectorVars and set-up 1.5 s in, after its EnterTerritoryEvent.
Kawari sent DirectorVars with the ZoneInit (the script's `set_sequence(1)`, before the client had loaded) and its
own SpawnPlayer before the event NPCs (0.30 then 0.50 s); it now holds a director's variables until the client asks.
Also different: ZoneInit's flags (retail 0x2A, Kawari 0x22: CROSS_WORLD), its game festivals (retail none in the
duty, the FFVII event only among the UI's; Kawari both), and a SpawnNpc of 1043118 with Kawari's ZoneInit, before
the client loaded. The layer filter key is 0 on both (not Waking Sands-style phasing). Holding the
variables back didn't hide him (Bob, 2026-11-25). **Every retail packet naming him**, in the three runs (50e72631,
6320ae56, 9ba7d981): his SpawnNpc, and nothing else carries his actor ID, his layout ID (9283423) or his base ID, in
either direction, for the whole duty. His ENpcBase row and his layer hide nothing either (a search of the
Content*, Cutscene*, Director*, Instance*, Dawn*, Gimmick* and Lively* sheets for his IDs read only each one's first 500
rows and wasn't finished: unchecked). Found on the way:
**What the client does with him** (Kawari Witness 0.2.0, Bob's runs of 2026-11-25 on retail, a party matched with players, and on the fork, with his capture 35e30205): on retail, 1-2.6 s after each director cutscene's EventScene (right after the client's ClientTrigger 0x328 with the cutscene's ID), Gaius and the armour (1042680) go from render flags 0x0 to 0x2000800 (their draw objects go); at its end, 0x800, the draw object back, then 0x0. At cutscene 280's end Gaius leaves the client's object table, with no packet from the server: the client takes him. On the fork they never went to 0x2000800 (Cid, a battle NPC, did); at each end they reloaded. Before each cutscene retail sent EventStart, Condition, ActorControl 519 `[player, 3]` and 504 `[15]` from the player, SetOnlineStatus and the EventScene; Kawari sent 519 and 504 as ActorControlSelf after the EventScene. They go as retail's now (`party::own_cutscene_state`, `own_status_icon`); Bob's run of 2026-11-25 on `6da0ccd39` (Witness and the harness's capture): the hide now comes as retail's (0x2000800 4.7 s into the first cutscene, 0x800 at its end; the same for 280), so that was it. But Gaius still isn't taken at 280's end: the client restored him as it did the armour. **Around that end** neither server sent anything but the party's 519s (retail's other players); the client's EventReturn came 1.3-1.6 s after the restore on both. **His SpawnNpc against retail's**, byte for byte: the same but for the spawn index (5, Kawari 16), the status list's empty source IDs (0, Kawari 0xE0000000), a hair of z, and one customize byte (highlights, 1 against 0x80). **What's left that the client sees differently**: his actor ID (retail numbers what it spawns from 0x40000000: Gaius 0x400024A1, the armour 0x400024B1; Kawari's were random, and two of this run's event objects fell in the client's own range, 0xF19825CB and 0xFE388158; numbered as retail's since 2026-11-25, `Instance::generate_actor_id`), the party (retail a party of four players, its PartyList; Kawari's bots without one), the spawn order (retail's NPCs before the player's own SpawnPlayer) and ZoneInit (flags 0x2A, instance 2, server 0x11; Kawari 0x22, 0, 0). **What took him** (found 2026-11-25, after Bob: "the server must send something at some point"): it was a packet, and not one naming him. 2.4 s into cutscene 280 retail sent the first boss and eight helpers (BNpcBase 9020), and the last helper's SpawnNpc had spawn index 5, Gaius's, with no DeleteActor for him before it (none in the whole duty). A SpawnNpc into a taken index replaces what the client had there; with the cutscene on, the client showed the change as it ended, so Gaius was "gone" at 280's end with nothing sent then. Retail let the 9020 helpers go the same way (their eight indices went to the next pack at 543.8 s, no DeleteActors). The search for his actor, layout and base IDs missed it: the packet names the helper. Kawari never gave up his index. Now `director:let_go_unseen(GAIUS)` as the first boss comes (`content/w1d5_re.lua`), and the boss's spawn takes his index. Test `an_npc_let_go_unseen_is_replaced_by_the_next_spawn`. Not played on Kawari. Found on the way: UnkDirector1's 28th byte is the duty's ContentGauge row (InstanceContent's Unknown12: 58 here, the last boss's "Blade
Energy"), now sent as retail does. **The armour's actions**
(his mark of 2026-11-25: "magitek canon and photon stream aren't doing anything to enemy npcs"): the client sends 1128
(the cannon) as an ActionRequestGroundTargeted with the spot aimed at; Kawari measured its area from the rider and hit
no one. Retail's hit 1-6 enemies round the spot each use, up to 13 yalms from the rider, with an AoeEffect8 naming
0xE0000000 and the spot (capture 6320ae56); Kawari's does now (`Instance::ground_aims`, `area_middle` in
`server/action.rs`), for any player's action aimed at the ground. 1129 (Photon Stream), from Bob's capture 35e30205 (2026-11-25, 17 uses of his and 9 of the party's): an
ActionRequest at the rider himself, an AoeEffect8 (an ActionEffect1 with one hit) at the rider with no target, a line
from him (the Action sheet's CastType 4, 10 long, XAxisModifier 2 wide), 3000 to each enemy hit (effect kind 3, then
kind 27 with the action, flags 0x80, as 1128's 4500), 0-2 hit a use. Both lock the rider for 2.1 s every use (Kawari
gave 0.6), and 1129 gets ActorControlSelf 17 `[57, 1129, 150]` though its Recast100ms is 0 (a weaponskill: the
shortest GCD). `actions/011/PraetoriumArmor_01129.lua`, `SPECIAL_ANIMATION_LOCKS`, the recast in `server/action.rs`.
Not played on Kawari.

**Below, after the ride** (Bob's marks of 2026-11-26, read with his capture 35e30205):

* *The arm units* ("still invisible"): the four Proto Ultima arm units (BNpcBase 14566, layouts 9082092-9082095) spawn
  hidden (display flags 0x40028), as Kawari sent them, but retail brought each into view 0.58-0.85 s on: ActorControl 36
  `[1, 142]` (Appear, fading in with ActionTimeline 142), then 54 `[1]` (targetable). Kawari never did. Now
  `spawnWalker` (`director:appear_bnpc` with `WALKER_APPEARS`, its default 0.75 s).
* *The armour below* ("visible before the cutscene"): ENpc 1043118 (layout 9283424, at (-60.0, -103.96, 0.0)) was
  spawned by retail 2.3 s into cutscene 392, as the cermet blast door fell; Kawari had it out from the start (the
  drop-in). It's `nonpop` now and the script spawns it then (`ARMOUR_BELOW`); an event NPC a director spawns gets its
  director and display flags 0x40008 as the others (`LuaDirectorTask::SpawnBattleNpc`).
* *The cermet blast door* ("treated as an enemy npc rather then a stationary door", "placed in a specific spot on the
  door itself"): retail spawned BNpcBase 14616 (BNpcName 2132, layout 9089992) with `gimmick_id` 4189149, its
  SharedGroup (ContentDirectorManagedSG 77's index 7, the door the client sets it on), and in its whole fight it sent no
  ActorMove, ActionEffect or ActorCast: only its engagement (ActorControls 4 and 0, its target, FirstAttack) and its
  fall. Kawari spawned it with no gimmick, and it walked, turned (18 ActorMoves) and auto-attacked (12 ActionEffect1s).
  Now the drop-in names its gimmick, its timeline (`PraetoriumDoor_14616.json`) has no auto-attack, and an NPC spawned
  onto a layout object never moves or turns (`npc_behavior::attached_to_layout`, also for `face_for_cast`). Retail's
  character flags were 1 (no HOSTILE); Kawari's stay 2, since the server's auto-attack and hitbox go by HOSTILE.
* *Walls the client had taken away* ("bots stuck behind invisible wall"): Kawari's bots were held at x -36 and at x
  -47.2 for 47 s on their way west to the door, after the client had opened the way. Retail's party first went west
  of x -36.2 at 658.6-660.9 s, 2.1 s after map effects 14 (timeline 1, state 1) and 18 (2, 1), which come as the fourth
  arm unit falls; their SharedGroups were built into Kawari's collision. They're barriers now
  (`map_effect_barriers.json`), with the door's own, 6 (1, 4) and 7 (4, 4), sent as it falls. The navmesh is made again
  for the new list the next time the duty is entered.

* *The arm units walking* (Bob's next mark: "should stay in place"): retail's four sent no ActorMove from their spawn
  to their fall, their 29185, 29186 and auto-attacks all from where they were put (capture 35e30205); Kawari's walked
  after the party. Their timeline says `fixed` now: an NPC whose timeline is `fixed` never moves or turns
  (`npc_behavior::stays_put`, with those on a layout object). Test `a_fixed_npc_stays_put`.
* *"Killed me in two hits"*: no enemy did it. The server's capture has the player's health at 26 after his first
  Photon Stream and 0 after his second, with no enemy's action on him: a player's line went to its target alone,
  and 1129 is aimed at the rider. A player's line, cone, cross or donut is an area now (`shaped_area` in
  `server/action.rs`), from them, the way they faced as they used it, catching enemies by their hitbox; the caster isn't
  in it. Test `a_player_s_line_is_an_area`.

Tests `PraetoriumTest.test_the_arm_units_come_into_view`, `test_the_armour_below_comes_in_cutscene_392`,
`an_npc_on_a_layout_object_never_turns`, `the_praetoriums_blasted_walls_are_barriers`. Not played on Kawari. `duty-sim`
leaves out a script's event NPCs' spawns (a retail run lists battle NPCs only).

## The Jade Stoa

ContentFinderCondition 290, territory 746, InstanceContent 20051 (director 0x80034E53), level 70. From Bob's Chronofoil
capture 84700114 (2026-11-24, visit 0.4): Bob a level 88 White Mage and a friend's level 86 Gunbreaker, unsynced, two
players; won at the first attempt, Byakko falling 1235 s after the pull. Read with `questkit chronofoil --battle` and the
visit's packets (ActorSetPos for the helpers' spots, AoeEffect8's aim for where each area landed, ActorControl 220 for
the throws), numbers only; cactbot's timeline (`byakko.txt`, territory 746) has the same order 4.5 s off. Boss Mod has
only the Unreal version. The script is `content/cfc_290.lua` (its ShortCode isn't known here: the server's fallback);
drop-in `territory_746.json` (Byakko 8439 at layout 7231121, Hakutei 8440 at 7231122, the orb 8441 at 7231123, two
helpers 6358 at 7231126 and 7231127, the leaper 8546 at 7236115; all `nonpop`, the director brings them; retail's 27
other helpers had no layout, so the script brings 32 copies); timelines `JadeStoaByakko_8439`, `JadeStoaHakutei_8440`,
`JadeStoaOrb_8441`, `JadeStoaLeaper_8546` and the helpers' amounts in `Launcher_6358` (the base's one file); 36 action
scripts `JadeStoa<Byakko|Hakutei|Helper|Orb|Leaper>_<action>.lua` (damage types from each hit's byte: blunt 0x73 for his
auto-attack, 10798, 10806, 10819, 10822; slashing 0x71 for Hakutei's auto-attack and 10802; magic the rest).

**Level.** The run was 16 to 18 levels above the trial. Its misses aren't the trial's (85 of Byakko's 160 auto-attacks
missed; a synced party is at its level, `levels_for_a_miss`); its amounts are: an enemy's damage before the target's
defence doesn't depend on the target, and the defence's share differs a few percent between level 70 synced and 88 (15
× defence over the level's divisor), so each action's `recorded_amounts` is the White Mage's median as recorded, the
tank's where only the tank was hit (the auto-attacks, 10797, 10802).

**One clock from the pull**, every part on it (Hakutei's health didn't end his: he stood at 54 % when it ended):

| Seconds | What |
|---|---|
| 0.7 | Talk 18600 (the pull) |
| 0-105.8 | Byakko: 10799 (raidwide), 10797 (tank-buster), a seizing (24.3), 10798, 10797, his orbs in twos (61.6), 10799, two 10796 from the middle, a jump and 10796 from the edge (88.9), 10071 and a jump (105.8) |
| 107.6 | He leaves (9681; untargetable, ActionTimeline 7737, put 80 yalms below at 114.8); Hakutei comes (9679) |
| 114.8-178.5 | Weather 96; the helpers' 10793 at each of the party (2.2 s) and puddles there (EObj 2002601, 3.4 s on for 7.6 s: 273 to whoever stands in one, 4 yalms here, a guess); 10802 twice on his target; marker 87 on one of the party and 10828 on them 5.1 s on; 10801; 9822, 10825; 10827 (19.7 s, everyone, 783 for 8 s); he goes (ActionTimeline 7738, untargetable and held: retail's stayed, hidden) |
| 176.9-290.5 | The intermission: talks 18607, 18608, 18609, 18610, 18603, 18611; BGM 522; weather 93; 1479 on everyone (198.7 to 259.3); chasing circles (10817 at each of the party, 10818 there 6.05 s on: 205.7, 207.7, 209.7, then every 2 s from 223.9 to 233.9); 10822 from the middle (213.4, 237.7); the leaper (8546) at (14.1, -14.1), (0, -20), (-14.1, -14.1), 10819 1.1 s after each; 1513 for 5.1 s; Byakko back (10794, weather 94, 783 for 5 s on everyone, BGM 1 then 523, targetable at 267.3); 10829 on everyone (274.4) |
| 290.5- | Byakko's last part: 10797, then from 300.7 a block once (183.1 s) and another over and over (205.1, 206.2 and 206.3 apart in the run: 205.9 here): the eight circles twice, everyone marked (101) for 10811, 10800, 10799 with 10830 6.2 s on, two seizings, 10798, jumps and 10796, the orbs in threes, 10797 |
| at 10 % | Talk 18613 with the next marking |
| his fall | The duty complete 2.1 s on, scene 3 (cutscene 1734, `{1, 18}`) 3.6 s on |

* **A seizing**: 10208 (3.7 s) on one of the party, or 10070 (instant, the second of a pair: someone else) stuns them
  (201) and 10209 seizes them (1477) 5.1 or 1.1 s on; a helper is put 14 yalms out at a random angle with marker 62
  over it (ActorControl 34 [62, the helper]); for the first of a pair he jumps to one of two spots 4 yalms out across
  the middle (on a multiple of 45 degrees) and casts 10210 (4.7 s) at the other, coming down there; the second dashes
  back. 0.8 s after he's down the seized is thrown to the helper's spot (ActorControl 220, GimmickJump row 10, landing
  to 0.04 yalms of it; `director:toss_player`), the helper's 10806 lands round them, and the stun and seizing go.
* **The orbs** (8441): out of the middle 5.2 s after his 10221 began (1480 on him till the last set), two back to back
  (first part) or three 120 degrees apart (last part: -62, 180, 60) every 2 s, eleven sets, the first three the same
  way and each after 18 degrees on (one way or the other: both in the run), at 2 yalms a second to 19.7 out, where they
  fade; one goes off (10824, 202 for 90 s) on whoever comes within 1.5 yalms of it (the 16 hits: 0.07 to 1.46) and
  falls 2 s later.
* **The eight circles**: four helpers at 5 yalms on the diagonals and four on the axes, one set 3.1 s after the other
  (either first), 10808 (4.7 s; 482 for 8 s), then each steps 5 yalms out (10809) three times, 6.15 s after its cast
  began and 1.07 s apart.
* **Everyone marked**: ActorControl 34 [101, their ID] from each (`director:actor_control`), his 10215, and 8.1 s on a
  helper's 10811 at each.
* **His jumps**: 0.8 s after 10071, straight there (`jump_bnpc`), the cast 0.9 s after: to the middle for his orbs and
  10796s there (facing one of the party), to one of eight spots 19.6 yalms out for 10796 from the edge (facing the
  middle).

Tests: `JadeStoaTest` (the throw to the marked spot, the orbs' spiral and their going off, the circles' steps, the end),
duty fixture `290-84700114` (226 events matched; Byakko's fall written in by hand: retail sent none, his health 0.18 %
at the last look), a wipe rehearsed. **Unplayed.** Known differences in the fixture: retail's fourth orb wave of the
last part had 30 orbs, not 33, and three came as he fell; Hakutei was there from zone-in, hidden (display flags
0x60008), and shown by his 9679, whose effect of kind 61 Kawari doesn't know: he's spawned as he comes here.

## The three hard trials

The Bowl of Embers (Hard) (59, territory 292, InstanceContent 20004), The Navel (Hard) (60, 293, 20005) and The Howling
Eye (Hard) (61, 294, 20006), level 50, **a full party of eight**. Built on 2026-12-30 from Bob's Chronofoil captures of
that day, all clears:

| Capture | Party | Ifrit | Titan | Garuda |
|---|---|---|---|---|
| f7428381 | eight, Bob a White Mage | visit 0.7, 142 s | | visit 0.11, 164 s |
| 4e6e5a6c | eight | | visit 0.1, 218 s | |
| c7913fc7 | eight, Bob a Summoner | 0.3, 192 s | 0.15, 202 s | 0.10, 145 s |
| 1fe61bf6 | Bob's Paladin and a friend's Sage, unsynced | 0.5 (left), 0.7 (290 s), 0.9 (131 s) | 0.22, 500 s | 0.15, 439 s |

That's three pulls each to the end (Ifrit four), and 1fe61bf6 went slowly on purpose: it has the loops gone round, the
nails, a sister and the gaols left standing, the second round of whirlwinds and the Eye of the Storm. **c7913fc7 came after the scripts were written from the
others**, so it tells how right they were ([below](#what-the-third-run-changed)). What none
shows is in [Known Issues](known-issues.md#the-three-hard-trials-2026-12-30-unplayed). Cactbot's `titan-hm` has the end
of Titan's last loop, Boss Mod's `T13TitanH` the arena's edge. They're unlocked by [quests](quests.md) 1048, 1157 and
1158. Drop-ins `territory_292.json` to `_294.json`; timelines and action scripts `TrialHard*`.

**What they have in common.** Everything the bosses do but swing is the script's, on clocks from the last line, leap or
return (`plays`). Their parts begin the instant their health is under the mark (69.99 %, 89.97, 79.98, 49.998 seen), under
a lock as soon as not, and what they do then waits till they're free. **All three's second part begins at 90 %.** Each has a coffer (202, 203 and 201) 0.1 to 0.4 s after the fall, with a weapon and that boss's
weapon coffer (36135, 36137, 36136).

### The Bowl of Embers (Hard)

| Part | What he does (seconds) |
|---|---|
| from the pull | Incinerate (1353) 1.2, 14.9, 25.8, 36.7, Vulcan Burst (1354) 8.0; round again at 46.3 |
| below 90 % | 1.1 after his lock: Incinerate, Vulcan Burst 4.8 on, Eruption (1355) 9.6, Incinerate 16.0; one double's Crimson Cyclone (457) 20.7, back 9.5 s later; Eruption, Incinerate, Eruption, Incinerate... |
| below 70 % (2601) | Incinerate, Vulcan Burst, three Eruptions in a row under one of them (0, 1.97 and 3.99 s), eight Radiant Plumes (1356) 20 yalms out, Eruptions, four plumes 8 out, two doubles; 56 s round. Sear (452) every 8 s |
| below 50 % (2602) | 1398 once he's free, the nails (210) 3.75 s on, Incinerate and Vulcan Burst and Eruption; Sear every 6 s; at 58.8 s Hellfire (1357) if one stands |
| from 2604 | Sear every 4 s; Eruptions under three, three doubles, eight plumes, four |

The nails fallen: status 775 and 2603 at once; once he's free 140, the middle 2.67 s on, 141, Hellfire at 3.43; 2604 at 9.76. With all
four down it does about 2020 to who isn't a tank (900 through a Sage's barriers), **with three standing over ten times that**
(10191 to a Paladin through his block, 11036 to a level 80 Sage). Sear goes on every 4 s from the last nail's fall, but for
while he's away. After 2604 he runs to his target first: Incinerate 1.2 s on, 1.8 with 11 yalms to go.

Crimson Cyclone: he's untargetable, his doubles start from 21 yalms out at eight points round the edge, each the next
one clockwise from the one before (NW; NE, E; E, SE, S; W, NW, N; NW, N, NE), their casts 1.43, 3.40 and 5.40 s on.
They're spawned hidden: ActorControl 414 `[1]` with 415 `[0]` shows each as it's put, 414 `[0]` hides it 7.33 s after its cast
began, and hides him meanwhile (five uses). Without them he leapt and nothing came (Bob's mark of 2026-12-31).

His helpers each do one thing at a time: a cast (2.98 s) and its lock (2.1). Retail's eight plumes left out the helper of an
Eruption not yet over; Kawari's took it, and three plumes came a second after the rest (`freeHelper`). The first is Sear's alone.
Eruptions follow a healer or a ranged damage dealer, his tank only when there'd be too few.

**A stun holds his clock.** The Paladin stunned him for 5 s as he left for Hellfire: status 2 at 259.41, off at 264.40,
and he was in the middle 7.67 s after his line, not 2.67.

### The Navel (Hard)

He leaps at 90, 80 and 60 %: untargetable, 140, the middle 1.16 s on, line 3804, his music (158, 159, 160) and
DirectorVars at 3.17, Geocrush (1365) cast at 3.26, landing at 6.26; targetable at 6.62. Geocrush hurts less further out
(3267 at 5.4 yalms, 2721 at 9.5, 1241 at 21.7).

**The floor goes.** 26.4 yalms round, then 23, 20 and 15 (`director:floor`, [Combat](combat.md#off-the-edge-serverbrinkrs)). Landslide
(1364) throws 15 yalms: it threw two off in 4e6e5a6c. Each fell at 26.7 yalms a second and died 25 to 42 yalms down
(ActorControl 80 with all they had, then PrepareZoning), and lay in the middle 1.56 s later.

**The boulders** (1443): the log's 2146 with his name and 1435, each spawned unseen, landing (Bury 1051), bursting (1052,
4.7 s; 3149 to 3335) and gone. The clock goes round clockwise from any of eight spots, the centre last (14 yalms out, 12
in the last part); the line is the middle, one side, the other; the diamond is the centre, four at 6 yalms, four corners.

**The gaols** (1505). Rock Throw (645) gaols one of the party (statuses 292 and 62). In one, nothing of Titan's reaches
them: his Tumults and Weights hit the other alone, he turned to them, and with both in gaols he swung at nobody
([Combat](combat.md)). A gaol stood 58.7 s and did nothing. **Granite Sepulchre (1477, 14.7 s, 12536 to 13772) comes
once nobody's left outside**, from every gaol, 1.6 s after the last is seen; each falls 1.03 s after. With everyone in one
the third part's Landslide doesn't come and the rest is 5 s sooner.

**The Heart** (1508, no layout ID on retail, 99293001 here): 2.40 s after the third Geocrush; a part of him, 41993 HP; he
has status 328 and fights on. As it breaks (62.8 s at the most) he finishes what he's at, leaps, and Earthen Fury
(1366). The last part is a loop of 255.3 s.

### The Howling Eye (Hard)

She vanishes (1415) and is back 3.65 s later (1416). **Her attacks are one order all through**, from a Slipstream (1382):
Friction (1379) 6.0, Downburst (1380) 9.8, Wicked Wheel (1381) 16.3, Downburst 23.1, Friction 25.6, Downburst 35.4,
Slipstream 38.8, Friction 44.8, Wheel 48.7, Friction 52.6; from her pull 31.4 s in, with her sisters 6.45 s after she's
back, three times the same to a tenth. Friction is never on whom she fights.

| Part | What's new |
|---|---|
| 90 % | Mistral Song (1390) from the north; six razor plumes (241) 8.7 s on, out of where she stands; 58.5 s on Mistral Shriek (1384) from the middle |
| 60 % (3701) | eight razor plumes at eight spots |
| 50 % (3702) | Aerial Blast (1385): 1740 with four monoliths standing, 5891 with one; 3703 |
| +15.1 s | Great Whirlwinds (1386), four circles every 6.08 s, for 82 s, her sisters beaten or not |
| +38.3 s (3704) | from the south: Chirada (1567) and Suparna (1566), a red tether (290: 1.3 times her damage) and a green one (279: 2510 every 3 s) |
| +65.8 s from there | whirlwinds in pairs going round, seven razor plumes and a satin one (1535: Sleep, 9 s), and at 32.9 the Eye of the Storm (1387: a ring from 12 yalms, drawing in), fourteen times |
| +53.2 s | her sisters from the east and west, each with the tether the other had (log 2121, no line) |

**The monoliths** (240) crack below 65 %, break below 35 % and are held at 1 HP (`onHealthFloor`), where they go: ActorControl
31 `[0, 0, 118]`, 116 and 112 with 1713, 1714 and 1715. A plume left standing blows 24.9 s after it came (Featherlance
1388: 2320 to a monolith, 250 to a healer; Thermal Tumult 1389.)

**The plumes stand, then run** (2026-12-31, Bob's marks: "razor plume doesn't spread out like in retail"; from all seven
captures of both Howling Eyes). Each stands where it came out till it's first hurt or for 4.7 to 5.1 s, then runs: a razor
plume at a monolith, stopping 4.8 yalms from its middle. Which one is chance: of 84 that got there, 18 were at the nearest of the
four, 19, 22 and 25 at the next. **No hit and no Provoke turns one**, a party of eight's neither; as its monolith is let go
(2.3 to 2.7 s after it crumbled) it turns to whoever has hurt it most, not to another monolith. Kawari's hated its monolith by
300 and turned on the first to hit it. Now `director:stand_till_hit` and `director:fixate_bnpc`. The first six come from the
north, where her tanks keep her till they're off (she moved 4.6 s after the last two); the bots took her back to the
middle after Mistral Song, so the six came out among the party. The one at (22.3, -0.1) is in the arena's edge, off the navmesh,
and circled the strip outside: it comes in by the nearest navmesh that has a way (`navmesh::way_from_the_edge`.)

**Her sisters** go at 1 HP: untargetable, ActorControl 607, their status off her, deleted 1.1 s later. Left standing 43.3 s,
their tethers go, they vanish, come back in the middle and Mistral Shriek (2585 and 2760 each), and then they're gone. 9786 HP
each. Who has the red tether first is either (Suparna twice, Chirada in c7913fc7), and the other the next time (seen once.)
In Bob's run of 2026-12-31 both tethers did what retail's do (1.3 times, 2510 and 2586 healed), but the bots left the second
sister standing for her last 43 s: whoever the director had them focus stayed a focus, Garuda first. Now the last named comes
first (`Instance::party_focus`), in every duty.

### What the third run changed

c7913fc7's three fights, the scripts' actions beside retail's from pull to end: **Titan's 60 within 0.6 s, one more than
retail's** (his first Rock Buster, 4.2 s in, didn't come: why isn't known). The other two were wrong in these:

| | Was | Is |
|---|---|---|
| Ifrit's second part | 89 % (the guides') | 90 %: his Incinerate comes 1.15 s after his health goes under it, three times |
| Garuda's Mistral Song | 85 % | 90 %: she went at 86.8 here, 85.0 before, each 0.95 s after the lock her 90th percent fell in |
| Garuda's first plumes | from the north | from where she stands (4.8 yalms off it here) |
| three Eruptions in a row | he was free after the first's cast | they keep him 7.6 s, and go on under his next line |
| the last nail's fall in a lock | he went at once | he goes once he's free |
| Hellfire, Radiant Plume | 908, 1485 | 2020, 2000: the first were through barriers |
| Mistral Song, Slipstream, whirlwinds | 2330, 1830, 2390 | 3290, 2590 (without her Damage Up), 2220 |

Now each action of c7913fc7's three fights is within a second of retail's, but the Rock Buster.

### What the bots do

The nails, a gaol, the Heart, the satin plume, the green sister then the red, the razor plumes: one at a time
(`focus_bnpc`). For Geocrush they stand 1.5 yalms inside what'll be left of the floor (`party_spots`). They hide
behind a monolith (`sheltered_by`), keep off the whirlwinds' circles (`hazard`) and get out of the rest by its shape.

**Checked:** `questkit duty-sim 59 60 61` (ten runs, and a wipe rehearsed in each);
`IfritHardTest`, `TitanHardTest`, `GarudaHardTest`; `npc-audit` of all three: nothing.

## Thornmarch (Hard)

ContentFinderCondition 66, territory 1067, InstanceContent 20011 (director 0x80034E2B), level 50, **a full party of
eight**: two tanks, two healers, four damage dealers. Hail to the King, Kupo (1190) sends the player there. Built on
2026-12-02 from two retail runs: Bob's Chronofoil capture a6893e03 (visit 0.15: his level 50 Summoner with seven other
players, the king falling 137.1 s after he came) and Connor's af05916c (visit 0.46: a level 50 White Mage with seven,
110.0 s; the first build missed it: the captures' registry in the diagnostics repository doesn't list Connor's), both
won at the first attempt; `questkit chronofoil --battle`, the visits' packets, and Boss Mod's module for which action is what (`RealmReborn/Trial/T08ThornmarchH`). **Untested in
game.** Its ShortCode isn't known here, so the script is `content/cfc_66.lua`; its drop-in `territory_1067.json`.

**Gone over again on 2026-12-04** (Bob, before playing it: "go over your attempt to recreate it scruitinize every
detail"): every call the script makes in `questkit duty-sim` set beside both runs' packets, the Action sheet's rows
29187 to 29217 read through the ControlPanel's harness, and each enemy's hits measured again. What was wrong, and is
right below:

| What | It was | Retail |
|---|---|---|
| The king's 29206 | on his target | on the **second he hates**, the other tank, both times (20 and 54 on his EnmityList to the first's 100; his auto-attacks stayed on the first): `info[layout].second_id` |
| The spread (29192) | 3.77 s after 29191 begins | 4.06 and 4.07 s, all four times (the 2.7 s cast lands 3.0 s in) |
| A new wave's first target | the fallen one's enmity whole, so its tank | none of it: each one's first target came 0.27 to 0.66 s after it was shown, the nearest five times in twelve, the fifth and sixth nearest twice, both of a wave the same player three times in six (whoever hit it first, it seems), while its casts kept time from its being shown to 0.02 s. Here each goes for the nearest with the least enmity there is (`goFor`), and the first hit has it |
| 14623 | kept 15 yalms from its target | walks up as the others (nine hits from 1.0 to 5.1 yalms), though its auto-attack 29187 is a shot with a range of 25 |
| 14625 | stood where it was, with a reach of 25 | goes for its target as the others do (5.6 yalms in Bob's run, to 3.4 from them, turning as they moved); it never hits |
| Hitboxes | 0.5 for all eight, written by hand | not recorded (no packet has them): the game's own for each model, as for every timeline without one |
| The amounts | what tanks took, for the auto-attacks, 29214 and 29206 | `recorded_amounts`' `players` is what a caster or healer took, a tank's worked out from it: tanks took 0.54 of a caster's from the physical hits and 0.63 from the magic ones, so the auto-attacks are 1000 to 1110 (they were 572 to 631), 29214 3750 (2027) and 29206 4100 (2347) |
| The stack (29204) | each of those in it 2118 | **shared**: 2118 with seven in it (`shared_by`); Connor's eight took 0.72 of Bob's seven's where the spread just before was 0.83 of Bob's |
| Damage types | all magic | the effects' type byte: 870, 29196, 29197 and 29215 slashing (29216 too, by the sheet), 872 blunt, 29187 a shot, 29192 and 29214 piercing; the rest magic |
| Vulnerability Up (1789: 29196, 29197, 29207, 29215) | one, however many times, and no more damage for it | one more each time, a fifth more damage each ([Combat](combat.md)) |
| Whose line | 14620's, 14624's and the king's | nobody's (speaker 0, the BNpcName alone) for 33804, 33809, 33806 and the three calls; 14620's for 33805 and the king's for 33803 and 33807 |
| The helpers' casts | under the first moogle's name (their spawn's, 718) | each helper let go, named and taken by whom it casts for before every cast (`castsFor`): 721 for the spread, 722 for the towers, 725 for the stack and the tanks' |
| As the duty begins | only the first moogle in the fight | ToggleWeapon `[1, 1]` and SetBattle `[1]` on all nineteen (the six unseen and the twelve helpers too) 0.04 s before the first talk |
| The pool (event object 2002791) | there, then deleted | hidden (ActorControl 106 `[7]`) 14.83 s after it comes in both runs, deleted at 18.09 s. (It poisons: the next table; "got nothing from it", written here on 2026-12-04, was wrong) |
| The coffer | none | Treasure 228 (layout 4377981, 12.9 yalms north of the middle) 0.09 and 0.13 s after the closing scene begins; it held items 2208 and 36138, and 1742 and 36138 |
| The helpers at the end | deleted | each let go first (ActorControl 417 with no one) |
| A moogle's cast after it's shown | 0.09 s late (counted from its SetTargetable) | 6.66 (14623, 14624), 6.67 (14622), 8.15 (14621), 6.9 (14625: 6.92 and 7.37), 18.7 s (14626) |
| `questkit duty-sim`'s party | each of a retail run's other players twice (as `player2` and `party2`), so the spread came down on fifteen | each once (`Dungeon:update`); the server's own list never had them twice |

**And once more on 2026-12-05, with a guide** (Bob: "one last time same as before except now with a trusted video
guides run down on mechanics", The Scrub's *Thornmarch (Hard)... simplified*,
[youtube.com/watch?v=3GX13CrTEHg](https://www.youtube.com/watch?v=3GX13CrTEHg), from his transcript), each of its
statements set against the script, both runs' packets again, and Boss Mod's module read in full
(`BossMod.Modules/RealmReborn/Trial/T14ThornmarchH`: its actions with whom each is cast on, its areas, the actors'
radii). The guide and the runs agree on everything the runs reached but its stack, which it gives to the archer
(the helper casts it under the king's name, 725). What it showed was wrong or missing:

| What | It was | The guide, and what backs it |
|---|---|---|
| The pool | did nothing | "a poison puddle in the middle of the arena, which if you run through it gives a 15 second poison damage over time debuff". Bob's run has it: **status 3082 for 15.0 s from no one** (source 0xE0000000, no action) on a Monk and a tank, taking 457 to 501 every 3 s five times from each, lost by ActorControl 21 15.0 s on. They got it 3.2 and 3.9 s after the pool came, within 8 yalms of its middle; a player through it 0.4 to 2.8 s after it came there, and Connor's two (0.5 to 2.1 s after, and after it was hidden) got nothing. So: from 3.0 s after it comes until it's hidden, 8 yalms round it (`poolHarms`, `director:gain_effect` with a tick of 470), again every 3 s for one who stays (a guess). The last pass looked for it among the players' own statuses and missed it in the second half of the status list |
| 14622's heal (29212) | on itself, under a fifth of its own health | "can heal the moogle it casts on": Boss Mod's action list has it cast on 14625, Connor's run on itself (at 20.0 % with 14625 at 30 %). Either of the two under a fifth, once each |
| The king's 29206 | each in it 4100 | "a tankbuster stack, so only the tanks should stand in this marker... tanks can take it solo but you'll need good gear and mitigation": shared (Boss Mod's shared tankbuster), 4100 with two in it (`shared_by` 2), so 5200 or so to a tank alone |
| The third call | its two did what each did in its wave (towers after 8 s, then 29211) | 14624's towers "but this time some players will get an AoE tracking them for three small AoEs" (the king's 29198, then helpers' 29199 three times, Boss Mod's three comets) and 14622's "several sized circular AoEs from the middle... stand outside the first central AoE until that inside AoE goes off and move into it" (29200, then helpers' 29201, 29202 and 29619: 10 yalms, the ring to 20, the ring to 30). Towers with their king stand 16 s (Boss Mod; 8 in their wave) |
| After the third call | the three calls again every 158.7 s | "a stack marker followed by the King casting a straight line AoE at a random player, then a tankbuster and several roomwide AoEs. Mechanics will repeat from here": 29203 with 29204, 29208 (50 by 10) at one of the party, 29209 on his target, 29210 twice, then the first call again 15.1 s after the last 29210 begins (as retail's second and third calls came after theirs) |
| Hitboxes | the game's own for each model | Boss Mod's radii: 0.9 for the seven, 3.0 for the king |

Neither run reached anything after the third call's two were brought, so **when** each of those comes is a guess laid
out like the first two calls (`KING_CLOCK`), and their amounts are those of the nearest thing that was seen (the
action scripts say which). The Action sheet has the same casts and areas as Boss Mod for all eight.

Looked at and found right: the drop-in (layouts, display flags, HP, levels, the twelve helpers), every NpcYell and
talk and their times, the map effects of the towers, the king's clock (each row within 0.05 s of both runs), where
the seven are put for his calls, the arena (players pressed against its wall were 21.4 yalms from the middle), the
Action sheet's areas (29196 and 29197 are 20 yalms from the caster's middle, CastType 2; 29194 5, 29195 40, 29207 8,
29216 6; 29213 and 29215 CastType 13 at 30 and 20), statuses 1789 (60 s) and 3080 (12 s, parameter 4297), and the
end (scene 3 with 402 and `[1, 18, 0, 0]`, the director's 0x40000003 and both time flags cleared.)

**The party.** The Duty Finder fills what's missing by the duty's ContentMemberType, as it does for Castrum
Meridianum and the Praetorium (`party_bot::fill_duty_party`): alone, a damage dealer gets two tanks, two healers and
three damage dealers. Retail's eight came in at (0.1, 0, 14.9) facing north, inside the entrance circle (event object
2000182, layout 4377979, hidden as the duty begins.)

**Who's there** (all `nonpop`, brought by the director):

| Layout | Base | BNpcName | HP | Where | What |
|---|---|---|---|---|---|
| 9135959 | 14620 | 718 | 25760 | (0, -6) | The first: seen and targetable from the start (display flags 262144) |
| 9135958 | 14621 | 719 | 25760 | (-6, 3) | The second wave's; unseen and untargetable until then (393224, as the Porta Decumana's three), as the five below |
| 9135956 | 14623 | 721 | 25760 | (6, 3) | The second wave's other, whose auto-attack is a shot (29187) from as near as the others' |
| 9135957 | 14622 | 720 | 25760 | (0, 6) | The third wave's |
| 9135954 | 14625 | 723 | 25760 | (0, 0) | The third wave's other, which goes for its target but only casts |
| 9135955 | 14624 | 722 | 25760 | (6, -3) | The fourth wave's |
| 9135953 | 14626 | 724 | 25760 | (-6, -3) | The fourth wave's other |
| 9135968 | 9020 | 718 | 44 | (0, 0) | Twelve helpers; they never move (each cast names its target or is aimed) |
| 9135952 | 14627 | 725 | 335016 | (0, 0) | The king, brought once the seven have fallen (262187: shown by Appear with ActionTimeline 142) |

**The seven** (seconds from the duty's beginning, DutyCommence, in Bob's run; nothing pulls them. Connor's run had
every cast the same time after its moogle came, to 0.1 s, but 14625's first, 7.5 s for 7.0):

| When | What |
|---|---|
| 2.0 | (2.4 in Connor's; 2.2 here.) ToggleWeapon and SetBattle on all nineteen, talk 33804 (BNpcName 718, nobody's), and 14620 goes for the nearest of the party. Its auto-attacks (870) every 3.0 s, 29216 (2.7 s, 6 yalms round it) 8.1 s in |
| 14.6 | **A wave comes the moment the one before has all fallen** (its Kill, not its Defeated 2.05 s later): each of the new ones SetTargetable and its line (NpcYell), the fallen one's line, the director's 0x80000002 with the count of waves fallen (1, 2, 3), and ActionTimeline 4561 on each 0.09 s later, which shows it. 14621 (lines 1950, falling 1952): 29215 (4.7 s, a quarter circle of 20 yalms: 1741 and Vulnerability Up for 60 s) 8.15 s after it's shown and every 10.7 s. 14623 (1960, 1962): 29191 (2.7 s) 6.66 s after it's shown, and **1.07 s after it lands (4.07 s after it begins) a helper's 29192 on each of the party** (5.7 s, Lockon 311 over each, 6 yalms round each: 1231 to 1331 to the casters and healers, the tanks 672 to 718; nobody was caught by another's in Bob's run, two were in Connor's) |
| 39.6 | 14622 (1955, 1957): 29211 (4.7 s: 680 to 1389 to all eight) 6.8 s in; **it heals one of the two under a fifth of its health**: line 13786 and 29212 (2.7 s: 3369) on itself 0.4 s after it fell to 19.996 % in Connor's run, on 14625 in Boss Mod's, and not in Bob's, where it went from 20.05 % to nothing in 2.4 s (once each, the director's). 14625 (1973, 1975): 29213 (4.7 s, a third of a circle of 30 yalms, facing someone: no damage, **status 3080 for 12 s, 415 to 441 every 3 s**; it took Bob's Summoner from 1908 to 0) 6.9 s after it's shown and every 10.2 s; it never auto-attacks, but goes for its target as the others do |
| 62.9 | 14624 (1965, 1967): 29193 (2.7 s) 6.66 s after it's shown with talk 33809 (BNpcName 722, 7 s, nobody's), and **the towers** 1.1 s after it lands (below). 14626 (1978, 1980): 29214 (4.7 s on its target, Lockon 218, piercing: 2027 to a tank) 18.7 s after it's shown |
| 91.2 | The last falls: talk 33805 and the director's music 1 |
| 99.3 | **All seven are up**: SetMode `[1]`, SetTargetable 0 and each one's status list with 25760 of 25760 (0 since its fall); they walk to where they stood at the start (ActorMoves, speed 90) |
| 102.3 | (11.14 s after the last fell; 10.35 in Connor's, where everything before it was as here to 0.05 s and everything after it the same from it: 10.75 here. 3.1 s after the last fell both had ActorControl 81 `[0]` on all seven, sent here too.) Talk 33806 (BNpcName 11461) and music 179; 0.13 s later ActionTimeline 2508 on six and 2509 on 14624 (again 2.15 s after); 14626's line 1982 at 105.4 |
| 109.7 | The king, in the middle |

**They lie where they fall.** Each fallen moogle had Kill, SetMode `[2]` and its status list at 0, then Defeated and
SetTargetable 0 2.05 s later, and nothing more: no fade, no DeleteActor. Kawari faded and removed every NPC that fell,
so `director:lie_fallen(npc)` (`Instance::lies_fallen`, `actor::kill_actor`) leaves one lying, and
`director:raise_bnpc(npc)` (`actor::raise_npc`) gets it up as retail's were: whole, hating no one, SetMode `[1]`. Test
`an_npc_its_director_has_lie_where_it_falls_can_be_raised`.

**The towers** (29193): map effects 8, 9, 10 and 11 are the towers 10 yalms north, east, south and west of the middle
(which is which from who stood where: 10 went on, off and on as a healer stepped in, out and in of the south one), and
each landing's place is in its AoeEffect8 ((-10, 0), (0, 10), (10, 0), (0, -10).) As they come: 0 to 3 to timeline 1,
state 4, and 8 to 11 to timeline 2, state 1. **Each shows whether someone stands in it**: timeline 32, state 16 as
someone steps in, timeline 64, state 1 as the last steps out. 7.96 s after they come all four go (timeline 8, state 4)
and 0.09 s later a helper's 29194 lands from each on whoever stands in it (5 yalms: 164 to 294; all four were stood in,
by one or two). **They go with the one that called them**: in Connor's run 14624 fell 5.1 s after they came, and with
its Kill came 0 to 3 to timeline 2, state 4 and 8 to 11 to timeline 8, state 4, and no 29194 (`towersFall`). Here the party's bots go two to a tower by role (`party_positions`: tanks north, healers south, melee
east, ranged west), and a tower nobody stands in gets 29195 instead, on everyone, as Boss Mod has it (never seen:
1092, a guess).

**What the bots are told** (2026-12-05, Bob: "the bots aren't told to leave the puddle, dodge the tracking AoEs, or
move in and out of the rings ... do fix this"). The pool is a hazard from 29207's beginning until it's hidden
(`director:hazard(2002791, …, 8.0, 20.63)`): whoever is in it leaves, nobody's spot or dodge is in it, and walks go
round it. The two the comets follow are marked (Lockon 197) and each sent to the wall between two towers (`director:member_position`,
`COMET_BAITS`: 18.5 yalms out at 15 degrees, then off to 75 as the first comet is placed; 195 and 255 for the other),
so the three, a second apart, land behind it as it runs, the run 7.2 yalms or more from whoever stands in a tower's
outer half; back to their tower after the third lands (8 s before the towers land). At the third call the towers' spots
are their outer halves (`TOWER_SPOTS_KING`, 12.5 yalms out: in the tower, 2 yalms out of the first ring's reach,
which lands as the towers do); the second ring (10 to 20 yalms) lands 2 s later and is being cast over them
meanwhile, so the bots keep the tower until it lands and then go in (`dodge::authored_spot`'s `CUE_THEN_OUT`), as the
guide says ("stand outside the first central AoE until that inside AoE goes off and move into it"). The third ring
they're inside of already. Every tower gets a standing bot whatever the bots' roles (`dodge::cover_spots`: with no
melee among them nobody was sent east), and each of the comets' two takes the run beginning nearer it. All of it is from the guide's words and the areas; none is recorded on retail.

**Played on 2026-12-05** (Bob, a Duty Finder party of seven bots; his mark: "the meteor part of it doesn't go off
right ... the blue circle stays ... it's that multi-layer AOE I keep dying on"; his server's capture zone-1796484543,
two runs to the third call). Both runs the same: **no bot went to a tower** (the cue was taken by Duty Support's
members only: [Party bots](party-bots.md)), so each tower showed nobody in it (timeline 64, the blue ring; 32, someone
in it, is the red), the bots that had wandered into one stepped out of the rings' markers as the second was cast
(27.6 s after 29190 began), and all four landed empty 30.6 s in: four 29195 on everyone with the first ring (29201),
3721 to 0 and 4093 to 0. The rings themselves were right: the omens (111 `gl_sircle_2010bf`, 112
`gl_sircle_3020bf`) give the holes Kawari hits by, and the first caught Bob only where he stood, 6.6 and 9.4 yalms
from the middle, in his tower's inner half. Now the towers' cue is for every bot (`party_positions(…, true)`). The
comets: no marker was sent over the two (now Lockon 197, the sheet's `tracking_lockon01i`, a guess), and they came
2.5 s apart; Bob: "it should drop 3 AOE's delayed by a second that follow a player/bot dropping where they stood when
it was activated on them" (now a second apart, `COMET_EVERY`).

**The king**, one clock from his coming (`KING_CLOCK`; seconds from then in Bob's run, where he fell at 137.1;
Connor's, to 110.0, had every row to 0.05 s but those after the second call, 0.5 s later for his longer walk: **a
call's rows count from his cast's beginning, which is when he gets to his spot** at 4.5 yalms a second):

| When | What |
|---|---|
| 0.76 | Appear (ActorControl 36 `[1, 142]`) |
| 4.75 | Talk 33803; 29217 (5.7 s: 1984 to 2204 to all eight, the tanks 1261) |
| 5.77 | SetTargetable |
| 13.8 | Talk 33807; ActionTimeline 7737 on all seven, which hides them. His first auto-attack (872, every 3.0 s: 364 to 624 to a tank) at 17.8 |
| 22.9 | **The first call.** Talk 33800; he runs to (0, -8) and casts 29188 (3.7 s) at 24.7. **1.5 s after it lands** 14626 is put in the middle and 14623 5 yalms east of it (ActorSetPos; lines 13788 and 1963; 4561 0.05 s later). 14626: line 1981 and 29207 at 35.2 (4.7 s, 8 yalms round it: 1141 and 1789 to the one within 7.3 yalms), event object 2002791 there 0.8 s after it lands for 18.1 s (**the pool: status 3082 for 15 s, 457 to 501 every 3 s, to the two who were in it 3.2 and 3.9 s after it came**), the moogle hidden (7737) 2.1 s after its landing. 14623: 29191 at 46.3 and the helpers' 29192 on each as before, hidden at 58.4 |
| 37.9 | His 29203 (2.7 s); 1.17 s after it lands **a helper's 29204 on one of the party** (5.7 s, Lockon 93, 6 yalms round them: 2055 to 2139 to five, 1295 and 1351 to the tanks, 7 in it; shared among those in it) |
| 57.0 | His 29210 (4.7 s: 984 to 1362, the tanks 465 to 762) |
| 72.1 | **The second call.** Talk 33801; to (0, -12), 29189 at 73.0. 1.5 s after it lands 14620 at (10.39, 6), 14621 at (-10.39, 6), 14625 at (0, 0.1) |
| 83.1 | **Three rounds, 2.5 s apart**: his 29196 (line 13781; 8.7 s, 20 yalms round him: the two it caught stood 16.5 and 19.1 yalms away, the others 20.3 and more; 1721 and 2365 with 1789), 14621's 29197 at 85.65 (line 13783; the same round itself: 1193 and 3197) and 14620's at 88.15 (13782; it caught no one). Nowhere in the arena is out of all three at once: seven of the eight stood at the east edge until his landed, then ran to where he stood, 21 to 24 yalms from the last. **The order differs from run to run** (2026-12-08, Bob's captures 9e8505e7 and fbdfa5cc: his, 14620's, 14621's in one and 14620's, his, 14621's in the other, the three still 2.5 s apart and each of the two hidden 11.1 s after its cast began; the script had the first order every time): `theRounds` takes any of the six (`roundsOrder`). The bots no longer go by the king's: the south edge is out of his whenever it lands, so they stand at its west of the middle or its east, out of whichever of the two casts first until that lands and then out of the other's (`awayFromTheRounds`, `ROUND_SPOT_OUT_OF`; fbdfa5cc's party ran the same edge) |
| 97.2 | 14625's 29213 from the middle (line 13787 0.8 s before), facing someone |
| 101.3 | His 29205 (4.7 s) and, the same moment, **a helper's 29206 on the second he hates** (the other tank; Lockon 259, 6 yalms: 2673 and 2021 to the two tanks in Bob's run, 1984 to a tank and 4104 to a Viper in Connor's) |
| 111.5 | His 29210 |
| 126.6 | **The third call.** Talk 33802; to the middle, 29190 at 127.6. 1.5 s after it lands 14624 at (5, -8) and 14622 at (-5, -8) (line 13789). He fell 4.1 s later |
| (a guess from here: seconds from 29190's beginning) | 10.5 14624's 29193, the towers 4.1 s later for 16 s; 13.1 his 29198 (Lockon 197 over two of the party), the helpers' 29199 where they stand 4.1, 5.1 and 6.1 s later; 21.5 14622's 29200, the helpers' 29201, 29202 and 29619 from the middle 4.1, 6.1 and 8.1 s later; 36.0 his 29203 and the stack; 46.5 his 29208 at one of the party; 52.0 his 29209 on his target; 60.0 and 68.5 his 29210; then the first call again |
| his fall | The seven and the helpers taken away (the helpers let go first), the closing cutscene (scene 3 with cutscene 402 and `[1, 18, 0, 0]`), the coffer (Treasure 228), the duty complete |

**Not known, so guessed or left out** (the whole list is in `known-issues.md`): when anything after the third call's
two are brought comes and what it takes (what comes is the guide's and Boss Mod's, above); a moogle's second cast
where it fell before one (every 20 s here, the towers every 30 s: each timeline says so); 29195; the
second hit in three of his auto-attacks (effect 28 with 7, then 126 to 203); effect 16 with 1232 on a Samurai in
three landings (theirs, it seems); a wipe (everything as at the start, the first moogle 2 s after the duty begins again: retail's wasn't seen);
how the bots do with the spread (each in its own circle only if they stand apart). The damage is retail's to level 50
players in Bob's run (Connor's party was shielded for the king's: 29217 took 954 there for 2100), but the spread's,
the middle of both.

**Tests**: duty fixtures `66-a6893e03`, `66-af05916c` and (2026-12-08, Bob's third and fourth runs) `66-9e8505e7` and `66-fbdfa5cc`, each with the order its rounds came in (`picks`) (`questkit duty-sim`: 46, 43, 43 and 46 of retail's events: the talks, every ActionTimeline on
the seven, the music, the king's coming, the completion; its `wipe_restarts` says a wipe has no boss's stretch to play
again; it doesn't compare the casts, the helpers', the map effects or whose a line is, which is how the list above got by), `ThornmarchHardTest` (`test_questkit.py`: the first moogle, the waves and whom each goes for, the towers by who stands in them and going with
their caller, 14622's heal, the king's coming, a wipe; since 2026-12-04 whose each line is, all nineteen in the fight, the spread's time and name, the tanks' hit on his second, the pool hidden, the coffer; since 2026-12-05 the heal on either of its wave, the pool's poison and when, and what follows the third call in its order; then the comets' marker, their second apart and their two's run, the towers' cue for every bot), `an_npc_its_director_has_lie_where_it_falls_can_be_raised`, `a_cue_for_everyone_is_the_duty_finder_bots_too`,
`vulnerability_up_counts_up_and_each_is_a_fifth_more` and `a_director_hears_the_second_an_npc_hates` (`bundle_tests.rs`).

## The Whorleater (Hard)

ContentFinderCondition 72, territory 281, InstanceContent 20017 (director 0x80034E31), level 50, **a full party of
eight**. Lord of the Whorl (1361) sends the player there; its clear lets out in Limsa Lominsa (`set_duty_exit`.)
Built on 2026-12-09 from Bob's Chronofoil captures 1890bb0c (battle 2.1: three wipes, then a clear, 12.8 minutes),
2f153964 (1.1: a clear in 3.4 minutes) and a992d4c2 (0.1: a wipe, then a clear), seven pulls; `questkit chronofoil
--battle` and the visits' packets. Gone over three more times the same day (Bob: "go through 3 more times with the
data from the internet") against [the Console Games Wiki's page](https://ffxiv.consolegameswiki.com/wiki/The_Whorleater_(Hard)),
[Gamer Escape's](https://ffxiv.gamerescape.com/wiki/The_Whorleater_(Hard)),
[thonky.com's guide](https://thonky.com/final-fantasy-xiv/duties/the-whorleater-hard), The Scrub's guide (Bob's
transcript), and the game's Action, Status, Knockback, GimmickAccessor, BNpcName and EObj rows, read through the
ControlPanel's harness ([below](#what-the-second-look-changed-2026-12-09)). **Untested in game.** The script is
`content/cfc_72.lua`, the drop-in `territory_281.json`, the timelines `WhorleaterHard*_<base>.json`.

**Bob's first run, 2026-12-10** (server capture zone-1796928844, read through the harness; his mark "this fight is
well and thuroughly broken like nothing before"): nothing fought. The instance had no navmesh (`kawari-navimesh`
panicked on the barge's level, which has no list.pcb) and `npc_behavior` did nothing without one, so from the pull
Leviathan cast nothing and the bots stood where they'd walked; Bob's own spells were all that happened for 50 s. Fixed
for every duty ([Combat: a duty without a navmesh](combat.md)). `questkit duty-sim` runs the script and the bots in
Python, without the world server or its navmesh, so it couldn't show this: the run in game is the first test of the
fight on the server.

**Bob's second run, 2026-12-10** (server capture zone-1796938079 through the harness; Bob: "so many mistakes with the
bosses positioning, and how it moves"), compared packet by packet with the three retail runs (each NPC's ActorMoves,
facings, targets, actions, locks and controls, the director's events, all seven pulls):

| What | Kawari's | Retail's, and now |
|---|---|---|
| The head and tail moving | the head walked onto the barge after the bots (16 yalms, 23 turns in 40 s), turning to each target | never an ActorMove in seven pulls, only the director's ActorSetPos: `fixed`, reaching the whole barge (`attack_range` 50, 1853's and 1857's by the Action sheet; retail's hit up to 26.6 and 29.2 yalms off), every ActionEffect facing where he was put |
| Whom the head fought | 18 SetTargets in 40 s: two tank bots in stance took him from each other | two a pull: a tank bot leaves what another tank holds ([Party bots](party-bots.md#the-whorleater-hard-2026-12-09)) |
| His auto-attacks | every 3 s from 9 s in, lock 0.1 | 2.1 s after the pull, every 5.08, 2.54 after 2165, 11.0 after 1860, the last before each special 3.1 s ahead of it and none in 3.2 s after one (`auto_attack`, `autosBefore`); lock 2.1 |
| His specials' locks | 0.6 | 3.1 (1855, 1858, 1867, 1876), 5.1 (1860), 10.1 (1872), 0.6 (2165): every timeline of the fight has retail's locks now |
| The tail coming out | spawned 1.11 s after 2165 and shown at once (its Appear lost: the client didn't have it yet), 2164 3.3 s after 2165 | spawned 0.22 s after 2165, Appear 142 and targetable at 0.85, 2164 2.86 s after that (median), its first swing 2.63 after 2164 |
| The first dive | under 4.55 s after he went, up at 7.05 | 4.65 and 7.17 (4.63 to 4.68, 7.14 to 7.22) |
| The knock along the barge | 2.18 s after he was up, the first knocker | 2.27 (14 of 14), always the last of the four |
| The helpers | a different one each time, each named (417 and a name control before every cast), put as they cast | the last spawned for 1877 and the first 1859, the one before it for the second 1859, 1868, 1873 and 1861; put 0.09 s before (ActorSetPos facing 0), no 417 or name until he falls |
| The ultimate | the head's 2727 and 1873 0.93 s after the tail went, both parts put as the head was hidden, 1872 with 414 `[1]` | the head untargetable 1.02 s after the tail (the helper put then), 2727 and 1873's cast 0.09 s after; put 0.09 s after the head was hidden; 1872 0.09 s after 414 `[1]` |
| After the ultimate | music, weather and 5203 10.1 s after 1872; up at 12.8 | music and weather at 10.03, 5203 at 10.07, up at 12.70 (1860 12.79 to 12.80 after 1872 in six pulls), the tail 5.11 s after him |
| The wasted converter's dive | warps as the head went, 2695 gone 3.04 s after it came, appearing with a fade, targetable | no 1873; the command 0.31 s before the head went, the helper put 0.09 before; Appear `[0, 0]` at 0.76 with 1869, untargetable; let go 3.80 s after it came, both parts put 0.13 s after that |
| A gyre spume's fall | died at once; a hidden helper's Splash for it | its own 1871 as it fell, SetMode `[2, 2]` either side, its death 3.02 s after (`dying_action`, 28 of 28) |
| The gyre spumes coming | Appear 142 0.8 s after their spawn, 0.3 s after 5201 | no Appear (seen as they spawn, 28 of 28), 0.35 s after 5201 (median of seven) |
| The adds' yells | one of each wave | each wavespine half the time (14 of 28), the wavetooth always (four of four) |
| The wavetooth | walked to the tank, then cast | casts 2214 (range 25) from 18 to 22 yalms as it comes (`reaching_rotation`) |

The gyre spumes, the dive, the helpers, the knockers and the converter's actor are `fixed` too (none ever moved.)

Who's there, all brought out by the director: Leviathan's head (base 2663, layout 4600253, BNpcName 2550, 258511 HP)
at the north end (0, -19.6) from the start; his tail (2694, 4600281, 2551) from his first dive; fourteen helpers (2696,
4600362), four that knock the party along the barge (2765, 4619402, at (-1.21, -3.32) facing south) and the elemental
converter's actor (2948, 4634284, 2608), none of them seen; the adds: wavespine Sahagin (2692, 4600387, 2553, 6317 HP),
gyre spumes (2693, 4600453, 2554, 8129 HP), the wavetooth Sahagin (2691, 4600398, 2552, 6317 HP); and once, his dive
across the barge (2695, 4600405, 2550, 252867 HP.) The barge's event objects: the converter (2003498, layout 4600284,
at (-0.07, 18.83); GimmickAccessor 303, the Interactable kind: no prompt), its gauge (2003496), its barrier (2003497),
the barge (2003503), the puddles (2003504, none in the layout.)

**One health.** The head and tail are one health (`director:share_health`, [Combat](combat.md#one-health-for-two)):
whenever the captures saw both, their HP agreed (a tail sample at 66.4 s 184794 and the head's at 67.4 s 184317, and so
on), and they fell in the same instant. **What each turns back** ([Combat](combat.md#attacks-turned-back)): the head's
2165 (Veil of the Whorl, status 478: "reflecting damage dealt by ranged attacks") turns shots back, the tail's 2164
(Mantle of the Whorl, 477: "by magic attacks") spells; melee hits on either aren't.

**The pull** is talk 5200, 2.1 s before his first auto-attack, as someone of the party comes within 15 yalms of him
(11 to 17 in six pulls of seven) or he has someone. Then, on the director's clock:

| When | What (retail's, from the captures; the sheet's names and areas) |
|---|---|
| Below 90 % | His first dive: 54 `[0]` on the head, ActionTimeline 2703 0.09 s later; 4.65 s in 414 `[0]` and put at (-14.59, -13) facing east; 7.17 s up (414 `[1]`, targetable, the barge's 410 `[3]`), Body Slam (1860, a line of 30 by 10) 0.09 s after; the last knocker's 1938 on all 2.27 s after he's up (Knockback row 32: 25 yalms the way the knocker faces turned 180 degrees, north); 2165 5.2 s after 1860; the tail spawned at (14.6, -13) 0.22 s after that, Appear 142 at 0.85, 2164 2.86 s after it appeared (1.74 to 4.11) |
| His specials, from coming up | Dread Tide (1876) at 16.0 s (25.9 in 1.1), then Aqua Breath (1855, 10 yalms round him) 4.1 s on, Waterspout (1858) 7.2 after that, Dread Tide 13.4 after that (8.2 once the gyre spumes are out, five times of eight), sometimes Dread Tide 13.3 after Aqua Breath with no Waterspout. Each with the helpers' part at the same moment: Dread Tide's 1877 (2 yalms) on his target, the tank every time; Waterspout's two 1859 (4 yalms) **on the party's two healers** (all sixteen times; the guides' "on a random healer"); with Tidal Roar (1867) a helper's 1868 on everyone from (0, -19) when he's on the west side or (0, 19) on the east, and the barge's 410 `[5]` 0.09 s before. None has a cast bar; the helpers are put on their spots 0.09 s before. His auto-attacks fall round them: the last before each 3.1 s ahead of it, none in the 3.2 s after one |
| Below 80 % and 72 % | Two wavespine Sahagin each: at (±7, -18), then (14, 0) and (7, 18) (each yelling one of NpcYell 2104 to 2106 half the time, Appear 142 0.8 s after). The second pair came at 72.x % in six pulls and 73.x % in one (a known problem in duty-sim). Their Hydro Shot (1864, 2.5 s, 5 yalms) on a spot one of the party stands on leaves a puddle there ([below](#puddles)) |
| Below 60 % | Talk 5201, the four gyre spumes 0.35 s later at (±8, ±13), seen as they spawn. Each draws 7 off the converter's power with Aether Draw (1870) on the converter's actor, first 4.9 to 6.8 s after it came and every 5.1 to 7.0 s after (median 6.0; 88 draws by 28 spumes: the Console Games Wiki's "8 points every 4 seconds" isn't what retail did); Splash (1871, everyone) from each as it falls, its death 3.02 s after. The power is the director's variable 0 (100 at the start and after a wipe); 3 back every 3 s from 2.9 s after the first draw, up to 100, not while the barrier is up. The gauge (413 on 2003496): `[4, 2]` with the first draw, `[16, 8]` below 30, `[4, 512]` back at 30 |
| 3.08 s after the last spume falls | The converter can be used: 54 `[1]` on 2003498, log message 2247 (3.06 to 3.09 s after the last Splash, seven times) |
| The ultimate | In place of what would come after his last special, once the converter can be used: 4.2 to 4.3 s after Dread Tide (three times), 4.2 and 6.0 after Tidal Roar, 8.31 after Waterspout (twice): 1.1 to 5.2 s after it could be used. The tail untargetable, 2704; 1.02 s on the head untargetable and a helper put where one of the party stands, 0.09 s after 2727 and its Grand Fall (1873: 3.0 s, 8 yalms, Heavy); the tail hidden at 3.97 s, the head at 5.69 (both put at (14, 0) and (14.61, 13) 0.09 s after); at 8.29 s the head up and talk 5202, **Tidal Wave** (1872: 10320, lethal; 600 to 1390 under the barrier) 0.09 s after. 10.03 s after it music 204 and weather 24, talk 5203 at 10.07; 12.70 s after it up at the next spot, the tail 5.11 s after (2735), its first swing 6.13 s after that |
| The ultimate, the converter wasted | (Pull 2.1c: used 15 s before the ultimate, the barrier down 0.5 s after it began) No Grand Fall. The director's 0x40000007 `[0, 1]` 0.31 s before the head goes under, a helper put at (-7, -19.7) 0.09 s before; 0.18 s after it base 2695 spawned unseen there facing south, Appear `[0, 0]` and its Spinning Dive (1869, a line of 46 by 16) 0.76 s later, untargetable 0.04 s after, the helper's 1861 0.76 s after 1869 (1669 and 877, and Knockback row 58: 10 yalms straight away), 2695 let go 3.80 s after it came and both parts put 0.13 s after that, and Tidal Wave 3.96 s later than without it. 2.1e's, used 1.1 s before the ultimate began, held and had none. (The Console Games Wiki's "Spinning Dive ... heavy damage and knockback"; Gamer Escape's "being able to activate the converter doesn't mean you should") |
| The gyre spumes outlasting 35.7 s | (Pull 2.1c) Tidal Roar (4.1 s after Dread Tide), and a regular dive 5.22 s after it: both untargetable (2703, 2704), the tail hidden at 3.97 s and the head at 4.64, the head up at 7.32 s at the next spot and the tail at 12.45. The converter ready while he was under, the ultimate came 14.2 s after he was up |
| After the ultimate | Tidal Roar at 16.1 s and Aqua Breath 12.0 s after it (2.1a, d, e) or Aqua Breath at 18.3 to 20.4 s (0.1b, 1.1, 2.1c), then one every 8.2 s. With his first Aqua Breath the **wavetooth Sahagin** at (-7, 18) (all four pulls that had one: within a second of it, at 23 to 41 % health; "at 25 %" until duty-sim said otherwise). Its Ruin (2214) every 3.1 s and Darkness (1875, a cone of 6); its Dreadstorm (1865, 3.0 s, 6 yalms on a spot one of the party stands on) was never seen: here from 26 s, every 30 ([below](#puddles)) |
| The end | Both parts fall together: talk 5204, the helpers let go (417 with no one), closing scene 525 (`[1, 18, 0, 0]`, flags 0x8502403), the duty complete |

Where he comes up, in turn: (-14.59, -13) with the tail at (14.6, -13); (14.60, -13) with the tail at (-14.42, -13);
(-14.57, 13) with the tail at (14.61, 13), knocked south with 1937 (row 31) instead of 1938 (each seen; the fourth, if
there is one, not.)

### Puddles

A wavespine Sahagin's Hydro Shot leaves a puddle where it lands: event object 2003504 (SpawnObject flags 5, its args
0x00500003 counting up by 0x10000 with each puddle of a pull, owned by the director), 4.06 to 4.24 s after the cast
began, there 32.9 s (twelve in 2.1). Whoever steps in gets Dropsy (the Console Games Wiki's "anyone who touches the
puddle gets Dropsy"); nobody did in the three runs, so which of the Status sheet's three Dropsies, how long and how much
are guesses (272, the one Esuna takes; 15 s; 150 every 3 s.) A wavetooth's Dreadstorm leaves one that gives Hysteria
(296: "unable to act on your own free will") for 10 s, again each time someone steps back in (Gamer Escape); its own
object isn't known, so 2003504's stands in. The bots keep out of both from the cast on (`hazard`, the sheet's 5 and 6
yalms.)

**The converter.** Its GimmickAccessor (303: the sheet's kind 1, Interactable) starts no scene: the event action 15
(1.96 s) at once, then 54 `[0]` on it, the gauge `[16, 8]`, the barrier (413 `[4, 8]` on 2003497), EventFinish, and the
power to 0. The barrier is down (`[1, 2]`) 15.0 s later (five times.) Used with 30 or more power, Tidal Wave while it's
up is a tenth (`director:scale_action`); used too soon it does nothing but bring the dive above. Another player's bar is
shown to the party as it goes (the server sends an event action's start and end to everyone near since 2026-12-09; it
sent them to the one using it alone.)

**The bots** ([Party bots](party-bots.md#the-whorleater-hard-2026-12-09)): they keep off the part that turns their
attacks back, go for each add as it comes (`focus_bnpc`), keep out of Grand Fall, the puddles and the dive's path
(`hazard`), are knocked along the barge as players are (Knockback direction 1, [Combat](combat.md#knockbacks-on-npcs-serveractionrs)),
Esuna Heavy, Paralysis and Dropsy off the party, and one of them goes to the converter when it can be used and uses it
as the ultimate begins (1.0 s in, once there's 30 power; at 5.5 s whatever there is) unless a player has; a player at it
lets the bot go.

**A wipe** (2.1's three, 0.1's one): everything as at the start; Leviathan back 3.5 s after the wipe (3.3 to 3.7 s),
music 203 and weather 23 again if the ultimate had changed them (3.2 s after the wipe), talk 5200 at the next pull.

### What the second look changed (2026-12-09)

| What | It was | Now |
|---|---|---|
| Base 2692 | "Wave Spume" | the **wavespine Sahagin** (BNpcName 2553); the gyre spume is 2554 |
| Waterspout's two (1859) | on two of the party at random | on the party's **two healers**, as all sixteen were (`info[…].class_job`, new) |
| Grand Fall (1873) | a random spot, 8 yalms a guess, 2.7 s | where one of the party stands (the guides), 8 yalms and 3.0 s by the sheet |
| A gyre spume's fall | nothing | its Splash (1871) on everyone, as retail's 28 |
| The converter ready | at the last spume's fall | 3.08 s after it (3.06 to 3.09, seven times) |
| The draws | 5.0 s, then every 5.8 | 4.9 to 6.8, then 5.1 to 7.0 at random (88 draws) |
| Hydro Shot (1864) | a hit on a target | on a spot, with its puddle and Dropsy ([above](#puddles)) |
| Dreadstorm (1865) | not there | the wavetooth's from 26 s, its puddle and Hysteria |
| Spinning Dive (1869, 1861, base 2695) | a known problem | built, when the converter was wasted |
| The knock along the barge | thrown straight away from the knocker (the bots), wrongly | the way it faces, turned by the row's DirectionArg (`knocked_along`) |
| The converter's GimmickAccessor | its kind not known (a prompt feared) | Interactable: no prompt, as retail |
| The rotation, ready too late for the slot | stopped till the next ultimate | goes on to the next special |
| Healer bots | no Esuna | Esuna on whoever has something it takes off |

**Tests**: duty fixtures `72-1890bb0c`, `72-2f153964` and `72-a992d4c2` (`questkit duty-sim`: 83, 21 and 36 of
retail's events, each with how he began after the ultimate (`picks`: `firstAfterUltimate`); five known problems, in
[Known issues](known-issues.md#the-whorleater-hard-2026-12-09-unplayed)), `WhorleaterHardTest` (`test_questkit.py`:
the gyre spumes' draws and the gauge, their Splash and the converter 3.08 s after, a bot at the converter as the
ultimate begins and the barrier holding Tidal Wave off, a player's use letting the bot go, the converter wasted and the
dive, used just before and holding, Hydro Shot's puddle and its Dropsy, Waterspout on the healers, a wipe),
`leviathans_parts_turn_the_wrong_attacks_back`, `leviathans_head_and_tail_share_their_health` and
`the_barge_knocks_everyone_the_way_its_knocker_faces`, `leviathan_stays_put_and_swings_on_retails_clock`,
`leviathans_actions_and_director_set_his_next_swing`, `a_gyre_spume_bursts_as_it_falls_and_dies_after`,
`an_enemy_casts_what_reaches_from_where_it_stands`, `an_npc_can_appear_without_a_fade_and_stay_untargetable`,
`a_tank_bot_leaves_another_tanks_enemy_to_them` (`bundle_tests.rs`), `bots_keep_off_a_part_that_turns_their_attacks_back`
(`party_bot.rs`.)

### Bob's runs of 2026-12-11: the build before

Bob: "even after the latest update the boss moves into the arena and around it", and "boss just turned his body
cliping into the terrain" (marks in `zone-1797021353-ClientId2` and `zone-1797020172-ClientId6`). `npc-audit 281 --run`
on the first gave 46 findings, every one of them what `1a75e63` had changed: the head moved and turned, 1853's lock
was 0.1 and 1860's, 1876's and 1855's 0.6 (the defaults), the helpers took the head's name before each 1877
(ActorControl 417, 98 [2550], 417) and the first two of them took turns (`cfc_72.lua` stopped both in `1a75e63`), the
tail never showed. The server was running `0f066cb0e`: the ControlPanel's install of `c1776d858` had failed to build
its image and gone on (ControlPanel, "An install whose image wasn't built"). Before a run is read, the harness's
`server.runs_active_build` (ControlPanel 2.38.1) says whether it is of the build `build` names
([Building a duty from captures](duty-procedure.md)).

### Bob's run of 2026-12-12

The first run of `1a75e63` to `9249800` (the harness: `runs_active_build` true, server capture `zone-1797067401`).
Bob: "better, though I sent marks that show its timeline abilities aren't all established past their visual
representation, and there's a wipe/reset that is wholly unjustified". Read with `npc-audit 281 --run`, then each
action's packets against retail's: whom it landed on, and with what.

| Bob saw | What the capture says | Built |
|---|---|---|
| "the action effect to slam on the barge doesn't move anyone like it does in retail" | The barge's knock, 2.27 s after he's up (the last of BNpcBase 2765: 1938 at the north end, 1937 at the south), is on retail an AoeEffect8 on all eight of the party, each a Knockback (row 32 or 31) and nothing else: 111 of 112 in 14 uses, as far as 25.2 yalms from the knocker. Kawari's was an ActionEffect1 naming the knocker itself, both times: the Action row has no area, so it was single-target, and an area with no damage in it landed on no one anyway | `action_areas.json`'s `circles` (a circle round its user where the row has none: 1937 and 1938, 60 yalms, everyone aboard), read in `get_action_info`; a Knockback is a hostile effect (`is_hostile_effect`), so an area that only throws lands |
| (not marked) | The head swung (1853) once in 140 s and the tail (1857) twice; retail's 107 and 126 times in seven pulls. `fixed` (2026-12-10) took them out of the behaviour pass that notes where each NPC's target stands, so nothing was in their reach; the three swings were on the one bot a Wavespine Sahagin was after too, which noted that bot's place for them | `npc_behavior::target_place`: one that stays put has its target's place noted all the same (as a party bot that walks itself has, since 2026-11-10) |
| "unexpected wipe despite no trigger justifying it" | Bob's own character fell: 1860 landed on him for 1371 at 941 HP as Leviathan came up after the Tidal Wave (HP 0 and his mode set to dead with the hit, the Death control 2.0 s after as on retail, everyone sent back 4.8 s after; retail 5.3). He was the one player, so the wipe was the rule's. Why he was at 941 of 3721: the healer's last heal was 19.7 s before. With the head and the tail both untargetable (164.5 to 185.6 s) nothing was "fighting the party" and the bots stood as after a fight, through Grand Fall (1221 on him) and the Tidal Wave (813 under the barrier) | `party_bot::heals_between`: while something alive still has one of the party on its enmity list a healer heals as in the fight, though nothing can be hit |
| (not marked) | 1860 caught all eight, then seven (764 to 2080 each); retail's none in six uses of 14 and five at most. The area is right (the sheet's line of 30 by 10 from him: retail's hits were all within 5.3 yalms of it, as far as 24.4 along, and no one 6.5 or more off was hit): the bots stood in it | `cfc_72.lua`: from his being put at his next spot (2.5 s before he's up) till 1860 has landed, that end of the barge is ground the bots keep out of (`director:hazard`, five circles of 7 yalms along the line) |

Not wrong, though the audit names them: 1867 and 1868, the Wavespines' 1864, 1861 and the south knock weren't reached
(retail's first 1867 came 94 to 173 s after the pull, or not before the ultimate at all; this run's ultimate came at
125 s, retail's at 100 to 133); the death controls need his death.

What let these through, and what holds a run to them now: `--run` compared each action's lock, aim and cast bar, not
**how many it landed on**, and swings only by the gaps between them, so one swing in 140 s said nothing. The facts
keep each use's count of targets now (`landed`) and a run is held to retail's least and most, and to about as many
swings beside its other actions as retail's had. On this run that gives "1860 landed on 7 to 8; retail's on 0 to 5",
"1938 landed on 0; retail's on 8", and "swung (1853) 1 times beside 15 other actions; retail's 125 beside 118".
The tests of 2026-12-10 checked the timelines' fields (`fixed`, the clock), never that a fixed NPC swings.

## The Striking Tree (Hard)

ContentFinderCondition 77, territory 374, InstanceContent 20022 (director 0x80034E36), level 50, **a full party of
eight**. Levin an Impression (3885) sends the player there; its clear lets out in the East Shroud (`set_duty_exit`.)
Built on 2026-12-15 from **three retail runs, four pulls**, all Bob's Chronofoil captures of that day:

| Capture | Visit | Pulls |
|---|---|---|
| a36714ff | 0.3 | a wipe after 196 s (his judgment), then a clear in 273 s |
| 13db7328 | 0.2 | a clear in 200 s |
| c121cda7 | 0.1 | a clear in 201 s (he fell mid-cast) |

Read with `questkit chronofoil --battle`, the ledger, `npc-audit 374` and the visits' packets, with the game's
Action, Status, EObj, BNpcBase and InstanceContent rows through the ControlPanel's harness for what each action and
status is. **Connor has no run of it**: his `CaptureState.json` lists twelve captures, all twelve are in the zip (the
two unfinished ones, 137de9a1 and 707068e6, read too: 64 runs of duty 1095 and a few field zones), and the last,
af05916c, ends in the East Shroud at 04:46 UTC on 2026-11-09 with this quest at sequence 5. Bob's 61a9a4f3 is the
**Extreme** (duty 78, alone at level 87): other actions, not this duty's rules (its seventeen 2283 brought no 2614.)
**Untested in game.** The script is `content/cfc_77.lua`, on the dungeon framework; drop-in `territory_374.json`;
timelines `StrikingTreeHardRamuh_2987`, `StrikingTreeHardHelper_2988`, `StrikingTreeHardArbiter_2989`; action
scripts `actions/022/StrikingTree*`, `024/StrikingTreeRamuh_02446`, `026/StrikingTreeHelper_02614`.

**Who's there.** Ramuh (BNpcBase 2987, 439482 HP) at the middle (0, 75.08, 0), where he stays: his attack (2446) and
2274 reach 100 yalms by the Action sheet, and he only turns. Twelve helpers (2988) under his name at
(4.95, 75.0, 3.83), never seen, never moving (`fixed`; 48 lives). The Grey Arbiters (2989, 21669 HP). Players come in
at (-0.79, 74.7, 16.62) facing -3.1416 (`entrance_facing.json`); the entrance circle is EObj 2000182,
layout 4712006 (`entrance_circles.json`.)

**His rounds** are his timeline's, by his health; the director begins each (`restart_timeline`) once his health is
there *and he's free of his cast and its lock*. Every round's first action came 3.12 to 3.18 s after its start (17
round starts), and every wait is accounted for by what he was casting:

| Round's start | His health crossed | It began | He was |
|---|---|---|---|
| 85 %, a36714ff's wipe | 30.69 s | 30.69 | free |
| 85 %, a36714ff's clear | 33.25 | 37.06 | casting 2275 (to 35.03, its lock to 37.13) |
| 85 %, 13db7328 | 21.75 | 21.74 | free |
| 85 %, c121cda7 | 23.95 | 29.81 | casting 2276 (begun 23.77) |
| 60 %, a36714ff's wipe | 86.67 | 89.39 | casting 2280 |
| 60 %, 13db7328 | 60.98 | 62.90 | in 2274's lock |
| 30 %, 13db7328 | 153.22 | 157.19 | casting 2276 |
| 30 %, c121cda7 | 145.44 | 146.55 | in 2275's lock |

(The others began as his health crossed.) The rounds, seconds from each one's start; the four pulls agree to 0.15 s
on every entry more than one of them reached:

| Round | Begins | What he does |
|---|---|---|
| 1 | the pull (talk 6200) | 2276 at 3.2, 2275 at 11.35, 2274 at 18.57, every 20.6 s (2276 again at 23.73 to 23.79, three pulls; 2275 at 32.05, one; no pull stayed above 85 % longer) |
| 2 | below 85 % | 2274 3.17, 2280 7.33, 2276 12.5, 2275 18.7, 2274 24.9, 2276 33.05, 2274 39.2, 2275 41.35, every 46.33 s (the round's second 2274 and 2280, one pull) |
| 3 | below 60 % (talk 6201, three arbiters) | 2280 3.17, 2276 8.35, 2274 14.5, 2274 32.67, 2280 39.82, 2276 45.0, 2274 51.15, every 62.2 s (one pull's second round) |
| judgment | the last arbiter fallen (talk 6205) | 2279 0.09 s after the talk (all four), which waits for his lock; then nothing of his own |
| 4 | 10.01 to 10.05 s after the judgment landed (talk 6202; three) | 2276 3.17, 2281 10.37, 2274 13.54, 2280 16.71, 2276 21.9, 2275 28.05, 2274 34.25, 2275 38.4, 2274 44.6, every 49.63 s |
| 5 | below 30 % (talk 6203, one arbiter) | round 4 from its start (three; 2276 again at 52.79 and 52.85) |

His auto-attack is 2446, a circle of 5 yalms on his target (the sheet's), every 3.04 s.

**What each does** (the sheet's shapes; amounts are what a damage dealer or healer took, median, in the timelines'
`recorded_amounts`; the three captures' medians are within 6 % of each other):

* **2274**, no cast: his target and everyone within 5 yalms of them, 3650 (tanks 2148).
* **2275**, 3.0 s cast: everyone within 3 yalms of him, 2059.
* **2276**, 4.0 s cast, no effect of its own: as it begins three helpers cast **2278** on three of the party (a circle
  of 5 yalms round each, Lockon 21 over them, 978) and two cast **2277** on the ground (5 yalms, omen 50, 975) at two
  of 28 spots on three rings round the middle (7 yalms out at each quarter turn, 13 at each eighth from 22.5 degrees,
  17 at each sixteenth: every spot of 71 casts lies on those). Three and two in 36 of 37 volleys; one had a single
  2277. The same five of the twelve helpers through a fight.
* **The orbs.** 0.37 s after each 2277 lands, an orb where it landed (EObj 2004106, SpawnObject flags 5, args
  0x00500003 with the lowest free number in its third byte, as the Whorleater's puddles). It lies there (one lay 162
  s) until someone comes within reach (2.0 yalms here): hidden (ActorControl 106 `[7]`), gone 3.25 s after, and
  Electroconductivity (512) on them for 10 s, param 1. A second within the 10 s makes it 2 for another 10 (both go
  together.) A third takes 512 off and gives **Surge Protection** (517) for 55 s (54.96 to 54.97; eight times.) An
  orb taken *under* Surge Protection gives **Static Condensation** (513, param 1) instead (once: ActorControl 20
  `[513, 1]`, which names no time, and its bearer fell 5.6 s after. The script gives it Surge Protection's 55 s, the
  guide below having both last "a full minute".)
* **Surge Protection lessens nothing of his.** Under it his 2274, 2275, 2278, 2279, 2282 and 2446 did what they did
  to everyone else (some 40 hits on five bearers in the two later captures), and 2280 gave its Terror (twice). All it was seen to do is end
  Causality.
* **2280**, 3.0 s cast with Lockon 1 over one of the party (not his target; tanks and healers too): **Terror** (66)
  for 40 s, which keeps them from moving or acting. It ended early 15 times of 20 (four ran their 40 s, one went with his fall), each time as his 2274 or a
  helper's 2277 or 2278 landed on its bearer (0.3 and 0.9 s after those actions' effects; most 6.47 s after the
  2280, by the storm that follows it in every round); an arbiter's 2282 on one ended nothing.
* **The three arbiters** at 60 % (0.27 to 0.45 s after his talk), seen and targetable as they spawn, standing where
  they came: on one of two sets of spots, (15.48, 9.03), (0.76, -16.38), (-13.94, 8.98) in three pulls and
  (14.12, 7.82), (-0.57, -17.62), (-15.29, 7.75) in one. Each: 2282 (3.0 s cast, a line 48 yalms by 4 the way it
  faces one of the party, 741) 5.4 s after it came, **2283** on Ramuh (3.0 s, no effect) 5.3 s after that began,
  2282 again 6.4 s after, and so on.
* **The one arbiter at 30 %** (0.14 to 0.44 s after his talk) stood on the second set's western or southern spot or
  at (-14.86, 9.14), once each, and cast **2282 only**: 5.3 s after it came and every 12.25 s (ten casts, no 2283.)
  It was still standing as he fell in two of three, and went with his helpers.
* **Half his health.** With an arbiter standing he was invulnerable from just under 50 % (status 775 on him and all
  twelve helpers at 49.86 and 49.80 %), until 2.84 and 2.85 s after his judgment landed. In the two pulls where the
  arbiters fell before he reached 50 % there was no 775.
* **2279**, his judgment, 3.0 s cast, 50 yalms round him, and **what makes it what it is**: his eleventh helper's
  **2614** on him (no cast, no effect in its packets), which came 3.13 to 3.17 s after the ninth 2283 landed on him
  and after the thirteenth (three of three):

  | Pull | 2283 landed | 2614 | He invulnerable | Most by one arbiter | Judgment (tanks) |
  |---|---|---|---|---|---|
  | c121cda7 | 5 | none | no | 2 | 926 to 1013 (557, 602) |
  | 13db7328 | 8 | none | from 49.80 % | 4 | 966 to 1054 (509, 574) |
  | a36714ff, the clear | 9 | one | no | 4 | 1518 to 1719 (976, 1043) |
  | a36714ff, the wipe | 15 | two | from 49.86 % | 7 | 31449 to 33573 (17385, 21046) |

  Not his being invulnerable (13db7328), nor the most one arbiter landed (four, twice, 997 and 1616): the 2614s. The
  script counts the 2283 that land, has the helper use 2614 3.15 s after the ninth and the thirteenth, and scales
  the judgment by how many came (`judgmentScale`: 997, 1.62 times, 32.85 times). It was built twice wrong before the
  third capture: by his invulnerability (`589ffa5`), then by the most one arbiter landed (`e009fdd`).
* **2281**, 2.0 s cast, names two of the party with no effect; 0.04 s after, **Causality** (514, no timer) on both and
  a line from the first to the second (ActorControl 35 `[0, 21, the second, 15]` from the first). Each action either
  uses, auto-attacks too, costs them 600 (ActorControl 1541 `[514, 600, 0xE0000000, 0xFFFFFFFF]` from them in the
  action's instant, 120 of them): **where the action begins**, a cast's with its ActorCast and not as it lands (69
  of 69 casts; the capturing healer's Stone casts stopped with 538 a moment later had each cost the 600 already), an
  instant's with its use (`action::toll_as_an_action_begins`, `toll_as_an_action_lands`). It ended for both the moment one of the two had Surge Protection (ActorControl 47
  from the first, both statuses off: six of seven pairs, 7 to 24 s after); one of the two fallen, 47 and another of
  the party has the status and the line in their place (three times). The seventh pair fell with him.
* **His fall:** talk 6204 in the same instant; 0.05 s after, his helpers let go (417 with no one) and gone, the orbs
  still lying hidden, a tied pair's Causality and line and anyone's Terror off, the arbiter of 30 % gone with the
  helpers; the closing scene 562 (params 1, 18, 0, 0; flags 0x8502403), the duty complete. Fallen mid-storm
  (c121cda7), his cast and his five helpers' were cut with ActorControl 15 `[541, 1, the action, 1]`.
* **A wipe** (one): the orbs hidden and gone, his helpers let go, he and they gone and back 0.4 s later.

**Bob's first run** (2026-12-22, server capture zone-1797928220, build `d4f07d2`; four pulls of 88, 367, 253 and
288 s, none a clear, the last three ending with Ramuh at 1 %, 1 % and 13 %): "it always results in me
spending too much mana to keep them alive as a healer, and dying due to not being able to heal myself enough";
his marks, "I've had to use too much MP during this fight, why?" and "that's what cuts off my healing resulting in
my death, the secondary healer doesn't seem to be pulling their weight". Read with `npc-audit 374 --run`, the
ledger of his run beside the three retail captures', and the orbs' packets:

| | Retail (four pulls) | Bob's run (four pulls) |
|---|---|---|
| The party's damage taken a second | 547 to 656 (the wipe's judgment apart) | 523 to 754 |
| 2446 (his attack, 5 yalms round his target) landed on | 0.9 to 1.3 a swing | 1.4 to 2.1 |
| 2274 (the same round) landed on | 1.1 to 1.2 | 1.2 to 1.9 |
| His target's distance from his middle | 4.6, 5.7, 7.6 (medians; never under 4.3) | 3.8 (a quarter of the swings 2.5 or less) |
| The second tank caught by 2446 | 5 and 6 times in 43 and 44 swings | 63 times in 162 |
| Orbs lying untaken at each 2281 | 3 to 9 (seven casts) | 4 at the first, 2 or fewer at the eleven after |
| Causality on its bearer for | 4 to 24 s (14 bearers) | 4.5 to 189 s (19 bearers; 30 s and more for 13) |
| Surge Protection gained | 2 to 4 a capture | twice in four pulls |
| The party's damage to him a second | 2323 and 2456 (the two quick clears) | 1337 to 2017 |

His own heals were retail's (Medica II 402 a member in his own capture a36714ff and here; the same character),
the bot healer's Benefic II too (2207 to retail's 2165), and it healed whoever stood lowest, him 20 times of 141.
What was wrong:

* **No pair was ever freed.** A storm leaves two orbs; a pair's runner took both as they came, had
  Electroconductivity 2 for ten seconds with no third to take, and lost it; the next storm (19 to 31 s later) the
  same. The orbs of the rounds before, which retail's party leaves lying for this, the bots had taken as they
  crossed them. Every 49.6 s another pair was tied: by 354 s into the second pull all eight of the party were, and
  a tied bot uses no action (`modifiers::holds_actions`), so nobody fought or healed but Bob, at 600 of his
  3788 health an action, Ramuh at 1 %. That is the healer "not pulling their weight", and where his MP went.
  Now (`cfc_77.lua`): each orb is ground the party's members keep off and walk round as it lands
  (`director:hazard`, key `ORB_HAZARD` + its number, `ORB_KEEP_OFF`), a pair's runner sets off only with the orbs
  it still needs lying (three, or fewer while its Electroconductivity lasts: `toTheNearestOrb`), each pair's
  runner has its own (`claimed`, the longest tied first), the one it's sent for stops being ground to keep off
  for as long, and a bot still under Surge Protection isn't the runner if the other can be (`surgedStill`: its
  orbs would be Static Condensation).
* **The tanks stood in him and on each other.** The tank's spot was 2.5 yalms from its target's middle whatever its
  size (`TANK_SPOT`, measured on dungeon enemies), and a second tank took the same spot. Now a tank stands no
  nearer than a yalm off its target's edge (`party_bot::tank_spot_beyond`: 5.0 from Ramuh's middle), and a tank
  whose target another tank holds takes a boss-fight spot off the front's side (`BOSS_ANGLES_OFF_TANK`, 75 degrees
  round, 2 yalms off the edge: 6.7 yalms from the first tank; [Party bots](party-bots.md)).

Tests: `StrikingTreeHardTest.test_a_runner_waits_for_three_orbs_and_the_rest_keep_off_them`,
`test_two_pairs_runners_dont_go_for_the_same_orbs`; `a_boss_s_tanks_stand_outside_it_and_apart`.

**What the server needed that it hadn't** (reusable, [Quest Battles](quest-battles.md)): `director:action_toll` (a
status whose bearer pays with each action, `Instance::action_tolls`, `action::pay_action_tolls`) and
`director:hit_ends` (a status a hit of named actions ends, `Instance::hit_ends`, as being hit ends Sleep). Terror is
one of `modifiers::INCAPACITATED`, and a party bot or party NPC under Causality uses no action
(`modifiers::holds_actions`: the capturing player's own under it felled them three times). And **which
CancelCast a dying caster sends**: the server always sent `[540, ...]`; retail sends 540 for some NPCs and 541 for
others (84 and 46 of the 135 bases that died casting in every duty's facts; five sent both, so it's by the action,
and what decides isn't known). `resources/data/cast_cut_codes.json` lists the bases that sent 541 only, this duty's
three among them (`actor::cast_cut_at_death`.)

**The Scrub's guide** (Bob, 2026-12-15: the transcript of <https://www.youtube.com/watch?v=esQRAwLsUoU>, "consider
it for any missing segments") against the four pulls. It names no mechanic the captures lack. Where the two agree:
his attack and 2274 land round the tank (radius 5 on his target), 2275 round him, the storm's circles on the party
and on the ground and the orbs the latter leave, three orbs within 10 s of each other for Surge Protection and one
more for Static Condensation, Terror from the crosshairs ended by a circle's hit, three arbiters below 60 %, his
invulnerability below 50 % with them standing, Increased Sentence building his judgment into a wipe, the tied pair
after it, freed by one's third orb, the line passing on at a fall, one more arbiter late, the rounds repeating.
What it changed here: Static Condensation's time (above), and a second look at when Causality's 600 comes (a
cast's start: the server took it as the cast landed.) Where they differ, the captures stand:

| The guide | The captures |
|---|---|
| Surge Protection "will greatly reduce damage of Ramuh's electric abilities, like the tankbuster" | Nothing of his was less on a bearer (some 40 hits on five; 2274 on a tank under it 1949 to 2217, tanks' median 2067.) It ends Causality. |
| Either debuff "lasts for a full minute" | Surge Protection 54.96 to 54.97 s (eight times); Static Condensation not timed. |
| The arbiters' lines go "between themselves" | 2282 goes at one of the party: 53 of 59 casts faced a member to 0.00 rad. |
| Increased Sentence "will shorten the time that Ramuh goes for his Ultimate"; the arbiters alive then, a wipe | His judgment came as the last arbiter fell in all four pulls (the wipe's too: its last fell to the party at 254.2 s, after the thirteenth 2283, and the judgment was 32752.) One he begins himself with arbiters standing was never seen; here he waits for the last to fall ([Known issues](known-issues.md)). |
| The tether "is a DoT tick" | 600 with each action its bearers begin, none between (120.) Standing idle costs nothing. |
| One more arbiter "at about 20%" | Below 30 % (29.89 % the highest it came at; later when he was mid-cast.) |

"Do not stand with the tank": the party's bots don't. In a boss fight each holds a spot 70 to 160 degrees round him
from where he faces (`BOSS_ANGLES_*`, `party_bot.rs`), and a tank bot stands across him from the party
(`Placement::opposite`): with his 4 yalm hitbox, more than the 5 yalms of 2446 and 2274 from whoever he fights.

**The party's bots.** They leave the circles being cast as ever. The arbiters are theirs first (`focus_bnpc`). A bot
marked for 2278 is sent beside whoever has Terror, so the hit ends it (as retail's parties did it: 15 of 20.) A bot
of a tied pair uses no action, and **one** of the pair walks from orb to orb until its third (`orbRunner`: the
same one throughout, the bot when the other is a player, and of two bots not the tank, which stays where it holds
him; until 2026-12-15 both went for the same orbs and could each end short of three. The guide: "one person of the
two".)

The guide's directions, and who carries each out for the bots:

| The guide | The bots |
|---|---|
| Don't stand with the tank | Their boss-fight spots (above); a tied tank doesn't run through the party. |
| Out of Thunderspark's circle, and the ground circles | They leave circles being cast (`dodge.rs`, `cast_aims.json`). |
| Bring a party member's circle to whoever has Terror | A bot marked for 2278 goes beside them (`freeTheFrightened`). A marked *player* has to do it themselves. |
| Kill the three arbiters before the judgment | The arbiters are their first targets (`focus_bnpc`). |
| One of a tied pair takes three orbs | `orbRunner`. |
| The last arbiter: kill it or ignore it | They kill it (`focus_bnpc`). |
| A tank may take three orbs for Surge Protection | Not done: it lessened nothing in the captures. |

Not steered: a bot that isn't tied takes an orb it walks over like anyone (retail's orbs go to whoever comes
within reach), which can leave a pair short of orbs until the next storm.

**Checked:** `questkit duty-sim 77` (the three runs: 17, 11 and 11 events, the waits for his casts among them, and a
wipe rehearsed in each clear); `StrikingTreeHardTest` (13: the storm's five helpers and its orbs, the orbs' three and
the fourth under Surge Protection, Causality's cost, end and passing on, the arbiters' spots, the last one's casts,
the judgment with none, one and two 2614, his invulnerability, his fall, the wipe);
`causality_costs_an_action_and_his_lightning_ends_terror` (a cast pays at its start, once) and
`a_caster_dying_cuts_its_cast_with_retails_number_for_it` (`bundle_tests.rs`); `npc-audit 374 --script cfc_77.lua`:
nothing.

## The Akh Afah Amphitheatre (Hard)

ContentFinderCondition 79, territory 377, InstanceContent 20024 (director 0x80034E38), level 50, **a full party of
eight**. Built on 2026-12-24 from one retail run and rebuilt the same night from **three, one pull each, all clears**
(Bob's Chronofoil captures d47efb6a, 159 s, a Paladin; 0053823a, 136 s, a White Mage; 6064cd09, 158 s, a Summoner), with The
Scrub's guide of the trial (Bob's transcript, 2026-12-24) for what they didn't show. Read with `questkit chronofoil
--battle`, the ledgers, `npc-audit 377` and the visits' packets, the game's sheets through the ControlPanel's harness.
Bob's first run was on 2026-12-25 (below). The script is `content/cfc_79.lua`, on the dungeon framework; drop-in `territory_377.json`; timelines
`AkhAfahHard*`; action scripts `actions/024/AkhAfah*`, `030/AkhAfahHelper_03094`, `031/AkhAfahShiva_03199`. Quest 84
unlocks it and needs it cleared ([Quests](quests.md)).

**Who's there.** Shiva (BNpcBase 3100, 305372 HP) at (0.15, -8.82). Nobody sees the rest: nine helpers (3105), which cast
the circles, eight (3106), of which the last four cast the staff's marks and the eighth 3094, and eight (3107) that did
nothing. Her four soldiers of ice (3104, 13411 HP) come from the corners, each out of its own crystal. Players come in
at the south facing north; the entrance circle is EObj 2000182, layout 4738602 (`entrance_circles.json`.)

**Her health moves her on**, not a clock. She asks at each move she'd make next:

| Part | Till | Seen (her health as she went on, or didn't) |
|---|---|---|
| auto-attacks, 3.13 s apart | 95 % | 95.4, 95.5 and 96.4: one more; 91.7 to 93.4: the first weapon |
| the first weapon | 85 % (a guess) | 82.6, 76.3, 81.4: ended at the first chance |
| five circles, then auto-attacks | 75 % | 76.3 falling to 74.4: **no circles**; 75.5: one more auto-attack; 72.5, 73.5: the second weapon |
| the other weapon | 65 % | 65.6: one more move; 65.0, 64.0, 62.5: ended |
| the soldiers, 2461, five auto-attacks, either weapon | 40 % | 41.3, 40.6, 40.1: one more auto-attack; 40.0, 38.8, 38.6: ended |
| the freeze, 2461, the ring, the weapon she didn't have with the soldiers | she fell | |

**A weapon is the same moves however long she keeps it**, to a few hundredths of a second where she needn't walk
(`MOVES`), seconds since she took it:

* **Staff** (2453, line 2296): status 527, a tenth more damage. Lockon 29 on four of the party, never her tank (six of
  six), at 5.0; her 2455 and a helper's 2456 on each, 6 yalms round them as it lands; auto-attacks (2459) at 11.2, 13.3,
  15.4 and 18.6; **2460** on everyone at 21.75, 960 to a healer; 2459 again at 24.9.
* **Sword** (2451, line 2295): status 526, a tenth less damage taken and about 300 HP back every 3 s. 2454 at 5.1, a cone
  of 12 yalms at her tank with no cast; 2463 at 8.2; **2464** on everyone at 11.4, a small hit and the Knockback sheet's row 2;
  2463 at 14.5, 16.6 and 18.7; 2465 at 20.8 (she fell in its cast).
* It melts (3199, 2452) 2.14 s after an auto-attack, 3.17 s after 2464, 7.25 s after 2455.

**The rest:**

* **Five circles** (2462, 4.98 s, 10 yalms): the middle and four 15 yalms out, north, south, east and west once and between
  them once. Vulnerability Up (202) on whoever is hit.
* **The soldiers**: talk 7101 1.07 s after the second weapon melts, the crystals 5.6 s after that, the soldiers at 6.0, 2461 at 6.8:
  Damage Up (443), one more each time and for good.
* **The freeze**: gone 1.07 s after the melting; talk 7102, and from the middle **2466** (8.7 s) on everyone: Deep
  Freeze (487), nobody moves or acts. Talk 7103 and **2442** on everyone 4.93 s after it landed, which breaks it. The floor and
  its edge are ice 2.6 s after; she's targetable 7.2 s after 2442.
* **The ring**: a 2462 every 0.49 s on eight spots 15 yalms out, clockwise from anywhere (the southeast, the north, the
  northwest), the ninth in the middle.
* **Her lines come once a pull**, each with the first of its action: the pull without circles had theirs (2297) at the ring.

Her auto-attack is 2458 (ice) with no weapon, 2459 with the staff, 2463 with the sword (57 of 57): a timeline's
`autoattacks_with` ([Combat](combat.md)).

**The guide against the captures:**

| The guide | The captures | Here |
|---|---|---|
| staff or sword first | the staff, three of three | the first at random |
| the sword's cone is 120 degrees | the sheet's 12 yalms and no angle | 120 (`action_areas.json`) |
| a sword or staff mechanic with the soldiers, and another after the ring | staff then sword twice, sword then staff once | at random with the soldiers, the other after the ring |
| a soldier alive as she disappears: she enrages and wipes the party | all four were down | the freeze as ever, and 2442 a hundred times as hard |
| the edge entombs whoever touches it after the freeze, until the boulder is broken | nobody went past 17.8 yalms | 487 past 19 yalms and an ice boulder (BNpcBase 3103) round them to break |
| she repeats her mechanics | she fell first | the last part from its 2461, the other weapon each time |

**The bots** follow the guide. The four marked spread to a spot of their own 12 yalms out, leaving a marked player the one
nearest them; whoever stands where the cone will go moves behind her 2 s before it; between the five circles each goes
to the nearest of the four gaps (14.85 yalms out, her tank 12); the soldiers are fought one at a time; all gather in the middle for the
freeze; in the ring they stand where the eighth circle lands until the first has, then go where that was; they turn back
from the frozen edge at 17.5 yalms, and a prisoner's boulder is what they hit first.

**Bob's first run** (2026-12-25, with seven bots; his two marks and the server's capture zone-1798219145, read against the
three pulls). He wiped to 2442 at 126 s.

| What he saw | What it was | Now |
|---|---|---|
| the soldiers' crystals never vanished | the script waited for a soldier listed with no health, and the server lists only the living | a death names its actor (`onActorDeath`'s `actor_id`): the crystal goes with its soldier, 0.05 s after on retail (12 of 12) |
| the freeze killed everyone | the same: the bots were never sent on from the first soldier, the four fell 13, 23, 26.5 and 50.5 s after they came (retail's by 18 s), the last 4.2 s after she vanished, so 2442 came as the end for a soldier left standing (the guide's rule) | the bots go on to the next as each falls |
| she summoned them from the wrong place | she stood 12.5 yalms out, beside her tank. Retail's **runs to the middle and faces south** 1.16 to 1.21 s after the second weapon melts, does 3211 there at 2.10 to 2.19, and keeps so till they come (three of three) | `goesTo` |
| her positions | the tank bot went 14.85 yalms out between the circles and stayed there, and she went after it; 2464 knocked it further, to 19.8. Retail's strayed 6.4 yalms at the most, its tank 10.7 out in the gap | the tank goes 12 out, and brings her back when she's over 6.5 from the middle (`bringsBack`) |
| her timings | she ran at 6 yalms a second, **retail's at 12**, and swings were lost with her tank out of reach (three of her five with the soldiers late or missing) | `run_speed` ([Combat](combat.md)) |

Found on the way: after 2442 she comes back **onto where her tank stands** ((0.23, -6.14) and (1.59, -5.0), its spot then; the
third time (0.06, -0.01), her tank on the move), not to the middle; 2.53 to 2.6 s after 2466 she turns to her target; and she
refuses Stun (15 of 15 Holys, `status_resistance.json`.)

**Bob's second run** (2026-12-25, build `c7ed222`, server capture zone-1798230877; she fell 213 s after the pull; three
marks). Every packet of hers, her helpers', the objects' and the director's was then counted against the three pulls'.

| What he saw | What it was | Now |
|---|---|---|
| "we was not given the deep freeze effect, or frozen in place in the least" | 2466 caught no one and gave 487 to **her**: an area cast on oneself went to those around only if it hurt or threw them, and 2466 only gives a status. Retail's froze all eight, three of three. Her helper's 3094 (kind 61) had the same | what the status is tells: a harmful one (Status.StatusCategory 2) is for those around ([Combat](combat.md)) |
| "she's gone vanished entirely but everyone else is still attacking" | the same. She vanishes with timeline 140 and shows again with 141, which came 5 s after the freeze, with her frozen for 20: a frozen actor plays no timeline (487 locks actions and movement), so she stayed as she was. Worked out from the packets, which were otherwise retail's; not seen from the client | she isn't frozen |
| "this cutscene is not the right one" | the closing cutscene was written down as 520 (`bansah00110`, a Binding Coil's); retail's is **642** (`bossiv00020`), three of three | 642, and `npc-audit` holds a duty's cutscenes to retail's |

What else the count showed, all of it every duty's:

* An NPC put somewhere (ActorSetPos) had warp type 1, a player's; retail's 20,215 from NPCs in the captures at hand are
  all 0.
* The duty began with the opening's end; retail's begins 2 s after ([above](#the-dutys-beginning-everyone-waits-for-the-openings)), and says first that someone is new to it.
* The bosses' EXP, the tomestones' lines and the first clear's mark were missing ([Clear rewards](#clear-rewards)).
* Hers alone: for 2442 and after it she stands as whoever she's put on, facing as they do (six of six).

**What a wipe does here** (not seen on retail): everything of hers goes, the crystals, the floor and its edge are put back,
the music starts over, and she and her helpers come as at the start.

**Checked:** `questkit duty-sim 79`: the three pulls with their own health and weapons, 16 or 17 events each and a wipe
rehearsed (it didn't show any of what Bob saw: she and her tank stand where retail's did in it); 0053823a and 6064cd09 within 0.5 s from end to end, d47efb6a within 3.0 s (she waited a second for her
tank to come within reach just as she crossed 75 %). `an_area_on_oneself_that_only_harms_with_a_status_is_for_those_around`, `a_duty_begins_two_seconds_after_its_opening`,
`test_a_duty_plays_retail_s_cutscenes`; `AkhAfahHardTest` (11: her health, each weapon first, the marks, the gaps, a soldier
left standing, each crystal with its soldier, the middle for the soldiers, her tank bringing her back, back to her tank
after the freeze, the edge and its prison, the ring and the round again, a wipe), its updates listing only the living as
the server's do (every framework script's test since 2026-12-25); `a_fast_runner_stops_at_its_reach`,
`a_script_hears_which_of_a_layout_fell`;
`shiva_swings_with_the_weapon_she_has` and `an_area_s_statuses_are_those_it_caught` (`bundle_tests.rs`); the server's
contract test; `npc-audit 377 --script cfc_79.lua`: nothing.

**What another capture would settle:** the sword first; a soldier alive as she goes; someone caught at the edge; a fight
that lasts past the last weapon; a slow party's first weapon and circles; a wipe.

## Snowcloak

ContentFinderCondition 27, territory 1062, for quest 75. `content/cfc_27.lua`, the drop-in `territory_1062.json`, the
timelines `Snowcloak*_<base>.json`, the action scripts `actions/*/Snowcloak*_<id>.lua`.

**What it's from.** Bob's Chronofoil captures of 2026-12-23, all with Duty Support at 50: 44b21690 (visit 0.4, 23.6
minutes, a White Mage), ae9f13ce (0.1, 25.3 minutes, a Paladin) and 7cf9b2be (1.1, 20.9 minutes, a Summoner); The
Scrub's guide (its transcript) for what they didn't show; and Boss Mod's modules (BossmodReborn, BSD-3-Clause) for the
arenas and where the winds blow. Three pulls of the first boss, four of the second and five of the last. It was built
from the first run alone; what the other two changed is [below](#what-the-second-and-third-runs-changed-2026-12-23). What's
still a guess is in [Known issues](known-issues.md).

### The way

* **Five wolves and a bear.** The bear comes 0.45 s after the last wolf falls; it drops the first key where it falls,
  which opens the gate to the first boss (EventActions 21 and 24, logs 2069, 2031, 2374). The last of the four before
  the last door drops the second (2375).
* **Falling ice** (BNpcBase 3397): over its spot, ActorControl 36 and 3160 0.6 to 0.9 s later, 3200 5.1 s after that,
  gone 4.1 s after it lands. Two on the way up (as the player is 22.5 and 14 yalms away), two in the cave.
* **Walls of snow** crumble as the player comes 20.5, 22.5 and 21.5 yalms near, the same place in every run, with what
  stood behind them out 1.75 to 1.85 s later; the second boss comes behind the fourth (19.7).
* **Winds across the bridges** (`eobj_timeline`): 5.02 s on and 5.02 s off, 447 changes counted. Whoever stands in one
  has Frostbite (285) until it drops or they leave, about 300 every 3 s. The second and third are told to drop at every
  pull of the second boss: one that is still then never blows again, and one that is blowing drops but keeps its beat
  and blows on (44b21690's first pull). The first never stops.
* **The cave** (once the player comes in): four at once, then the alcove's four 2.0 s apart, then the cyclops, then the
  way on, each as those before have fallen.
* **The harriers** (3361) drink Dragon's Blood (2224); one that finishes it is let go of 1.07 s after it lands and an
  aevis (3362), whole, stands there 0.15 s later (all six did). It stays an aevis after a wipe.
* **The small sprites** (3385) blow themselves up (3156, themselves too) 11 s in and fall 2.05 s after.
* Cutscenes 648 past the second gate (x -50; the last boss there 2.1 to 2.4 s into it) and 649 at the clear; what the
  coffers held in the three runs.
* **The shortcut** moves on as each boss is pulled and again as he falls, five spots, four of them seen.

### The first boss (BNpcBase 3335)

| Seconds | What |
|---|---|
| 14.2, 48.8, ... | **Snow Drift** (3080) from the middle; 2.05 s after it a helper's 3079 on everyone: whoever is standing still then is Frozen (3286) once more. The fourth is Deep Freeze (3479, the guide's) |
| +9.2 | **Ice Guillotine** (3084), a cone at the tank |
| +13.0 | a **frost bomb**, or once, by his health, **Tundra** (3082): ice round the room 5.0 s later, which freezes whoever touches it. All three had the Tundra in the second round (he was at 35 to 38 %) and the one that lasted had a bomb again in the third |
| +22.6 (8.9 after a Tundra) | **Cold Wave** (3083), circles (3111) under some of the party but the tank: two, three and one of them the first time, one every time after |

### The second boss (14711)

Buffet (29585) at 4.1 s, then Northerlies (29582) from the middle at 13.7: four snowballs the first time, six ever
after. Icy Wind (29583) makes one of the four large, or two across from each other of the six: **the first six start at the
second or third ball, and each six after starts one ball further round** (four pulls of four). Updrift (29584) brings
them down: 15 yalms for a large one, 2 for a small one. Then Spin (29586) with its ring (29591), and Frozen Spike
(25583) on each of the party. The next Northerlies comes 44.4 s after the four, 57.4 after the six.

### The last boss (14713)

Thousand-year Storm at 5.2 s; Howling Moon (29598) at 14.9: four shards of ice, he leaps to the middle, and Lunar Cry
(29599) hits whoever has none between them and him (`action_areas.json`'s `sheltered_by`, 2.5 yalms round it). From
74.2 s a round of 68.15 s in which **three of the four glow and burst (29648) 2.0 s before the Cry lands**: they still
stand, and shelter nobody (`director:stops_sheltering`). The shards fall at the corners or the sides, either first, then
the other, then the sides. Ecliptic Bite (29596) on the tank and Heavensward Roar (29593) at one of the party between.
Every hit of his ice (29593, 29599, 29601, 29648) is Deep Freeze (3479) for 10 s too.

### The party

The fifth set ([Party NPCs](party-npcs.md)) goes where retail's stood, each of the four roles seen: two steps to a side
and back for the Snow Drift, together and then apart for the Cold Wave, a corner each past the snowballs (and another's
if theirs is the large one), inside the ring, behind the one shard that won't burst. Player NPCs take the same spots by
role where no shape on the ground says what to do (the first boss's Snow Drift and Cold Wave), and get out of the rest
as players do. **Their lines** (NpcYell 15000 to 15031) go by who came: `Dungeon:says` gives each a role, and whom it answers
(`with`) or stands in for (`without`). The three runs had a healer, a tank and a damage dealer missing in turn, so
between them they give the whole table (`SnowcloakTest`).

**A wipe** puts the fight back (`on_wipe` of each boss). The fight's music isn't sent again at the next pull
(`Dungeon:music`: retail sent it once, here and in the Stone Vigil), and the player has a
[second wind](party-npcs.md#the-second-wind) at a boss (none against the trash: ae9f13ce fell to it three times). Retail's
captures have none of the usual wipe events in this duty, so its duty-sim fixtures have their wipes written in by hand.

### What the second and third runs changed (2026-12-23)

| Built from one run | What three show |
|---|---|
| No bomb once he's low | A bomb in every round but the Tundra's |
| Tundra 15.8 s into the round | 12.7, 12.9 and 15.8: the bomb's moment |
| Cold Wave on two at random | Up to three the first time, one after |
| The large snowballs at random | One further round each time |
| The shards' sets in turn | The sides again the third time |
| The second wind and third let go by which pull it was | By whether they're blowing as he's pulled; the first never stops |
| Walls, ice and winds by anyone's distance, 12 to 25 yalms | By the player's, measured three times |
| Ecliptic Bite 5575 to an unarmoured player | 3700 (1359 to 2102 on the Marauder, 1794 and 2153 on the Paladin) |
| Enemies' hits on the members one amount for all | By each member's share of a player's (the Lancer took the tank's before) |
| The cutscene at x -48.5 | -50: ae9f13ce's began at -49.7 |
| Sprites gone as they burst | 2.05 s after |

New from them: 575, 936, 3258 (which lands **behind** its caster: `action_areas.json`'s `behind`) and 3261 among the
trash, the Conjurer, the shortcut's two spots after a fall, three runs' coffers, half the lines.

### Bob's first run (2026-12-23)

On `c9ff4d3`, a White Mage and three Player NPCs, as far as the first gate.

| Mark | What it was | Now |
|---|---|---|
| "door to silence not opening to key, but is interactable" | The bar ended and the script was told so with the object's actor ID, not the EObj ID it knows it by, so nothing matched: the key gave no log and no variable, the gate stayed. **Every dungeon's keys, doors, corals and lifts, since `5638fc5` (2026-12-09)**, which put the bar on the object's actor for The Whorleater (Hard)'s converter | `Instance::event_action_ended` gives the script the EObj ID. Test `a_door_s_bar_ends_on_the_object_the_script_began_it_on` |
| "for a brief moment my party members was on my enmity list" | His three bots, falling in behind him as the ice came down, had him as whom they walk to, and anyone's target counted as hated (HaterList with the three at 0 %, 2 s; it put him in combat too) | Only whom an NPC is fighting counts (`npc_behavior::add_haters`), for bots, escorts and whoever else follows. Test `whoever_walks_with_someone_does_not_hate_them` |

duty-sim couldn't see the first: it tells the script itself which object a bar ended on (now
[every script is run on the server itself](testing.md#every-script-on-the-server-itself)).

### Bob's second run (2026-12-23)

On `ce14ebf`, a White Mage with a Dark Knight, a Ninja and a Bard for Player NPCs, to the last boss, who beat them twice
(server capture zone-1798042059). His message: "seems to work for the most part except the wipe mechanics".

| Mark | What it was | Now |
|---|---|---|
| "fenrir fight still continuing despite wipe" | He was put back whole 5.0 s after the fall, and 1.0 s later was after the White Mage and the bard again: Aero II and the bard's bites were still on him, and a tick makes enmity. **So in every duty with a wipe**, whoever had a damage over time on the boss | What the party put on the enemies sent back goes with them (`wipe::forget_the_party_s_statuses`). Test `a_boss_sent_back_isn_t_pulled_by_what_was_left_on_it` |
| "I don't think the enemies in this area are acting as they should when pathing", "enemies a layer above the current floor their pathing doesn't lead them down easily" | The cave: 4729315 and 4729316 went to and fro on their ledges for 30 to 40 s (the navmesh has no way down), and the alcove's two went round by the ledge | Retail's don't path at all at first: each of the nine runs the same line in all three captures and four **jump** off the ledge at a set spot, 9.3, 9.5, 8.1 and 4.9 yalms down (`COMES_IN`, `Dungeon:comesIn`). Test `a_walker_jumps_down_as_retail_s_did` |
| "bots aren't always following best practice" (his message) | All three stood in Lunar Cry with four shards up; none stepped aside for the Snow Drift | They hide ([Party bots](party-bots.md)); the Snow Drift's steps and the Cold Wave's gathering are every bot's. The snowballs, the ring and the winds they kept out of |

**Checked:** `questkit duty-sim 27`: the three runs, 126, 91 and 102 events matched, and their wipes; ten differences
known (4725595 reached retail's client 9 to 11 s after the script brings it out; 4995845 was sent far from its place
after a wipe, before its wall had crumbled; the rest are respawns after a wipe, which the server does rather than the
script); `npc-audit 1062 --script cfc_27.lua` over all three: nothing; `SnowcloakTest` (4),
`a_burst_shard_shelters_no_one`, `an_attack_that_lands_behind_goes_out_the_other_way`. Played to the last boss, not yet cleared.

### Bob's third run (2026-12-23)

Cleared, a White Mage with three Player NPCs. His mark at the end: "the party bots are showing here at the end even when in
a basic duty with player bots ... they should only appear here during a support duty queue". They were Duty Support's three
as event NPCs (`AFTER_CLEAR`), which the script brings out if the party has NPCs, and his bots are NPCs too. **To a duty's
script only Duty Support's members have a BNpcBase now** (`info.party1.base_id`; a bot's and a player's is 0), and
`Dungeon.duty_support` says whether any came. Brayflox's Longstop had the same fault and goes by it as well; the Porta
Decumana went by the BNpcBase already. Test `test_duty_support_s_farewell_is_theirs_alone`.

## The Keeper of the Lake

ContentFinderCondition 32, territory 1063, for quest 366. `content/cfc_32.lua`, the drop-in `territory_1063.json`, the
timelines `Keeper*_<base>.json`, the action scripts `actions/*/Keeper*_<id>.lua`.

**What it's from.** Bob's Chronofoil captures of 2026-12-31, all with Duty Support at 50: a65853e2 (visit 0.2, 19.0 minutes, a
White Mage), e5086d50 (0.2, 38.4 minutes, a tank), a4de9cfc (0.3, 22.2 minutes, a Summoner) and b96b3828 (a first half minute,
before the capture failed). Four pulls of the first boss, five of the second (three wipes among them all), three of the last. It
was built from the first run alone; what the others changed is [below](#what-the-other-two-runs-changed). What's still a guess is
in [Known issues](known-issues.md). The attacks' shapes and the arenas are the Action sheet's and Boss Mod's.

### The way

* **The first deck.** Three enemies, then 5072812 opens and four more are there 0.35 s after; those down, 5097907 opens.
* **The second.** As the first boss falls three come, 0.5 s after; one drops the first key where it falls (logs 2069,
  2031). At GimmickRect 975 (5073692) three walls open and ten are there 0.4 s after, two **generators** among them: each
  one down opens two ways (2405) and lets its Magitek Reaper be hit and fight. The second Reaper drops the second key.
  Each key takes a barrier off at its terminal (EventActions 21 and 24, log 2404); the second brings the gunship.
* **The stern.** At 5096996 another gunship (3711) flies in along a path of its own at 12 yalms a second and drops a **bomb**
  under someone of the party every 11.3 s, which takes 485 to 1199 off the party and 1458 to 1600 off every enemy under it
  (`effects:on_both_sides()`). With six enemies down it drops one on the barrier (one at a time: 3.3 s
  after the last at the soonest); at 5097769 it flies on, begins again 26.1 s after its last bomb, and does the same
  over three more, then leaves.
* **The lines between the decks** (GimmickRects 971 to 974, TriggerIn 6) say their log message and take the party's
  members too (`zone::send_on`).
* **They walk about**: most of its enemies [wander](combat.md) and one goes round a path.
* Cutscenes 696 before the last boss and 737 at the clear.

### Einhander (14631)

Aero Blast at 5.14, then each attack by what came before it: a Resounding Screech 9.2 s after a Blast or 12.15 s after a
Heavy Swing, and the next Swing or Blast, in turn, 37.8 s after a Screech with the line, 29.2 s after one with the cannon.
With each Screech six Astraeas bring a ceruleum tank each (`play_together`), and he leaps to the room's edge by one of them.
The first is always the line (it goes back across the room; the two tanks on it go up 5.85 s later, the other four 8.5 s after
them: beside the line, then where the first was), the second always the cannon (weaker further out, all the tanks at once, and
one place of the six has none: that's where to stand), and from the third on it's either (the cannon two of three times.)

### The Magitek Gunship (3688)

Flame Thrower (a cone five more times, where he faced); 9.85 s later the run across the room from one of eight spots, dropping
four fires that burn 1.6 s; 11.2 s after its first fire a bomb under one of the party; 5.8 s after that again. At 70 % four come,
at 30 % a vanguard. Once below 70 %, and once more below two fifths, the bomb is followed by the run and no Flame Thrower;
below two fifths the run goes on along the room's side. That one rule gives the order of every cast in all five pulls. (In the
simulator two Flame Throwers of a4de9cfc's are left out: a fixture has a hit's damage when it's used, up to 2 s before it lands,
and he crossed 70 % within a second of choosing.)

### Midgardsormr (14634)

He never moves, turns or auto-attacks. Phantom Kin brings a mirage to each side, in one of two rows, whose lines leave one row
safe; with them he uses one of three Phantom attacks (round him, all but round him, a line). The first Kin's is the line and the fourth's the one round him, all
three times. **At 80.15 s**, whatever his health (59.7, 69.0 and 70.2 %), he can't be targeted, two mirage dragons fight and his gauge fills (ContentGauge 59, 120 a second of 10000); with
both down come Animadversion, Akh Morn (on anyone of the party, shared, three more hits) and two rounds of 51.75 s: Phantom Kin,
Antipathy's three rings, Condescension, then Disgust the first time, Akh Morn and Disgust the second.

### The party

The members stand where retail's did, each of the four roles seen, and say the story lines theirs did, by the layout's ranges for
them (TriggerIn 13, now the script's `onGimmickRect`). Who came decides the lines (`Dungeon:says`), and the three runs had the
healer, the tank and the Lancer missing in turn, which gives the whole table (NpcYell 15032 to 15062). They stand by the exit
once it's cleared, each role its own event NPC.

### What the other two runs changed

| Built from one run | What three show |
|---|---|
| Einhander: a round of 88.55 s, line then cannon | Each attack by the one before; the third Screech is either |
| The place without a tank straight across from him | Any of the other five |
| The gunship: a new round as the four come | They come and it goes on; no Flame Thrower after the next bomb |
| Runs go on along the side from the third on | Below two fifths (41.0 % not yet, 37.3 % so) |
| Midgardsormr's dragons below 60 % | At 80.15 s |
| Antipathy again every 26 s while they stand | Once (43 s seen) |
| Akh Morn on his target, once | On anyone, and again in the second round |
| 15039 at Einhander's pull | It answers 15037, 3.0 s after it |
| The second stretch's bombs 15 s after it flies on | 26.1 s after its last bomb; till then they go on past the barrier |
| The mirages always west and east, his Phantom any of three | Once of twelve they're the other way about; the first and fourth are fixed |
| Lines by who was there once | Who speaks, answers and stands in, whole |
| The healer's spots invented | The Conjurer's |
| Enemies' actions as often as in one pull | Medians of all three; 2333 and 2476 are new |
| Wandering within 10 yalms | Within 12 for some packs, 6 for the rest |

## How a dungeon's enemies walk about (2026-12-31)

Until the Keeper of the Lake every duty's enemies stood where they were put. Retail's walk about, in every dungeon at hand
(`questkit idle-walks`, every capture of each):

| Dungeon | Wander | Go round a path |
|---|---|---|
| Sastasha | 18 | 5 |
| The Tam-Tara Deepcroft | 26 | 10 |
| The Copperbell Mines | 22 | 2 |
| The Thousand Maws of Toto-Rak | 44 | |
| Haukke Manor | 43 | 8 |
| Brayflox's Longstop | 32 | 1 |
| The Stone Vigil | 27 | 1 |
| Snowcloak | 3 | 6 |
| The Keeper of the Lake | 27 | 1 |

Castrum Meridianum, the Praetorium, the trials and the quest battles have none: theirs stand, or walk where their director sends
them.

* **Wandering**: a walk (2 yalms a second) to a spot near home, 20 to 32 s of standing, another. Every spot one ever stood at
  lies within **6 yalms** of one point (5.8 to 6.0 for nearly all with twenty spots or more, up to 118 each), and where the
  capture saw it at its spawn that point is its spawn to a few tenths: its home. 160 of these had been put where a capture first saw
  them, up to 6 yalms off; they're at their homes now. Seven of the Keeper of the Lake's packs go further, within 12
  (10.8 to 11.5 for those with thirty spots.)
* **Paths**: walked without a stop, always the same way round, each time as long as the last to half a yalm, in every run
  (Haukke Manor's 4091293: 233 yalms, twelve looks at it in five captures.) Three of Sastasha's go round one side by side.

In a drop-in: `"wanders": 6.0`, or `"patrol": <a server_path's layout ID>` with that path beside it (99 and the territory,
then its number). `npc_behavior` does both while it's idle, and it notices whoever comes near meanwhile. A dungeon added
later gets its own with `questkit idle-walks <territory> <captures…> --write`
([Building a duty](duty-procedure.md)).

## At a wipe, duty by duty (2026-11-10)

Every dungeon script has an `onPartyWipe` now (found missing by `questkit duty-sim`'s rehearsed wipes,
[Testing](testing.md#duty-sim)). The server sends the enemies home whole (`reset_after_wipe`); the script forgets
what it kept of a fight under way, so the next pull is a first pull again. None was seen on retail (no wipe in
these duties in Bob's captures, the Stone Vigil's and the Bowl of Embers' apart), and none has been played.

| Duty | What its `onPartyWipe` does |
|---|---|
| Sastasha | The music again at the next pull; Denn's waves taken away, counted again from his pull |
| The Tam-Tara Deepcroft | A room not cleared is pulled anew (music; its boss stays out if its pack had fallen; the leader's line only while it lives); the last boss's adds of the waves reached are taken away, its waves from full health again, its shield off |
| Copperbell Mines | The bosses still alive pulled anew (music), what was due later dropped, the second boss back to its first size |
| The Thousand Maws of Toto-Rak | The adds called and the last boss's tail taken away; the rooms' music and adds and the last boss's adds and tail again (whether it shows its tail again isn't known: its model is left as it was) |
| Haukke Manor | The first boss and the pair pulled anew; the last boss's second add taken away, its calls, teleports and eye wall from the start |
| Brayflox's Longstop | The first boss's waves, the second's add and the goblin fighting it, the third's blobs and the dragon taken away (while their boss lives); music, waves, add, dragon and the last boss's vomits from the start |
| The Navel | (As before: Titan brought back.) The music back to the duty's own |

The Navel's music (four runs: 0fd8bce0, 281f92fb, 48aaf6fe, 650dbfd8): 158 and 160 0.09 s before the first and
second Geocrush, 156 0.09 s before Earthen Fury (`BGM_GEOCRUSH`, `BGM_EARTHEN_FURY` in `s1fa_re.lua`; never set
before).

Sources: [The Stone Vigil (Consolegameswiki)](https://ffxiv.consolegameswiki.com/wiki/The_Stone_Vigil), [The Stone
Vigil dungeon guide (Icy Veins)](https://icy-veins.com/ffxiv/the-stone-vigil-dungeon-guide).

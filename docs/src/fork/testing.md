# Testing: what's checked without playing

How the fork is kept from breaking again what was fixed. Everything here runs from files, with no game install and no
client, so it runs in CI and in a session; what only a played run shows is said at the end. Since 2026-11-10 (Bob:
"is there any other way to increase the stability of what we currently have?"; a dungeon simulator and his bundles as
tests came first.)

## The layers

| Check | Runs | Catches |
|---|---|---|
| `questkit replay` | every push | A quest script that no longer does what retail did (scenes, flags, variables, notices, and which enemies a step brought out: a wave's SpawnNpcs come in one instant in an order that changes between retail runs, so not their order, 2026-12-15) |
| `questkit battle-sim` | every push | A quest battle's director against retail's run: sequences, lines, waves, the win |
| `questkit duty-sim` (new) | every push | A dungeon's or trial's director against retail's run: boss music, objectives, completion; and a wipe rehearsed in every boss fight |
| `questkit npc-audit` (in questkit's tests, 2026-12-10) | every push | Every NPC's timeline against retail's packets: never moving but not `fixed`, animation locks, the auto-attack clock, actions nobody uses, how each action's animation was aimed (`cast_aims.json`); and, by hand, one of Bob's server captures against retail ([Building a Duty from Captures](duty-procedure.md)) |
| `questkit rotation --check` (in questkit's tests) | every push | A bot rotation or action script that errors or leaves a bot idle, at every level band |
| `questkit lint`, `lua-syntax` | every push | Actions without scripts, timelines and fixtures missing, Lua that doesn't compile |
| questkit's own tests | every push | The tools themselves (made-up data) |
| `cargo test`: `server/contract_tests.rs` (2026-12-23) | pushes to upstream-sync and master, PRs, by hand | A script and the server not agreeing: a call, a constant or an argument the server hasn't got, an ID the script doesn't know ([below](#every-script-on-the-server-itself)) |
| `cargo test`: `server/bundle_tests.rs` (new) and the modules' own | pushes to upstream-sync and master, PRs, by hand | The server's own behaviour in a situation a bundle showed, on a world made by hand (`server/test_world.rs`) |

## A fixed bundle becomes a test

When a mark in one of Bob's bundles is fixed, the situation that showed it is kept, so the fix stays:

* **The server's side** (who is sent what, an actor's state): a test in `servers/world/src/server/bundle_tests.rs`,
  named by what Bob wrote, with the bundle in its comment. `TestWorld` (`test_world.rs`) is an `Instance` with
  players (each with a client whose messages the test reads back: `sent`), enemies and a party's Player NPCs, all
  made by hand; `casting` queues a cast as `action.rs` does. Nothing in it reads the game's data, so what needs stats,
  sheets or the navmesh can't be tested there (say so in the fix's changelog entry instead.)
  Set a state up the way the server does (call the function that does it), never by hand: a test that set
  `awaiting_commence` itself passed while quest battles' instances never set it (bundle 20261112-185310).
* **A script's side** (a quest, a quest battle, a duty): the retail run that shows the right behaviour as a fixture
  (`replay`, `battle-sim`, `duty-sim`), or a line in the fixture that failed.

The first two (bundle 20261110-141944, "stone vigil still broken"):

| Bob wrote | What it was | Test |
|---|---|---|
| "it all sees me as casting" | He fell 1.5 s into a Cure II. A dead actor's tasks are dropped, the cast's among them, and that task was what took the Casting condition off: it stayed set through the wipe's reset, and the client refused every action. Retail's Condition at a death mid-cast has no Casting and no CancelCast follows (four such deaths in his captures) | `a_player_who_dies_mid_cast_stops_casting` |
| "on reset the party list broke" | Most likely: at a wipe the Duty Finder's bots were taken away and spawned again, as retail does Duty Support's members. Retail never does that to a party's players (three wipes in parties of players, captures 1aac5be2, 84cdbfb1 and dd09ac61): each is moved with an ActorSetPos of the player's own warp type (25, 2), mode back to normal, ActorControls 60 and 1529, then ZoneIn | `a_player_npc_goes_back_at_a_wipe_without_leaving` |

## Every script on the server itself

The simulators give a script stand-ins for the server's objects, which take any call with any arguments, and call its
hooks themselves. So they passed for two weeks while no dungeon's key or door worked: from 2026-12-09 the server told a
script which object its bar had ended on by the actor's ID, where the simulator gave it the EObj's (Bob, 2026-12-23: "you
can't expect me to test every bit of content"). `server/contract_tests.rs` closes that gap:

* **`questkit contract duties|battles|quests`** plays the fixtures as ever and writes down every hook called, with its
  arguments, the script's rolls and how much it did. The test calls each again **through the function the server calls it
  with** (`DirectorData::update`, `Instance::event_action_ended`...), on the real `LuaDirector` or `LuaPlayer`. A Lua
  error fails, and so does a hook that did less than in the simulator; for a quest, other scenes too. A quest that goes by
  what the player wears is followed only as far as that (four).
* **Every action, item, gathering and FATE script** is run for a player and an NPC.
* **Every constant** named after a server enum (`WARP_TYPE_`, `HANDLER_TYPE_`...) has to exist: upstream renames them, and
  in Lua a name that's gone is only nil.
* `questkit lint` does the same for calls: `player:name(`, `director:name(`, `player.name`.

It needs `python3` with lupa and skips without (`CONTRACT_REQUIRED=1`, CI's, makes that a failure). All the duties take
five minutes; a push runs one run of each script (`CONTRACT_ONE_EACH=1`), master and pull requests all.
`CONTRACT_ONLY="27 830"` runs those alone. Checked by putting the door fault back: `onEventActionCast` failed for
Snowcloak, Sastasha and the Stone Vigil.

**A script has to do the same twice** (2026-12-23): a list built with `pairs` comes in another order in each Lua state, and
a roll into it then picks someone else on the server than in the simulator. `Dungeon:update` did so with the party's NPCs,
and Snowcloak's test failed about every other time. `test_a_duty_plays_the_same_twice` compares two runs; sort such a list.

**What it can't see**: whether the client takes what's sent, and what NPCs do by themselves (moving, fighting, dodging):
those are `bundle_tests.rs`'s, `npc-audit`'s and Bob's.

**CI was red from 2026-12-10 to 12-23**: a test of `npc-audit` needs PyYAML, which wasn't installed there, and the step
that failed stopped every one after it. The checks were run by hand before each commit meanwhile. Look at the run after
a push (`gh run list`).

## duty-sim

```shell
python3 tools/questkit duty-sim              # every duty fixture, against duties/known.json
python3 tools/questkit duty-sim 11 -v        # one duty, with every event's timing
python3 tools/questkit chronofoil chronofoil/ --battle 112.2 --out run.json.gz
python3 tools/questkit duty-sim --make r1d1_re.lua --run run.json.gz     # a fixture of that run
python3 tools/questkit duty-sim --update-known                          # after a fix, or a new fixture
```

A wipe is rehearsed in each boss fight retail got through in one go; a fight whose music started again with a track it
had at its pull was pulled more than once and is left out (since 2026-11-24 only that: the Jade Stoa's fight changes
its music three times in one pull, and before was skipped.)

A **duty fixture** (`tools/questkit/duties/<ContentFinderCondition>-<capture>.json`, numbers only) is one retail run
from the duty commencing (the director's 0x40000001): every NPC by layout ID with its lives (appeared, first had a
target, fell, health a percent at a time, where a boss went), where the player and the party stood, the NPCs' casts,
the party's wipes (0x40000005, 0x40000006), the progress bars of event actions (a door being opened), which of the
party were players (`players`: the script sees those as `player2`... too), event ranges the party walked into
(a Summoner's pets, BNpcBases 13498-13504, aren't of the party since 2026-11-17: one that ran ahead set Castrum
Meridianum's ambush off 15 s early in the simulator), (`ranges`, written by hand: a capture doesn't say; Sastasha's cove), when the director's own scenes ended after the
start (`scenes`, since 2026-11-17: `[[seconds, scene]]`, at which the script hears `onSceneFinished`: the Porta
Decumana's cutscene between its two fights, without which its second fight never began in the simulator), and the events
to match: the boss music (0x80000001: 37 at a pull, 0 as the boss falls), objectives done (0x80000016), sequences and
the completion (0x40000003).

`duty_sim.py` runs the real script (with `Global.lua` and `content/lib/Battle.lua`) as the server does: `onSetup`,
`onCommence` at 0, `onUpdate` every half second with retail's health and details (`info[layout]` with `target` once
retail's NPC had one, `player1`, `party1`...), `onActorDeath` and `onActorCast` as retail's NPCs fell and cast,
`onPartyWipe` and `onDutyRecommence` at retail's wipes, and at each progress bar `onGimmickAccessor` on the script's
`EOBJ_*` objects until one answers with that event action (then its `onEventActionCast` when the bar ended). A call
after `director:delay(n)` counts n seconds later; `os.time()` is the run's clock; `math.random` is seeded. An NPC the
script itself brings out (`spawn_bnpc`, `spawn_boss`, `spawn_bnpc_part`: found by a first pass) is there from when the
script brings it out, and gone when the script takes it away. One retail gave no layout ID can be kept under the
script's ID for it (`fixture_from_run(…, unlaid={BNpcBase: id})`: the Navel's Heart of the Mountain, 1507 as
99001507). An NPC's `spawn` is when it was first seen at all (its first position), not its latest appearance to the
capturing player.

Then two checks:

* **Against retail**: the script's `set_bgm`, `objective`, `set_sequence` and `complete_duty` against retail's, in
  order, each within 3 s (`tolerance`, `tolerances` by label). Fixtures made since 2026-11-11 carry the fight's own
  timeline too, and it's checked the same way: battle talk (`talk`, against `battle_talk`), each laid-out NPC's
  ActionTimelines (`timeline [layout, id]`, ActorControl 407, against `play_action_timeline`) and every NPC brought out
  after the start (`appear`, against `spawn_bnpc`); older fixtures don't have these kinds, and they're compared only
  where a fixture has them. Several NPCs the script brings out from one layout (the Praetorium's four of 9055068) are
  each in `info["actor" .. id]` as on the server, the script's spawns matched to retail's lives in order, and their
  ActionTimelines count by layout; a health of 0.01 %, the lowest a fixture keeps for someone alive, is 1 HP to the
  script (an NPC held there by a health floor). A fixture's NPC health is to a hundredth of a percent since 2026-11-18 (a tenth hid the
  Porta Decumana's 36 % line crossed at 35.98 % until the next hit 5 s later). A battle-sim fixture's `random`
  (`[2, ...]`) is what `math.random` gives the script's first rolls, retail's choices where a run shows them (The
  Ultimate Weapon's two sets of 29756 in either order, `5061-6320ae56`); a quest fixture's step has the same
  ([questkit](questkit.md)). battle-sim fixtures can hold what landed on the player (`landed`: `[[t, layout, action,
  players], ...]`, written by `--make` from retail's ActionEffects with the player among the targets and not missed,
  auto-attacks left out), which the script hears as `onActionLanded` half a second later, as the server's does;
  and since 2026-12-09 what landed on NPCs with a layout ID (`landed_npcs`: `[[t, layout, action, [layouts]], ...]`),
  heard as `onActionLandedOnNpcs`.
  duty-sim's have that for an enemy's own action whose script says `effects:heard()` (`heard`, since 2026-12-23:
  `[[t, layout, action], ...]`, written by `--make`: Snowcloak's harriers' 2224, which lands on nobody else). The
  fight's music counts as said once a duty: a wipe leaves it playing.
  Since 2026-12-06 (the Path Infernal's duty, whose five fixtures use them all) a fixture can also hold the player's
  dodges (`evaded`: retail's ActorControl 1543 `[0]`, heard as `onActionEvaded`), the player's own actions whose
  scripts say `effects:heard()` (`player_actions`, heard as `onPlayerAction`), what the client asked of the director
  (`client`: a talk with one of its objects once the script has made it usable, the end of a walk it was sent on, a
  director trigger; `questkit chronofoil --battle` writes them as "client" events), and events its script isn't held
  to (`unscripted`, with the reason in `source`); and a helper's cast the script aims (`aim_action`) is held to where
  retail's ActorCast placed it, the far end. An
  `appear` is the fight's only when the script brings the NPC out: one the drop-in has
  out from the start (not `nonpop`) or the script brings out in `onSetup` shows on retail when the party comes near
  enough to be sent it, and is skipped (the Stone Vigil's 37 of trash and two bosses, and its whirlwind helpers, in
  seven runs); and a script's helper (BNpcBase 9020) the fixture has no NPC for isn't held against it (retail's have
  no layout ID). A fixture's health curve has a point for every fifth of a percent since 2026-11-17 (it was a whole
  percent, which hid what Isgebind decided by: 84.8 % in one pull, 85.04 % in another). The script sees an NPC's health in whole percent, as the server gives it (it was the
  recorded percent: a threshold the server reaches at 40.2 % the simulator didn't.)
* **A wipe rehearsed** in every boss fight retail got through in one go (the bosses: the NPCs whose fall the music or
  an objective followed): the fight to its middle, `onPartyWipe`, `onDutyRecommence`, and the same stretch again.
  The stretch starts 5 s before the pull, but not before the boss was there (a second after it appeared: what a
  script does once as the room is entered isn't the fight's, and Duty Support pulled Isgebind 2 s after it came).
  Every *kind* of thing the script told the director the first time must come again (not each call: a random choice
  or helpers kept across attempts differ in the particulars). A flag `onPartyWipe` doesn't reset shows as a kind that
  never comes again. Lines and shortcuts said once a duty are left out (`ONCE`; a fixture's `once` adds its own.)
  Between the wipe and the second go (since 2026-11-21) the script has its updates with every NPC home, whole and
  after nobody, as the server sends them (`World.tick_home`, `home_until`): without them a boss beside the one
  rehearsed went on hurt and fighting as retail's was then, and a script that waits for its boss to be home before
  a new pull (`content/lib/Dungeon.lua`) never pulled it (Brayflox's second boss's add, 2026-11-21). The boss
  rehearsed is there through them too, home where it first appeared (`home_boss`), even when the stretch replayed
  begins as it came: Sastasha's Chopper, pulled within a second of appearing, was gone in those updates and after
  someone at once in the second go, so never seen home (2026-11-21).

A fixture with `picks` (since 2026-12-08: `{"roundsOrder": [["king", 9135958, 9135959]]}`) says what one of its
script's own random picks gave in that run: the global function named answers with those, in turn, before its own.
Thornmarch (Hard)'s three rounds came in three orders in four runs, and each fixture has its own. (Since 2026-12-09 `duty_sim.save` keeps `picks` too; it dropped them, and the Thornmarch ones were put in by
hand. The Whorleater (Hard)'s fixtures have `firstAfterUltimate`: how Leviathan began after each ultimate.)

A fixture's `held` (2026-12-30: `[[layout, from, to]]`) says when a status kept one from acting, so the director sees it
(`info[…].held`): the Paladin's stun on Ifrit in `59-1fe61bf6`. The same day duty-sim learned `onHealthFloor` (one that comes
down to its `set_health_floor`), rounds health down to a whole percent as the server does and looks once more as one is crossed,
has the adds that fell in the stretch before a wipe fall again after it, and forgives one brought out within a second of the end of
retail's run, whichever side has it.

An NPC the script brings out as the duty begins (`onSetup`) that retail had there from the start too, and brought
back after each wipe, is retail's first life on retail's clock (since 2026-12-09): before, it was matched to the
nearest of the lives retail brought out later, so the Whorleater's Leviathan fought his fourth pull's health from
the first second.

A fixture with `wipe_restarts` (since 2026-12-02) is a duty a wipe sends back to its very beginning, whose last boss
isn't there until everything before it has fallen again: Thornmarch (Hard), `66-a6893e03`. It has no stretch of a
boss's fight to play again from its pull, so no wipe is rehearsed for it here; its script's own test does it
(`ThornmarchHardTest`, `test_questkit.py`).

**What's written down** (`duties/known.json`, by fixture): the problems a run has now. `duty-sim` passes when each
run has exactly those: a new one fails, and so does one that no longer happens until it's taken off the list
(`--update-known`), so the list stays what's true. 21 fixtures, two a duty (three for the Bowl of Embers), 28 s.
Bundle tests so far (`bundle_tests.rs`): `a_player_who_dies_mid_cast_stops_casting`,
`a_player_npc_goes_back_at_a_wipe_without_leaving`, `a_cast_is_aimed_where_its_target_stands`,
`a_whirlwind_tosses_whoever_it_hits`, `someone_just_raised_takes_no_damage_until_they_act` (Bob's request of
2026-11-10, not a bundle), `an_npc_cast_is_aimed_as_retails_was`, `nothing_but_a_raise_lands_on_the_dead`,
`an_npc_engages_and_disengages_as_retails_did` (bundles 20261111-072219 and -072620); `leviathans_parts_turn_the_wrong_attacks_back`, `leviathans_head_and_tail_share_their_health` and `the_barge_knocks_everyone_the_way_its_knocker_faces` (Bob's Whorleater captures of 2026-12-09). The world bots' marks of
bundle 20261111-082127 are in `world_bots::tests`: `a_spot_stands_on_the_floor_near_its_height`, `bots_stand_apart`,
`a_free_seat`, `a_bot_sits_in_a_seat_and_gets_up`, `a_hug_is_for_another_bot`, and of bundles 20261111-084241 and
-084610 `a_world_bot_is_examined_befriended_and_joins_a_party`, and of bundle 20261111-091633
`a_recorded_spot_keeps_its_height_over_a_floor_below`, `an_arrival_walks_off_from_the_landing` (and the seat's
ActorSetPos in `a_bot_sits_in_a_seat_and_gets_up`; `a_seated_emote_matches_retail` in core), and of bundle 20261111-100415 `world_bots_come_after_everyone_else`; of bundle 20261111-112150
`a_duty_begins_when_everyone_has_seen_its_opening`; of bundle 20261111-125206 `an_untargetable_npc_is_never_noticed`.

**Since 2026-11-10 (second pass): 21 of 21 clean, nothing written down.** What was done for each is in the table's
last column; the scripts' changes are in [Dungeons](dungeons.md). What the simulator had wrong this time: party
members who were players weren't players to the script (Toto-Rak's rooms count a player crossing in: objectives
3-12 s late), an NPC that left the capturing player's sight and came back "appeared" when it came back (Brayflox's
third boss 66 s late), and one run's capture missed the last boss's fall (Toto-Rak 2528a32d, replaced by caa5e908,
a Duty Support run). Brayflox 44df02fc allows its `bgm 0` 5 s (`tolerances`): the dragon came 2.4 s late in the
simulator, by health sampled at hits.

**First run, 2026-11-10** (7 of 21 clean: the Stone Vigil, the Bowl of Embers, the Howling Eye; 68 problems
written down, all in [Known issues](known-issues.md#duty-scripts-against-duty-sim-2026-11-10)):

| Duty | Script | What it found | Since (second pass) |
|---|---|---|---|
| The Thousand Maws of Toto-Rak (1) | `f1r1_re` | No `onPartyWipe`: after a wipe the boss music and the room's objective don't come again, nor the last boss's adds; objectives 3-12 s late in one run, and that run never completes | `onPartyWipe`; the lateness was the simulator's (players), the run that never completed a capture's gap |
| The Tam-Tara Deepcroft (2) | `f1d1_re` | No `onPartyWipe`: the rooms' adds don't come again; the music stops 3-7 s before retail's | `onPartyWipe`; the room's boss comes as the last of its pack falls, not its leader |
| Copperbell Mines (3) | `w1d1_re` | No `onPartyWipe`: the first two bosses' music doesn't start again | `onPartyWipe` |
| Sastasha (4) | `s1d1_re` | Never starts the boss music (retail: 37 at each of three pulls), and stops it once, at the end | It did start it, as each captain appeared; retail's is at his pull, and stops as he runs off: the captains run off now, Denn comes at the cove, `onPartyWipe` |
| Haukke Manor (6) | `f1d2_re` | No `onPartyWipe`: music not again, the last boss's adds not again | `onPartyWipe` |
| Brayflox's Longstop (8) | `s1d2_re` | No `onPartyWipe`: music and the second boss's adds not again; completion 6.8 s late in one run | `onPartyWipe`; the timings were the simulator's (an NPC's first sight) |
| The Navel (57) | `s1fa_re` | Never changes the music (retail: 158, 160, 156 as the phases go) | 158 and 160 with the Geocrushes, 156 with Earthen Fury |

What the simulator had wrong on the way, and has right now: the Bowl of Embers' Nail (taken away by the script at a
wipe, it "fell" afterwards) and the Howling Eye's new Garuda (waited for at full health, which an interpolated
health never showed.)

**Adding a duty**: write its fixtures from two runs (`--make`), run `duty-sim <n> -v`, fix the script until the
events match, then `--update-known` for what's left and say it in Known issues.

## What none of this shows

* Anything the client decides: what it draws, whether a packet it was sent makes it do the right thing (the party
  list above is tested as "sent what retail sent", not as "the list looks right").
* Anything that needs the game's data on the server: stats and damage, the navmesh and collision, sheets. The
  `TestWorld` has none; `GameData` can't be made without an install.
* Enmity, who hits whom and the party's NPCs inside a duty (`duty-sim` shows the script retail's fight, it doesn't
  fight one), and the timing between the server's tasks.

Those still need Bob's run and a bundle; the bundle's fix then goes in as above.

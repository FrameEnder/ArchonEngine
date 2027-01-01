# Building a Duty from Captures

How a dungeon, trial or quest battle goes from retail's captures to a fight on the server, and what has to be clean
before Bob plays it. Written 2026-12-10, after Bob's second run of The Whorleater (Hard) ("so many mistakes with the
bosses positioning, and how it moves").

## Why this page exists

Three retail runs of The Whorleater (Hard) (seven pulls) were in hand. They showed everything Bob then reported:
Leviathan never moved, his auto-attacks came every 5.08 s with a 2.1 s lock, his helpers were never named, his tail's
Appear came 0.85 s after its spawn, the Gyre Spumes burst from themselves. All of it was built wrong anyway. The
captures weren't missing. Nobody checked them:

| What went wrong | Why nothing caught it |
|---|---|
| Timelines written from a summary of the captures (`chronofoil --battle`: who targeted whom, actions, waves) | That summary has no ActorMove counts, no animation locks, no auto-attack gaps, no animation targets, no ActorControls by NPC. Whatever it leaves out never reaches a timeline |
| A timeline's fields (`fixed`, `animation_locks`, `auto_attack`) filled in only when someone thought of them | Nothing lists what a timeline has to say for an NPC retail recorded |
| `questkit duty-sim` passing taken to mean the duty was right | duty-sim runs only the director's Lua. The server's NPCs (moving, facing, swinging, locks, targets) don't run in it at all. Its 3 s allowance hides tenths-of-a-second timings |
| Bob's runs compared with retail by hand, when they were compared at all | Kawari's own captures (the harness's `zone-*.jsonl`) were never read with the same tools as retail's |
| `cast_aims.json` built once from the captures of the time | Captures added later (The Whorleater's three) were never added. 1864, 1859 and 1877 were aimed wrong |
| Delays measured from the wrong moment (the director's spawn rather than the client getting it) | Nothing compared the same gap on both sides |

The fix is a tool that reads every NPC's packets the same way from both kinds of capture. A test then makes each
territory's timelines agree with what it read. The procedure below makes using it the only way to the next step.

## The tool: `questkit npc-audit`

`tools/questkit/questkit/npc_audit.py`. For one TerritoryType, it reads every visit in the captures given, packet by
packet, and stores facts by BNpcBase. The facts are numbers only and go in `questkit/data/npc_facts/<territory>.json`.
For each base they hold:

* its lives, and how many of them sent an ActorMove (`moved`) or faced more than one way between two of the
  director's ActorSetPos (`turned`);
* each action: how many times it was used, which packets carried it, its animation locks, whom its animation played
  on (`self`, `other`, `ground`), its cast bar, and how many times the NPC moved inside its lock (`early`: an
  ActorMove more than 0.3 s after it and before the lock ran out);
* its auto-attack: the seconds between two, from the pull to the first, and from each other action to the next swing;
* each ActorControl category: how many per life, the parameters seen, and the seconds from its spawn;
* SetTargets per minute of its fight;
* the cutscenes its director played after the opening (`scenes`, since 2026-12-25, the five territories at hand: 377, 1040,
  1043, 1046, 1062), which the script must name;
* its ActorMoves by speed byte (`speeds`, since 2026-12-25; only the ten territories whose captures were at hand then have
  them: 225, 226, 227, 233, 377, 410, 1040, 1043, 1046 and 1062. The rest get them when their facts are made again.)

Players' pets and chocobos are left out (SpawnNpc's owner.)

Run it as:

```
python3 tools/questkit npc-audit <territory> <every retail capture of it>   # (re)make the facts
python3 tools/questkit npc-audit <territory> --write --aims                 # settle the timelines and cast_aims.json from them
python3 tools/questkit npc-audit <territory> --script <cfc_N.lua>           # what's still different
python3 tools/questkit npc-audit <territory> --run zone-…-ClientId2.jsonl   # one of Bob's runs against retail
```

How a dungeon's enemies walk about while idle is another tool's, with the same captures (2026-12-31):

```
python3 tools/questkit idle-walks <territory> <every retail capture of it> --write   # `wanders`, `patrol` and homes, into the drop-in
```

`npc-audit --write` puts into the timelines what the facts settle: steady locks (none over 20 s: a scene's), `fixed`, `run_speed`
(nine moves in ten but its walks at one speed, eight at the least), and the
auto-attack clock with its `first` and `after` (not a wait longer than the action's lock and a swing's: a phase).
Review the diff, kind by kind. `--aims` puts each action's animation target into `cast_aims.json`, which the
server uses for both casts and uncast effects (`action::animation_shown_on`). The audit itself reports:

* for timelines: never moved but not `fixed` (or the reverse), a lock that differs or is missing, an auto-attack
  clock that differs, an action retail used that neither the timeline nor the script uses, a base with no timeline;
* for the director (since 2026-12-31; the script by `DUTY_SCRIPTS`, or `--script`): an ActorControl retail had an NPC send that
  the script never names (but for those the server sends of itself, `ENGINE_CONTROLS`), and a helper the drop-in makes an enemy
  to be hit (spawned unseen, never fought on retail). Ifrit's doubles came without the 414 that shows them, though it was in
  every capture, and his Sear helper was killed by the party (Bob's marks of 2026-12-31): nothing had said either. Run over
  every duty at once it found the Howling Eye's plumes and monoliths (31), Garuda's sisters' tethers (47), Castrum Meridianum's
  last boss (70), Cape Westwind's (47) and Sastasha's captain and dog in the cove (37), all built the same day. The tests run it
  for every duty; a new one goes in `DUTY_SCRIPTS`;
* for aims: an action not aimed as retail aimed it;
* **by eye, for every add** (it says nothing of these; since 2026-12-31): when it first moves, whom it runs at, whether a hit or
  a Provoke turns it, and where the boss stood as it came. The razor plumes' were all in the captures, and wrong here;
* for a run (`--run`): moving or turning where retail didn't, another lock, another aim, a cast bar that differs or is
  missing, actions never used, ActorControls retail never sent (or sent and Kawari didn't), an Appear's delay from
  the spawn, SetTarget churn, the auto-attack cadence and first swing, and (2026-12-12) how many each use of an
  action landed on, outside retail's least and most (`landed`), and swings far fewer beside its other actions than
  retail's had.

What's still different on purpose goes in `tools/questkit/npc_audit_known.json` by territory, word for word, as
duty-sim's `known.json` does. questkit's tests hold every facts file to its timelines
(`test_every_territorys_timelines_hold_to_retails_facts`). A timeline edit that breaks a fact fails CI.

## The procedure

For every new duty, and for every change to one:

1. **Gather every capture of it.** Look the territory up in `kawari-diagnostics/notes/captures.json`, which
   registers what every capture holds. Get the captures from the release (`chronofoil.zip`), Connor's, and any Bob
   has attached in the chat. Check the chat before asking Bob for any.
2. **Make the facts:** `npc-audit <territory> <captures…>`. With fewer than three pulls, say so in the duty's
   page: one pull doesn't show what varies.
3. **Make the director's fixtures:** `chronofoil --battle` and `duty-sim --make`, as before (`testing.md`).
4. **Write the timelines and the script from the facts, not from memory or a summary.**
   * `npc-audit --write --aims`.
   * Then go through the facts file base by base. Every action, every ActorControl category and every delay in it is
     either built (timeline, script, engine) or listed in `known-issues.md` with why it can't be built yet.
   * A mechanic missing from the engine is built in the engine as a reusable piece (`overview.md`), with a
     `bundle_tests.rs` test. Recent examples: the auto-attack clock, dying actions, appearing without a fade.
5. **Measure each timing the way retail's was measured.** Take the median of every pull, and note its range in the
   comment ("2.27 s, 2.27 to 2.28, fourteen times"). Measure from the same packet on both sides: from the
   SpawnNpc the client got, not from the director's call; from the effect, not the cast's start. A guess is called a
   guess in the comment and in `known-issues.md`.
6. **Clean before Bob plays:**
   * `npc-audit <territory> --script …` has no new findings;
   * `duty-sim` passes (since 2026-12-31 it also fails a helper told to cast while its last action still holds it: the server
     has it wait, so its cast comes late; `Dungeon:freeHelper` picks one that's free);
   * questkit's tests pass, and the `cargo test` additions too.

   The duty's page in `dungeons.md` says what was checked and against which captures.
7. **After every run of Bob's,** first make sure it was of the build you think: `/dashboard/harness/status`'s
   `server.runs_active_build` true and `build.active` the commit with the change (ControlPanel 2.38.1). If not, the run
   is of another build: tell Bob, and don't fix from it what that build doesn't have (2026-12-11: his two runs were of
   `0f066cb0e`, an install of `c1776d858` having failed to build its image). Then read his server capture through the
   harness (`/dashboard/harness/captures/<file>`) and run `npc-audit <territory> --run <it>`, before reading his notes.
   Each finding is fixed or listed. Bob shouldn't have to report anything the audit shows. Then every action the
   run used is read against retail's own packets for whom it landed on and with what (the effect entries), not only
   that it was used: on 2026-12-12 the barge's knock had gone out twice naming no one but its knocker, and the head
   had swung once, in a run the audit of the day passed. A finding that depends on
   what the run reached (ActorControl 15 needs a caster dying mid-cast; a death control needs a death) is weighed
   against the run, not dismissed.
8. **New captures of a territory remake its facts** (step 2). If the facts change, the audit fails until the
   timelines agree again.

## What the audit doesn't see yet

* Positions: where an NPC was put, the party's positions, hitboxes and reach. ActorSetPos coordinates are compared
  in the duty's page by hand, from the captures.
* The director's own events (talk, music, timelines, spawns): those are duty-sim's, with its 3 s default allowance.
  Give a fixture's events their own allowance (`tolerances`) where retail's runs agree more closely.
* Which special a boss picks when retail's runs disagree: listed in `known-issues.md` with the counts.

## Done with it so far

* 2026-12-10: The Whorleater (Hard) (281). Everything above was built, and its audit is clean.
* 2026-12-10, the first sweep: the 42 territories with a timeline and a capture at hand. It wrote locks in 125
  timelines, `fixed` on 12 bases, nine auto-attack clocks and 105 aims. What's left is in `known-issues.md`
  ("What `npc-audit` still finds"). Most quest battles have one capture, so their NPCs get settled facts only where
  three uses or more agree.
* The captures registered in `kawari-diagnostics/notes/captures.json` but not in the release's `chronofoil.zip`
  (109 of 151 on 2026-12-10, most of the dungeons' runs among them) were left out of the first sweep: most of its
  territories' facts came from one capture.
* 2026-12-11: every territory's facts remade from every capture Bob attached (his and Connor's, 208 captures; 3 to 7
  runs of most dungeons where the first sweep had one). Of what the first sweep wrote, two values the fuller facts no
  longer settle went back to what they were before it (Helper_9020's locks for 49700 and 49712; Shade_942's clock);
  the rest held. What the fuller facts settle anew was held back at first (Bob: "without disrupting other dungeons"),
  then written to every duty the same night at his word ("apply what duty fixes you have noticed across all the
  duties carefully"): locks in 72 more timelines, 13 `fixed`, ten clocks, five aims, and 16 new timelines for
  trash that had none (Sastasha's, the Tam-Tara Deepcroft's 1352). Three rules came of looking at each kind before
  writing it, and are `--write`'s now:
  * a wait for a swing longer than the action's lock and one swing's wait is a phase of the fight, not the clock's
    (`clocks_gap`): the audit names it and it stays out of `auto_attack.after`;
  * a lock over 20 s is a scene's, and isn't written (the server keeps an NPC standing through its lock);
  * a clock that would say only the default's 3 s isn't written.
  And two of the audit's: an action a timeline has only a lock or an amount for isn't one it uses, and an NPC with no
  timeline that only swung 870 (Default.json's) or did what its script names needs none. Bob's runs before this were
  all of `0f066cb0e` (ControlPanel, "An install whose image wasn't built"): no duty has been played with either
  sweep's values yet, so a run that looks wrong is read with `npc-audit <territory> --run` first.
* 2026-12-15: The Striking Tree (Hard) (374), from one capture's two pulls (a36714ff). Its facts made, its timelines
  written from them (`--write --aims`: the locks, seven aims; no clock, his being the default's 3 s), every action
  and control in them built but the helpers' 2614 ([Known issues](known-issues.md)). Fewer than three pulls: the
  duty's page says which things one pull alone showed. The same day, two more captures (13db7328, c121cda7: four
  pulls): the facts remade, and what the first run alone had wrong put right: the arbiters' spots (two sets, not the
  two pulls' mean), the last arbiter's casts (no 2283), and what his judgment goes by (the helpers' 2614, which the
  first build had left unplayed as an action with no effect.) An action nothing explains is a finding to run down,
  not a known issue.
* 2026-12-15: quest battle 89 (territory 379), from the one capture of it (440a1109, one pull). Its facts made,
  `--write --aims` (two aims: 28 and 30 on himself), the audit clean; every action and control in the facts is in
  the script or the timelines, or in `known-issues.md` (status 3870, what 1098 and 1056 do.) One pull: the duty's
  page says so, and every mark is one sighting.
  The same day, two more captures (7e2f73f6, 77411363: three pulls, a Paladin and a White Mage after the Summoner).
  What one pull had wrong: two of the three yells' clock (taken for his standing down's, which had happened to come
  first), the win (as he fell: it waits for both), his last two lines' marks, the second's heal mark, and 1098 (it
  had landed on no one). A mark between two samples of one pull is a guess, and was written down as one; the
  yells' clock wasn't seen to be one. With one pull, an event that follows another by a round number may be on an
  earlier clock: say so.
* 2026-12-23: Snowcloak (1062), from one capture (44b21690) and a guide, then the same day from two more (ae9f13ce,
  7cf9b2be): twelve pulls of its bosses in all. Its facts remade, its timelines written from them (`--write --aims`), its
  audit clean each time. What one run had wrong is a table on the [duty's page](dungeons.md#what-the-second-and-third-runs-changed-2026-12-23):
  most of it was a rule taken for chance (which snowballs, which shards) or chance taken for a rule (the bomb), which no
  single run can tell apart.
* 2026-12-24: The Akh Afah Amphitheatre (Hard) (377), from one capture's one pull (d47efb6a) and a guide. Its facts made,
  its timelines written by hand from them, `--aims` (eight), the audit clean, every action and control in the facts in the script. What
  the guide has and the pull doesn't is a table on the [duty's page](dungeons.md#the-akh-afah-amphitheatre-hard), each
  marked a guess. The freeze's ticks led to a fault in every duty: an area an NPC casts on itself ticked on nobody.
* 2026-12-25: The Akh Afah Amphitheatre (Hard) again, with two more captures (0053823a, 6064cd09). One pull had made
  a clock of what is her health: set beside each other, **with her health at every move**, three pulls gave the thresholds (one
  move more just above, none just below) and one list of moves per weapon. The action taken for the wipe (2460) is an ordinary
  one. So: a boss read from one pull is a clock until a second pull says otherwise; read the second before
  playing the first.
* 2026-12-27: quest battles 157 (territory 666, **two pulls, one lost**) and 161 (territory 668, **one pull**), both from
  Bob's capture 5f05f877 and both audits clean with their scripts (`--script questbattle/157.lua`.) Fewer than three
  pulls each: what one sighting can't settle is in `known-issues.md`.
  The same day, quest battle 25 (territory 262), from its two captures (0cafbf61, e0ec7ded): **two pulls**, the audit clean. The
  second was won with other gaps between the falls, and showed the first's "2 s after the last one falls" for what it was, one
  case of a rule all the other battles' wins then confirmed: a wait that fits one run is held up to every battle at hand.
* 2026-12-30: the three hard trials, The Bowl of Embers, The Navel and The Howling Eye (Hard) (292, 293, 294), from Bob's captures
  f7428381, 4e6e5a6c and 1fe61bf6: **two pulls of Titan and of Garuda, four of Ifrit (one left)**, the audits clean with their scripts.
  The third capture, two players unsynced and slow on purpose, settled nearly every guess the first pulls had left: what
  comes round again, what's left standing, what a stun does. So: a fight's fast clear says what it begins with; ask for
  a slow one for the rest. What neither shows is in `known-issues.md`.
  The same day a third run of each (c7913fc7) came after the scripts were done. All ten runs passed duty-sim in the end, but
  only holding **every action** of the script beside retail's, not the events alone, showed what was off; and two thresholds
  had been read from the health at which something was *seen* to begin instead of when the boss was last free to begin it
  (85 and 89 % for what is 90). So: a threshold is looked for at the end of the lock before, in every pull; and an amount is
  a guess until someone without a barrier has taken it.

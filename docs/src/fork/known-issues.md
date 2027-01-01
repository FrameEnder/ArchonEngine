# Known issues and gaps

What is known to be missing, approximated or wrong in the fork. Remove an entry in the same commit that fixes it, and
add one when something is found.

## The three hard trials (2026-12-30, unplayed)

The Bowl of Embers, The Navel and The Howling Eye (Hard) ([Dungeons](dungeons.md#the-three-hard-trials)), from three pulls
each of Titan and Garuda and four of Ifrit to the end. **Guesses**, each marked where it stands in `content/cfc_59.lua`, `cfc_60.lua` or
`cfc_61.lua`:

* **Ifrit**: the second part's order after
  the first Crimson Cyclone and the Eruption after it (the guides'); that Hellfire with one or two nails standing is as hard as
  with three (10.7 times, by what a Paladin took through his block; a level 80 Sage took half that); the last part's step where every plume goes but those behind him, and what follows it. The nails' first Eruption came 0.8 s sooner in one of four (13.4 s here).
* **Titan**: Earthen Fury with the Heart whole (twenty times as hard, at 62.8 s: Cactbot's time, the guides' "everyone dies"); that a
  leap waits for boulders still coming down; which way round the lines of boulders lie in the two orientations not seen; the diamond's
  inner ring in the last part; the end of the last part's loop (Cactbot's); the floor's edge (25, 23, 20 and 15 yalms: Boss Mod's); how
  far down one is lost (30 yalms; 25 to 42 seen); that everyone gaoled brings the rest 5 s forward (seen once). His first Rock
  Buster didn't come in one of three pulls; it always does here.
* **Garuda**: that her order goes round every 60.3 s; what she does from 10 s after Mistral Shriek, and that the song part comes again;
  Aerial Blast with none, two or three monoliths standing (4.2, 2.6 and 1.8 times; four and one were seen); that the rounds after the
  second are the second's, and her sisters do the same in them, the red tether going from one to the other each time (seen once.)
* **All three**: which other weapons are in the coffers (two openings of each were recorded, every item on the wiki's lists; the rest are the lists').

**Not known**: what ActorControls 30, 31 and 415 tell the client (all sent as retail sent them; 414 shows and hides, 47 takes a
tether away.)

**After Bob's run of the Bowl of Embers of 2026-12-31** (his two marks), unplayed: the doubles' being seen, all eight plumes at
once, and Sear going on to the end (its helper can't be hit any more.) His capture was read by eye, not with `npc-audit --run`:
the file couldn't be brought over from the harness.

**After Bob's runs of the Howling Eye (Hard) and the Navel (Hard) of 2026-12-31** (his four marks), unplayed: the plumes standing and
running to their monoliths, Garuda kept at the north till they're off, and the bots on her second sister. Read by eye as well.

**After Bob's clear of the Navel (Hard) of 2027-01-01** (three marks: nine of his bots' deaths), unplayed: everyone but the
tank out of Titan's front, and the rest of [that table](party-bots.md#in-front-of-a-boss-stands-its-tank-alone-2027-01-01). It
changes how the bots stand at every boss, and how near every enemy with a hitbox over 2.5 yalms comes. Retail's second tank stood
in front with the first in both pulls and took the busters too; the bots' stands beside.

**After Bob's mark in the Navel (Hard) of 2027-01-01**: the party came in alive on retail's entrance spots
([Combat](combat.md#off-the-edge-serverbrinkrs), [Dungeons](dungeons.md#where-a-party-stands)). Hells' Kier's
and the Swallow's Compass's spots are two each, from a run with one other player: a fuller party's others stand in the diamond.

## The Rising Chorus and the Keeper of the Lake (2026-12-31, unplayed)

Quest 366's steps are retail's, from one run in two halves. The duty is from three runs
([Dungeons](dungeons.md#the-keeper-of-the-lake)). **Guesses**, each marked where it stands in `content/cfc_32.lua`:

* **Einhander**: that the line and the cannon are as likely from his third Screech on, and which tank he leaps to and which place has none (at
  random), and on which side of the line the party goes.
* **The gunship**: which of the eight spots a run starts from. 3392 hit nobody: its amount is 3482's.
* **Midgardsormr**: what comes after his second round (the two again; he fell there all three times), how often the mirages stand the other
  way about (one in five but for the attack round him; once of twelve seen), Antipathy a second time if the dragons stand longer than
  44 s (none here), and what a full gauge does (his Animadversion twenty times as hard, as the Praetorium's: about 5300 of 10000 was
  the most.)
* **Coffers**: three openings of most (two of 416 and 420): what else they hold isn't known. 419 wasn't there.
* 5072833's path back to its first point: all three runs pulled it before it came round. How often 3682 uses 2476 (once in three runs.)
* What ActorControl 49 tells the client (sent as retail did).

The first visit may have no navmesh till the server has made it: the enemies then walk straight at whom they're after, and
none wanders.

## Bob's marks of 2026-12-31 (unplayed)

* **The Scenario Guide** ([Quests](quests.md#scenario-guide)): which of several main scenario quests in the journal retail shows (the
  one shown stays, then the one the guide would name next, then the story's first), and that giving one up goes back to what's
  next, are guesses.
* **Company seals** missed before this aren't made up for by themselves: nothing records that they weren't given (`!seals`.)
* **Sastasha's captain and his dog** ([Dungeons](dungeons.md#sastasha)): what ActorControl 37 does isn't known. The dog doesn't trot
  after its captain while he fights (retail's did, a few yalms), and they wait in the cove even with nobody near.

## Quests 363 to 365 (2026-12-31, unplayed)

Their steps are retail's in all three captures. Guesses, for Bait and Switch's (364) four enemies: how often each uses its actions
past the first (they lived 6 to 26 s), 364's 722 and 866 (neither hit anyone: 153 and 365, from other level 50 enemies'
ratios) and all its level 26 amounts (Southern Thanalan's), 2844's 31 on anyone but a Paladin (216). What status 8 (476) does isn't known.
What the hired thug does after his player fell mid-fight wasn't seen: all four come anew, counted from none, as 1192's.

## The Starlight Celebration of 2026 (2026-12-29, unplayed)

From Bob's Chronofoil captures 0b3334f2 and 1e72789c ([Events](events.md#starlight-celebration-2026)). **Guesses:**

* **Getting off the sleigh** in the middle of the ride, leaving the zone or giving the quest up ends its effect, and Laurenssen
  (scene 60) or the sleigh beside him (61, an empty scene) puts you back on. Both characters rode to the end on retail; Bob got
  off here on 2026-12-29, and Laurenssen put him back on. By the client's
  script he has a line for a player without the effect; what the server does after it isn't seen.
* **The criers'** CustomTalk 973 plays scene 0 and nothing else: nobody spoke to them, and their script isn't dumped.
* **A quest's end below its level** (`events/quest/EndLevel.lua`) is retail's scene 0x8001 in every quest, from one time: a
  level 4 Beastmaster at the end of 5464. That it's the level and not the limited job, and that it's every quest, is a
  guess; none of 457 other quests' ends in the captures was below its level.
* **The way out** (2026-12-29) isn't in a capture: both characters left by the quest. Where it lands is the Warp's own pop range.
* Six other Warps have no pop range to be found in their territory's layout (131176, 131382, 131447, 131497,
  and those to 927 and 1074, which have no layout): old events', which nothing leads to now. They'd still land at 0, 0, 0.
* **The shop** (GilShop 263294) wasn't opened by either. What its items' StateRequired (90 and 100) asks isn't known.
* The bell didn't name two NPCs within its reach once (layouts 1146392 and 2217679). It names them here, which starts nothing.
* An event that's turned off while someone is in 1384 leaves them there; the way out still works.

## Beroald's attack off his body's centre (157, Bob's mark of 2026-12-29)

Not settled: which attack it was, and what the client drew ([Quest Battles](quest-battles.md)). The server's packets have every one
of his areas on his own spot and facing. The step and swing in one instant is put right since; whether it was that needs his next run.

## A job's soul crystal (2026-12-29, unplayed)

Putting a job's weapon on with its crystal nowhere to be found (thrown away) still makes them that job without it, with a warning in
the log: retail's answer wasn't captured. That the chest is looked in before the bags is a guess (no capture had the crystal in both.)

## Every enemy's first use of an action (2026-12-29, unplayed)

39 kinds of enemy whose every action waits for a time in the fight (`first_uses` or `not_before` on all of a rotation's
entries) never used any of them until now ([Combat](combat.md#class-rotations-serverrotationrs)): ten kinds in Sastasha, and some in Copperbell,
the Tam-Tara, Brayflox's Longstop, the Stone Vigil, Haukke Manor, Castrum Meridianum, the Praetorium, FATE 555, a few quest
battles and quests' enemies. **They hit harder than they have been**: their actions are retail's, at retail's times, but Bob
has only ever fought them without.

## Cutscenes seen before 2026-12-29

They were kept by their Cutscene row, where the game's list goes by CutsceneWorkIndex ([Quests](quests.md#cutscenes-seen)). The two
are the same up to 527; a later one seen until then stands for another in the list, or none, and is only put right by seeing it
again. Nothing tells such a list from one imported from retail, so they're left.

## Client triggers answered (2026-12-28, unplayed)

* InFlight, Swimming, the group pose's status, an accessory put away, a quest abandoned from the journal and the Timers
  window's answers ([Travel](travel.md#flight-swimming-and-getting-off),
  [Windows](character-windows.md#timers-retainers-the-camera-and-delivery-clients)) are retail's, untried here. **Look at
  flight first**: if the condition should ever stay on after landing, the client would think itself in the air.
* Still unknown: 428 `[a, b]` (retail: ActorControlSelf 580 `[a, b]` and an EventFinish of 0x000B00CA, four times), 404
  and 402 (the free company chest's containers), 315, 422, 611 (a mounting-prohibited area's edge), 2010, 2253 (Triple
  Triad's or mahjong's), 3100 at login. Those Bob's client sends that retail never answered: 105, 441, 449, 507, 831, 1201.
  1128 and 1144 (housing) aren't in a capture.

## The Rogue, the first hunts and Axe in the Stone again (2026-12-27, unplayed)

From Bob's Chronofoil capture e0ec7ded: 101, 102, 104, 312 and 346, each once, and 313 with quest battle 25 a second time
([Quest Battles](quest-battles.md#quest-battle-25--axe-in-the-stone-contentquestbattle25lua)).

* **The marauder's ring** after 37 (his sixth) wasn't seen: from the start again, a guess. He went back and forth between
  the third wave's two big ones, which nothing in two runs explains: here he stays on one.
* **The conjurer's Cure for her allies** (under 50 %) is a guess: none was under 92 %. She passed one over with you at 62 %.
* **The big ones' 567** came 8.4 s apart on the conjurer and 6.4 on the marauder: here either on both.
* **The rocks' word when talked to** (313) is the client script's; no run has it.
* **Battle 14** still has a wait of its own before its win (it isn't on the library); its second run's came 0.7 s sooner.

## The crafters', the Pugilist's and the first hand-in quests (2026-12-27, unplayed)

From Bob's Chronofoil capture df31880a, 24 quests, each once. What it doesn't show:

* What makes 20388 and 20389 (2559's and 2576's rewards) come in high quality, as they did for both characters: the Quest
  sheet marks only rewards to pick from. They're listed (`RECORDED_HQ_REWARDS`.)
* The trades of 74, 108, 460, 461, 735, 736, 1460 and 3018 send NpcTradeTaken by the rule the other 227 follow; no capture
  of them was at hand.

## Bonuses on EXP (2026-12-27, untested in game)

[Combat](combat.md#bonuses-on-exp) has what's built. What isn't, or isn't seen:

* **EXP Bonus** (status 1050, a party with a mentor, a new adventurer or a returner): kills showed 100 % more with it and
  FATEs 50 %, in three captures of a White Mage at 87. The party's share of the EXP isn't worked out, so its numbers aren't
  either, and nothing here gives the status.
* The Armoury Bonus from level 90 (half as much) is the Console Games Wiki's; no capture has a lower class there.
* The outfits from the online store that give 30 % up to level 30 as a full set aren't known to the server, and of the twelve
  single items eight are by their descriptions alone.
* A FATE's EXP with worn EXP gear was seen once (without the gear's bonus.)
* 13 turn-ins of Connor's Conjurer at 48 (e834e436) had 19 to 77 % on them, by no bonus above, and four kills of his at 45
  25 % more than theirs.
* A Palace of the Dead floor set's EXP had the Armoury Bonus and no rested part (612b5f0f); this branch gives none there.

## The Samurai and Red Mage quests, and battles 157 and 161 (2026-12-27, unplayed)

From Bob's Chronofoil captures 5f05f877, df31880a and 60bb0f75 (three characters; 218, 219 and 3193 by the first alone):
quests 218, 219, 2559, 2560, 2576, 2577 and 3193, quest battle 157 four times (one lost) and 161 four times (one lost)
([Quest Battles](quest-battles.md#quest-battle-157--master-musosai-contentquestbattle157lua)).

**Guesses**, each marked where it stands in the battles' scripts, timelines or actions:

* **157.** (Its fight was seen by Bob on 2026-12-29: Beroald's areas on the ground are shown since.) Talk 111 is Tenka Goken's (no run used it.) 9507 comes at 60 % of his health (at 58 % and less, not at 63.)
  Beroald's health stays at 1 till Musosai fells him (4 % was the least.) His shouts and the 2 s more of his waits are drawn
  at random, as often as they came. What 9503 and 9504 do to you: neither ever hit, 9501's amount stands in. That status 53
  (the axes') leaves magic alone.
* **161.** Talk 90 comes at 80 and 80, as 94 did (not at 70 and 73); 91 and 95 at 30 apart (24 was the most, and nothing was
  said.) That the first two waves' next comes at all but one, not at the imps down: the one left was the thaumaturge all
  eight times. X'rhun's fall loses it, with talk 97. The summoner killed before his call is done brings the hound all the
  same. Whom X'rhun turns to next, but for which kind first (the nearest.) What the thaumaturges of the valley (6781) would
  do to you.
* What makes X'rhun begin again after 7876 (eight times in 28) isn't known: neither where he stood, anyone's health nor the
  mana tells them apart. It's drawn.

**Not known or not built:**

* What ActorControl 31, 82 (31047 to 31049, 30066, 30078: no rows of the ActionTimeline sheet) and the director's
  0x10000001 `[142]` do. They're sent as retail's.
* What talk 129 (157) is for: the lost pull never showed it.
* Statuses 438 and 572 between NPCs count only where both have them now; no other status does
  ([Combat](combat.md), "Statuses counted between NPCs").

## Quests 86 to 89 and quest battle 101 (2026-12-25, unplayed)

From Bob's Chronofoil captures 5458beb9, 7c9fbc6d, 2541c877 and 19a5a856. All of it follows retail's three wins
([Quest Battles](quest-battles.md#quest-battle-101--the-reason-roaille-contentquestbattle101lua)); what they don't show:

* **Losing.** No run lost. You falling loses it, as everywhere; so does the captain (BNpcBase 3494) here, a guess: he was
  never under 38 %. The conjurer, the lancer and the third gladiator fell in one run and it went on.
* **What the other five say as they fall** (the archer, the pugilist, the thaumaturge and the two who are seized):
  nothing here.
* **What these would do to the player**, who was never hit by them: 1098 (3502), 866 and 91 (3503), 97 (3504), anything of
  3506's, 1204 (3507), 525 and 526 (3508), 534, 535 and 537 (3510). Their timelines have what they did to NPCs, less by as
  much as the same NPC's auto-attack was (0.45 to 0.71.) A guess.
* **What EObj 2004967 does**, there from 0.4 s after the first ninja's 3207 to the end: nothing was seen to come of it.
* **What moves the Rising Stones to layer key 105607**: it was first seen with 87 at 255, and nothing was captured there
  between 84's offer and then, so it could be 84's or 86's end.
* **The statuses these give that do nothing yet**: 158, 3285, 65, 489 and 500 (the last two are in the ninjas' recorded
  amounts and swings.)

## How fast enemies run (2026-12-25)

* `run_speed` is in the timelines whose moves settled it, in seven territories (the Stone Vigil's four since 2026-12-30); everyone else's runs at 6 yalms a second, retail's
  most common, until their territories' facts are made again from their captures (release `1`).
* Snowcloak's 3353 moved at 3 and at 6 by turns: left at 6, when it does which isn't known.

## The Akh Afah Amphitheatre (Hard) (2026-12-24; cleared once, 2026-12-25)

From three pulls (Bob's Chronofoil captures d47efb6a, 0053823a and 6064cd09) and a guide
([Dungeons](dungeons.md#the-akh-afah-amphitheatre-hard)).

**Guesses**, each marked where it stands in `content/cfc_79.lua` or its action's script:

* That the first weapon ends at 85 % (it ended at 82.6, 76.3 and 81.4), and 95 % rather than three auto-attacks for its start.
* What a slow party sees: a weapon's moves begin again when they run out, and between the circles and 75 % she only
  auto-attacks. No pull was slow enough.
* That the first weapon may be the sword (the guide's; the staff three times of three.)
* The end for a soldier left standing: that it's 2442, a hundred times as hard.
* The frozen edge: where it begins (19 yalms from the middle), the 1.5 s to the boulder, its 6000 HP, and that it's
  BNpcBase 3103 (it shares the model of Titan's gaol in another variant, and stands among Shiva's rows.) Its Deep Freeze
  has no ticks here.
* What 2465 does as it lands, when the last weapon goes, and then the round again from 2461.
* Whom 2442 is aimed at (one at random here: a healer, a melee and a healer were seen.) It hits everyone either way.
* How the floor, its edge and the crystals are put back at a wipe.
* If she's far from the middle when she's to call her soldiers (over 6.6 yalms, not seen): that all of it waits for her.
* How far out she may be before her tank, a bot, brings her back (6.5 yalms; retail's players let her go 6.4.)

What was changed after Bob's second run (the freeze on the party and not on her, her staying unseen after it, the closing
cutscene, the duty's start, the EXP) hasn't been played since.

**Not built:** her waiting for a target out of reach: an auto-attack that waits holds the next move back on retail, and here
only its own 1.5 s. In 6064cd09 she took her weapon with the soldiers 4.2 s after the auto-attack before it, not 2.1: why
isn't known. **For nothing shows it:** 2457 and 2467, two more actions of hers the sheet has (a 20-yalm area on the
ground; one of the frozen floor's), her lines 2294 and 2298, and what the eight helpers of BNpcBase 3107 are for.

## Snowcloak and The Path of the Righteous (2026-12-23; played to the last boss)

From three runs of Bob's (44b21690, ae9f13ce, 7cf9b2be) and a guide ([Dungeons](dungeons.md#snowcloak)).

**Guesses**, each marked where it stands in `content/cfc_27.lua` or its action's script:

* The first boss's bomb was broken within 4 s in all three, so when it goes off (20 s) and what it does are guesses.
* The health his Tundra comes at: 40 % here; anything from 38 to about 75 % fits the runs, and the guide says 30.
* That his first Cold Wave is three picks that can fall on the same one (it fell on two, three and one).
* How soon the ice round the room freezes someone again (3 s). Deep Freeze at the fourth Frozen is the guide's.
* Whether the second boss's first six can start anywhere but the second or third ball; what the last boss's shards do
  after the third time (no fight lasted). Which shard doesn't glow is any of the four; the first never was, in eight.
* What 3098, 3258 and 3261 do to someone they hit (none did); 331, 3259, 575, 936 and 29593 are from one to three hits.
* The shortcut's first spot; the healer's corner when the fourth snowball is the large one; the tank's shelter when the
  first shards are at the corners.
* 3156's `npcs` amount is the members' but the tank's, who took 113 where the others took 280.

**Not built**: the walks of 3359, 3385 and the aevises before they're fought; the members' 25136, 29291, 29294 to 29297,
29763, 29777 and 29778, as in the other sets.

**Not known**: why retail sent none of the usual wipe events in this duty's seven wipes; why Tundra came 3 s later in
44b21690.

**Bob's two runs** (2026-12-23; [Dungeons](dungeons.md#bobs-second-run-2026-12-23)): what he marked is fixed and unplayed: the
reset, the cave's enemies coming in, the bots behind the shards and stepping aside for the Snow Drift. Neither run has been
read whole with `npc-audit --run` (their captures are on his server.) Not cleared yet, so the end isn't seen.

**Keys and doors, 2026-12-09 to 12-23**: no dungeon's did anything in those builds (the same fault). Each dungeon's script
is as it was before; Snowcloak's have been used since, and the others' are run in the tests
([Testing](testing.md#every-script-on-the-server-itself)).

**The second wind** ([Party NPCs](party-npcs.md#the-second-wind)) is every Duty Support duty's, and unplayed too.

## The Path Infernal: quests 4796 to 4798 and duty 959 (2026-12-06)

Bob's Chronofoil capture d9454551 ("another event to include this is story with a trial/dungeon at the end") and his
dumps of the three quests ([Events](events.md#the-path-infernal)).

* **The duty is built and unplayed** (`content/questbattle/5066.lua`; [Quest battles](quest-battles.md)). It matches
  the capture's five runs in the simulator, which can't say whether the client takes it. What to watch for in game:
  the two duty actions on the duty bar and 33997 turning into 34515 after a dodge (statuses 3709, 3710 and 3711 and
  ActorControl 1543 are sent as retail's; what makes the client swap the action isn't known); the first quick time
  event's object being usable only when it should be (nothing is sent for it before ActorControl 106 `[0]`, as
  retail); the walk (WalkInEvent) and both events' prompts; the gauge (ContentGauge 76); the enemy standing where
  its leaps put it.
* **Guessed in the duty** (never seen on retail): what fourteen of the helpers' attacks take (each dodged or stepped
  out of every time: 1800 or a like attack's, `Helper_9020.json`); a quick time event failed or unanswered (given up
  on after 15 s as if won; the first waits for its object to be taken however long that is); the gauge full after 80 s (the enemy's 35080 comes as if the four had fallen); more of
  the six spots while the four stand (two sets only); 35083's spots from its fourth use (the second's and third's turn
  about); the ally's 36255 again every 15 s while any of the four stands; the ally at 0 health (he stops at 1); 35082's
  damage growing with the gauge (2703 and 4944 whatever it shows). The ally's own NpcYells with his attacks (16238,
  16239, 16241 to 16243, 16246: thirty in the clear, after no one action of his every time) aren't said. Retail's
  ActorControl 701 `[598]` to the player (eight in the clear, `[563]` once) isn't sent: what it is isn't known.
* The quests are unplayed. Scenes the client has that retail didn't play in the capture aren't answered: 4796's 8;
  4797's 6, 9, 12, 16, 19, 20; 4798's 6, 9, 10, 12, 13, 17 to 20.
* ClientTrigger 833 `[quest, 5]` (the client's walking companion starting) has no name and no answer.
* When retail began this run of the event isn't known (`retail_start` null).

## The journal mid-session (2026-12-13)

* The GM commands that complete or reset every quest send the whole journal (`QuestActiveList`) mid-session, which
  the client doesn't take over a slot that holds another quest ([Quests](quests.md), "Journal slots stay put"): the
  journal can be stale after them until the next login.
* What retail does with what a quest gave when it's abandoned isn't known: it stays in the bags here.

## What `npc-audit` still finds (2026-12-11)

`questkit npc-audit` ([Building a Duty from Captures](duty-procedure.md)) was run over the 42 territories the fork
has both timelines and captures for. It wrote what retail's packets settle on their own:

* animation locks in 125 timelines;
* `fixed` on 12 bases: the shared helper 9020, the launchers, the Stone Vigil's helper, Haukke Manor's last boss's
  adds, the Praetorium's 14456, Porta Decumana's 14590, Toto-Rak's egg, quest battle 5061's orbs, shades and statues,
  quest battle 65's field generator, and quest battle 17's yodomi;
* auto-attack clocks where retail's weren't Kawari's. Castrum Meridianum's first boss, the Stone Vigil's second, the
  Porta Decumana's second, Haukke Manor's last and quest battle 5061's swing 2.05 to 2.32 s after their casts
  (5.03 after Haukke's 28643); Leviathan swings 3.21 s after 1867; quest battle 65's Wedge swings every 2.05 s
  (Sastasha's shades' 3.27 was taken back on 2026-12-11: five runs don't settle it);
* 105 actions' aims in `cast_aims.json`.

On 2026-12-11 the facts were remade from all 208 captures Bob attached (his and Connor's) and, at his word
("apply what duty fixes you have noticed across all the duties"), written to every duty: locks in 72 more timelines
(most of the Praetorium's, Porta Decumana's, Thornmarch (Hard)'s, Brayflox's and the trials' bosses among them),
`fixed` on 13 more bases (the Infernal Nail, the Praetorium's door, Porta Decumana's 14588 and 14591, Garuda's helper,
and those of quest battles 56, 59, 64, 86, 5061 and Trial by Wind that never moved, turned or struck anyone), ten
clocks (Ifrit swings 5.4 s after 458, Titan 5.75 s after 652, Porta Decumana's first boss 12.2 s after 28993 to
28995, quest battle 16's archer every 6.03 s...), five aims, and timelines for Sastasha's trash and the Tam-Tara
Deepcroft's 1352 ([Dungeons](dungeons.md), "Sastasha's trash"). None of it has been played.

What it didn't write is listed in `tools/questkit/npc_audit_known.json`:

* **Waits that are a phase, not the clock.** No swing for 98.56 s after quest battle 5061's boss's 29780, 11.08 s
  after the Praetorium's last boss's 28499 (lock 7.1) and 8.81 s after Cape Westwind's boss's 28866 (lock 2.1): longer
  than the action's lock and one swing's wait, so something else of the fight holds him (he's away, or a scene
  plays), which their directors time. If a run shows him swinging there, the director is what to change
  (`director:auto_attack_in`).
* **A scene's lock.** That same 29780 locks for 42.6 s as he goes away. The server keeps an NPC where it stands
  through a lock at no one, so `--write` leaves out any over 20 s; the packet's lock is 0.6 where retail's says 42.6.
* **Actions nobody uses**: the archers' 18190 in quest battles 60, 61 and 63 (uncast; what it does isn't read);
  1135 in quest battle 13 (four casts); 474 in quest battles 65 and 64; the Haukke Manor eye's 29710 (five casts,
  four landed.) Until 2026-12-11 an action with a lock in its timeline counted as used, which hid 1135 and 29710.
* Sastasha's 982's 865: two casts in 19 lives that reached no one, nothing to scale it by; not in its timeline.
* With one capture of a territory (most quest battles), a lock or a gap seen fewer than three times isn't settled.
  Those NPCs keep Kawari's defaults until more captures come.
* An NPC stands through the lock of an action it cast on itself. Retail's moved inside one now and then (quest
  battle 63's boss's 1286, one use in three; the Haukke eye's 514, one in four), never mostly; the facts count it
  (`early`) and the audit says so if a duty's NPC mostly does.

## Residential districts and Where the Heart Is (2026-12-16, unplayed)

Quests 1212 to 1214 and the districts' travel ([Travel](travel.md#residential-districts)), from one capture of Bob's
(b7cee495). Open:

* **A district's zone line** failed twice in play (no ZoneJump from the client) for want of ActorControlSelf 208,
  which is sent since `test-pending`'s next commit; not played again yet. What the server does with the ZoneJump's
  ward once it comes has never run in game.
* **Little of it has been played** (the Lavender Beds' skipper took Bob to a ward on `15ad6a3`), and the zone line's part (the menu at the line, the ward in ZoneJump, the landing
  from ward to ward) has no test: the test world has no zone layout to walk into.
* **Every Warp row, quest move and zone line now hides the character as retail does** (type 1: hidden; a zone line:
  type 3, fade 255) and has 0x08 to another territory. 3,123 retail PrepareZonings agree, but the client's side of
  it (that it shows the character again after a move within a zone) was only ever played for Teleport and Return.
* **A duty's and a quest battle's entry and exit send a PrepareZoning now**, at once before the zone change; retail's
  came 1.0 to 1.8 s before. The 0x8000 on the way out is the majority's (42 of 52), unexplained.
* **Type 1 with flag 0x01** (79 of 588 in retail): when isn't known; never set.
* **The aethernet** still goes as type 1 on `test-pending` (retail: 15, hidden 2, VFX 112); upstream's rework on
  `upstream-sync` sends 15.
* **Where a skipper or an aetheryte lands in a district** is upstream's single pop range, not retail's by route.
* **Teleport to an estate** (retail: type 4 with hidden 2 and VFX 112) isn't told from an ordinary Teleport.
* **Housing itself** (plots, houses, apartments) is upstream Kawari's, as far as it goes; the quests only open the way
  in.
* **Building an estate hall**: the answer the client waits for after the build (ActorControlSelf
  1005) and the entrance's spot from the HousingMapMarkerInfo sheet are unplayed. No retail capture has a hall being
  built, so the answer's place among the build's packets is Sapphire's, not retail's; that the sheet holds the spots
  retail stood its entrances at isn't checked against the sheet (no game data in a session), which is why a row
  outside its range's footprint is refused and logged. Upstream spawns an entrance at every plot; retail only where
  a hall stands (two to five in sight in capture b7cee495).
* **Furnishings** ([Housing](housing.md)) are kept from 2026-12-16 on, unplayed: what was placed before is lost
  (the items too; `//gm item <id>` gives one back). Dyes aren't kept or shown (upstream sends 0). An interior's lists
  and the slots past a plot's size (upstream's garden container has 50 slots for retail's 40, 60 or 80 entries) have
  no retail capture of an owner's to check against, nor has the garden block's size been read against the plots'
  sizes in the sheet. Tenants and free companies can't furnish (the owner alone).
* **The lottery** lets the only bidder win at once (upstream's; Bob, 2026-12-16: for a later date).
## Upstream through `0fe3f2e` (merged on `upstream-sync` on 2026-12-16, unplayed)

On `upstream-sync` only; `master` and `test-pending` are at `bbfdc78` until Bob has played it
([Upstream Merges](upstream.md#2026-12-16-upstream-through-0fe3f2e) has the list to play through). What's known to be
open:

* **Every warp goes through upstream's new path.** The fork's bytes for Teleport, Return, a ticket, a porter and the
  layer filter are kept by a test, but the paths around them (the offer to the party, the landing, the cost) were
  only compiled and unit-tested.
* **A scene's answer of three or four results is a return now.** The fork's Rust handlers keep getting it as before
  (`takes_returns_of_four_as_yields`); Lua scripts get it in `onReturn`. A fork script outside the quests whose
  `onYield` did the work for such an answer would stop working: none was found by reading them (only the
  aesthetician and the retainer vocate tell yields from returns, by yield IDs), and nothing but play shows it for
  sure. The real yields of four and eight results (700, 120), which the server never read before, reach `onYield`
  now: a script that was waiting on one starts answering.
* **Aethernet** warps as upstream has it; not set against a capture of Bob's.
* **The retainer vocate's tax rates** (upstream's) answer scene 7's yields with their own values; retail's nine
  numbers aren't read yet.
* **Upstream's housing, Triple Triad and UI event scenes** are new here and untouched.

## Quests 77, 78, 3886, 3887 and 82 (2026-12-23, unplayed)

From three runs of Bob's (captures b37aaead, 6b4e5909 and 34aed91c), all alike. What they don't show:

* **77's lancer (BNpcBase 3122)** lived 14 to 31 s: how often its Life Surge (83), Leg Sweep (82) and Feint (76) come again
  isn't known (every 60 s here). Its hitbox isn't recorded.
* **77's range walked into again after its enemies left** starts the count over, as retail did in 1192; no run of 77 did it.

## Quests 52, 53, 54, 57, 62, 69 and 74 (2026-12-16, unplayed)

The main scenario after 1460, from three captures of Bob's (d0ef9593, afa76146 and 2eedad55: a level 52 Summoner, a
level 51 Paladin and a level 53 White Mage; [Quests](quests.md)) and the client's scripts, with the community's
walkthroughs (consolegameswiki, thonky) as a second reading of the steps: they agree on every step, and say nothing
of numbers. None of it has been played on the server. The second and third runs settled that an area's enemies count
whichever falls (three orders, the same bytes) and what a range does when walked into again with its enemies out
(nothing: built, [Quests](quests.md#quest-spawned-enemies)); what's left:

* **53's areas in another order.** All three runs cleared them first, second, third. The script takes any order
  from the client's IsAcceptEvent (each area's counter and flag), and the bytes retail writes that way round weren't
  seen (`53-order.json` is the script's reading, not a recording). Whether the third area's second three wait for
  both of the first two or for one particular enemy isn't known either: in all three runs 5046037 fell, then 5046039,
  and they came then (the script waits for both).
* **The captive of 53 before his three guards are down.** The client lets him be talked to; nobody tried in three
  runs, and the script gives no answer until the three are counted.
* **A range walked into again after its enemies left** (the player fell) starts its count over in 53 and 74, as
  retail did for 1192's ambushes; nobody fell in these three runs.
* **The enemies' timelines.** Three runs each now (six to nine of each kind), and the level 50 amounts are the median
  over a Summoner's pet, a Paladin and a White Mage. BNpcBase 55 and 61 to 64 are also 125 open-world level 48
  spawns in Mor Dhona and Northern Thanalan: those take the same rotations, and the level 50 amounts as the nearest
  level's (no level 48 hit was recorded). Still guesses: how often 64's 403, 63's 55 and 57 and the 404s come (each
  once by an enemy that lived 8 to 45 s). 62's and 725's 866 came 10.3 to 10.5 s apart at level 50 (three gaps)
  against the 17.4 s of 725's level 30 ones, which the file keeps.
* **Other answers.** Declining an offer and closing a reward window are the pattern's; nothing else in these scripts
  asks the player anything. 74's hand-over was recorded three times, accepted each time.

## Quests 1453 to 1460 and quest battle 89 (2026-12-15, unplayed)

From three captures of Bob's (440a1109, 7e2f73f6, 77411363: a Summoner, a Paladin and a White Mage, level 50;
[Quests](quests.md), [Quest Battles](quest-battles.md#quest-battle-89--guardian-of-eorzea-contentquestbattle89lua)).
None of it has been played on the server. The second and third settled the battle's marks (70, 40, 25, 15 and 10 %),
that sequence 6 is timed and that the win waits for both; what's left:

* **Quest battle 89's stall was what the seven watching wore** (fixed in `d0effc4`; Bob, 2026-12-22: "it no longer
  crashes"). An event NPC's equipment was its NpcEquip row's alone; three of the seven were sent in nothing.
  Two earlier guesses, the map effects' set-up and the game festival in the ZoneInit, were real differences from
  retail and stay out, but weren't it. Still sent by retail and not by Kawari there: WeatherId, EventNotice2 (the
  duty's clock), and ActorControlSelf 17, 142, 143, 198, 199, 911, 924, 934, 943, 1207, 1208, 1530 and 1610.
* **Quest battles without the map effects' set-up**: one whose arena had a map effect the old "4" opened or cleared
  now starts as the territory's own default, as retail's does; none has been played since.
* **Quest battle 89's first, between his fixed points.** After a 1098 his 9, 11 and 21 came 2.6 to 6.6 s apart
  (the timeline has the middle); a second 1098 came 16.2 s after the last once, not in 21.6 s another time, and
  40.7 s after with his 30 and 1056 between. In his last stretch 12 and 1098 came in either order. His 17 (status
  74, once in three runs, 0.6 s after his 26) isn't played. Times after a cast are measured from its start; whether
  the timeline's `after` counts from there or from its landing (2.2 s later) wasn't checked.
* **Statuses with nothing behind them:** 158 (on him as 1098 lands), 293 and 294 (his 1056; his next 1098 was a
  1.16 s cast under them, which isn't played, and his three swings under them about 1.4 times his others: one
  run). 381 (his 26) is built since 2026-12-22: his swing lands twice. Whether the server's 168 (the second's 157)
  takes hits up as retail's did (a Stone for 0, the next for 79) wasn't checked. **The second's status 3870** on itself as its first
  attack landed (ActorControl 20, three of three) isn't given. **ActorControl 13** `[3, n]` from both (1800 once
  from him with his 26; 2400 down to 0 from the second as it cast: its MP, by the look) isn't sent.
* **In the first run he fell 0.9 s after his 30** with no hit on him in the capture, his status 82 0.2 s old; in
  the White Mage's it held for its 10 s. Whether the server's 82 stops damage over time wasn't checked.
* **The second's turns** are drawn by how often each attack was seen (nine casts); it used three in a row 2.6 s
  apart once, which `pace` 5.6 doesn't do. It did nothing for 20.8 s once (the White Mage's run; a Repose, by the
  look.)
* **A lost run** wasn't captured: your health at 0, sequence 0xFE and out, as every quest battle.
* **The quests' other answers.** The three runs took every step in the same order with the same answers: a reward
  window closed, an offer turned down, and 1457's and 1460's talks in another order aren't recorded
  (`questkit transcribe` counts them as retail did in that order.)
* **1454 and 1455** are finished with 1456 and have no script (journal genre 0; nobody plays them.)
* **1459's two enemies**: the caster's 141 came 5.2 to 8.1 s apart (`pace` 7); the other's 83 once in three
  fights (every 60 s here, a guess.)

## The Striking Tree (Hard) and Levin an Impression (2026-12-15; played 2026-12-22, no clear yet)

Built from three retail runs, four pulls: a wipe and three clears (Bob's Chronofoil captures a36714ff, 13db7328 and
c121cda7; [Dungeons](dungeons.md#the-striking-tree-hard)). Connor's twelve captures stop at its door. Not played on
the server. What the runs don't settle, and what isn't built:

* **His judgment past two 2614.** Its size goes by his helper's 2614 (none, one after the ninth 2283 landed on him,
  two after the thirteenth: 997, 1616, 32752). One pull each had one and two, so the ninth and the thirteenth are
  one sighting each beyond the first (the ninth came twice); a third 2614 (a seventeenth 2283?) was never seen and
  changes nothing here.
* **Invulnerable at 50 %** only with an arbiter standing (two pulls; the other two's arbiters fell first.) Whether he
  would be with none left isn't known.
* **Surge Protection** (517) ends Causality and lessens nothing of his that landed on its bearers. **Static
  Condensation** (513), for an orb taken under it, was seen once: how long it lasts wasn't seen (its bearer fell 5.6
  s after; 55 s here, Surge Protection's, The Scrub's guide having both last a minute), and the healing it lessens by
  the Status sheet isn't lessened. The guide has Surge Protection greatly reduce his lightning's damage: none of
  some 40 hits on its bearers was less, so it reduces nothing here.
* **A judgment with arbiters standing.** The guide has Increased Sentence shorten the time to it, and the party wipe
  if the three aren't down by then. In four pulls it only ever came as the last arbiter fell; here he waits for
  that, so a party that never fells them waits with him (invulnerable below 50 %). No capture times it.
* **His rounds past what was seen** repeat on the one repeat each showed: round 1 every 20.6 s, round 2 every 46.33
  s, round 3 every 62.2 s, rounds 4 and 5 every 49.63 s (seen twice).
* **When he's free** is worked out in the script from his casts and their locks (retail's rounds waited for them,
  eight times of 17); the server doesn't tell a director whether an NPC is mid-cast.
* **Which spots 2277 lands on** is at random among those with no orb; retail's choice isn't known. One volley of 37
  had a single 2277.
* **Which of the arbiters' two sets of spots**, and which of three for the one at 30 %, is at random; retail's first
  set came three times in four. Their 2282 is cast here at one of the party (retail's ActorCast named the arbiter
  itself, which had turned to them by ActorMove.)
* **Causality** has no end here but Surge Protection, a fall, or his, as on retail (seven pairs). Whom 2281 names is
  any two of the party.
* **Bob's run of 2026-12-22** (four pulls, no clear) was undone by Causality never ending and the tanks' spots
  ([Dungeons](dungeons.md#the-striking-tree-hard)); both rebuilt, not played again. What `npc-audit 374 --run`
  still shows of that run and isn't built: 2281's effect names no one (retail's named the two it ties, 7 uses);
  his first attack came 10.25 s after the pull (retail's with it); ActorControl 20 from him up to six times a life
  (retail's once: his 775); his ActorControls 2, 6, 14, 39 and 1509 never sent; an arbiter sent ActorControl 20
  `[248, 0]` and 4, which retail's never did. His helpers' 2614 didn't come in the run because no ninth 2283
  landed.
* **A player tied with a bot** is freed by the bot's three orbs; a player who takes orbs the runner was counting on
  leaves it waiting for the next storm's. **A bot tied still uses no action** until freed (retail's players went on
  at 600 an action; three of them fell to it), which with pairs freed in seconds costs little.
* The party's damage to him was 1337 to 2017 a second in that run to retail's 2323 and 2456 in its quick clears;
  how much of that was the tied bots standing idle isn't known until the next run.
* **A bot sent to free someone of Terror** is sent by the cast that gave it: the script isn't told when a hit ended
  it sooner, and may send one beside a member already free.
* **`stop_cast`'s CancelCast** for his helpers at his fall ends in 0 where retail's ended in 1 (`[541, 1, action,
  1]`). **Which CancelCast a dying caster sends** is by BNpcBase (`cast_cut_codes.json`); five bases in the captures
  sent both 540 and 541, so the true rule is the action's, and isn't known.
* **The duty's exit** is one spot (191.17, -31.44, -220.12); retail's three were within a yalm of each other
  (190.84 to 191.39, -219.14 to -220.12), facing -1.098 each time.
* **Levin an Impression (3885):** what the lieutenant and the three Scions say while the quest waits on someone else
  was never seen on retail (four runs): the client script's scenes in its own order, with a plain line's flags.
* **What Little Gods Are Made Of (1453)**, the next quest, isn't scripted.
* kawari-diagnostics' fact tables and `notes/captures.json` weren't remade with the captures of 2026-12-14 and 15.

## The Whorleater (Hard) (2026-12-09, unplayed)

Built from Bob's three runs (seven pulls), gone over against the wikis' pages, thonky.com's guide, The Scrub's guide
and the game's sheets ([Dungeons](dungeons.md#the-whorleater-hard)); played by Bob twice on 2026-12-10 (the first
with no fight at all, the second with Leviathan walking about: both fixed, Dungeons says how). His two runs of
2026-12-11 (harness captures `zone-1797020172-ClientId6`, `zone-1797021353-ClientId2`) were **not of these fixes**:
the ControlPanel had marked `c1776d858` active over an image build that failed, and the server ran `0f066cb0e`, from
before `1a75e63` (ControlPanel, "An install whose image wasn't built"; fixed in 2.38.1). His run of
2026-12-12 was the first of `1a75e63` to `9249800` ("better"; two marks, both built: [Dungeons](dungeons.md), "Bob's
run of 2026-12-12"). What that run's audit still shows and isn't built:

* Leviathan's parts and the Gyre Spumes send ActorControl 20 (GainEffect) for status 248, which retail's never sent
  in seven pulls (a status one of the party put on them: retail shows those by the action's EffectResult and the
  StatusEffectList alone). The same in any duty; not looked into.
* 1855, 1871, 1873 and some 1859 and 1877 carry 117 where retail's carry 101 in the damage entry's third byte (its
  kind and element): what the client shows differently for it isn't known.
* The Wavespine Sahagin send ActorControl 0 `[1, 1]` and 4 `[1]` (retail's never), not 15 `[540, 1]` (retail's
  did); the tail doesn't send 0 `[1, 1]` (retail's did.)
* 1855 caught seven once (retail's six at most): the bots don't leave its cone.
* The bots leave where 1860 will land from 2.5 s before it (`SLAM_HAZARD`): when retail's players set off isn't
  measured, only that they were out.
* A run that ends before his later parts says nothing of them: 1867 and 1868, 1864, 1861 and the south knock (1937)
  weren't reached on 2026-12-12 (125 s from the pull to the wipe.)

What none of the runs could say, guessed or left out:

* **Dropsy from a Hydro Shot puddle**: nobody stepped in one in the three runs. Which of the Status sheet's three
  Dropsies (272, 283, 289) it is, for how long and how much it takes are guesses (272, 15 s, 150 every 3 s.)
* **The wavetooth Sahagin's Dreadstorm**: never seen (each fell 18 to 25 s after it came). When it comes (26 s, then
  every 30), its amount, how long its puddle lies (32.9 s, Hydro Shot's) and its puddle's object (Hydro Shot's 2003504
  stands in) are guesses; Hysteria (296) for 10 s is Gamer Escape's. Whether the server makes a player with Hysteria
  run about isn't checked (the client may need the server to move them.) Its Dreadwash (1866, 40 yalms round it) is in
  the sheet but in no guide or run: left out.
* **What comes after the ultimate, past 45 s**: no pull lasted longer. The gyre spumes again a minute after he came up
  is a guess at the guide's "this continues as they repeat until he dies"; a fourth place to come up isn't known (the
  three he used come round in turn.)
* **How he begins after the ultimate**: Tidal Roar at 16.1 s or Aqua Breath at 18.3 to 20.4 s, three pulls each;
  nothing seen says which (`firstAfterUltimate` picks at random.)
* **Spinning Dive**: seen once, when the converter had been used 15 s before the ultimate; that it comes whenever the
  converter's barrier is gone as he goes under is a reading of one pull (2.1e's, used 1.1 s before, had none.) The
  director's 0x40000007 `[0, 1]` before it isn't understood (it came at the clear too, `[0, 0]` and `[1, 0]`.) The
  bots' way out of its line is a circle of 12 round the west half's middle (a hazard is a circle.)
* **The converter used with under 30 power** (and not wasted): never seen; here the barrier comes up and holds nothing
  off.
* **When the second pair of wavespine Sahagin comes**: at 72.x % in six pulls and 73.x % in one (a992d4c2's first, 7 s
  late in duty-sim.)
* **The head's specials before the ultimate** keep the captures' gaps, but their order varied from pull to pull (Dread
  Tide twice running sometimes); the ultimate's slot after Aqua Breath (7.2 s) was never seen.
* **Hitboxes** aren't recorded. Where the knock along the barge left retail's party wasn't checked against
  `knocked_along`.
* **(2026-12-10) His auto-attacks between specials**: the last before each comes 3.1 s ahead of it every time, but the
  one before that 5.03 to 5.65 s earlier, and after 1867 at 3.2 s (three of three) where the rule gives 3.82
  (`autosBefore`.) What retail's clock really keys on isn't known; within 0.6 s.
* **(2026-12-10) The tail's swing after its 1856**: 3.48 to 7.28 s (median 5.41, the clock's); nothing seen says why
  it varies.
* **(2026-12-10) Which helper**: retail's used the last spawned and the one before it nearly always (1877, 1859, 1868,
  1861); one 1873 came from another (1890bb0c's fourth pull.) Its helpers are always those two here.
* **(2026-12-10) A gyre spume's second SetMode `[2, 2]`** goes out right after its 1871's ActionEffect, as retail's;
  whether the client needs both isn't known.
* Duty-sim's `appear 4600398` in 1890bb0c's fourth pull: the script brings the wavetooth with Aqua Breath 3 s after
  retail's party had all fallen (the simulator's party is up until the wipe's reset.)

## Thornmarch (Hard) (2026-12-02, gone over 2026-12-04 and 12-05, unplayed)

Built from two retail runs (Bob's Chronofoil capture a6893e03 and Connor's af05916c; `dungeons.md`), and not played
in game. Gone over against both again on 2026-12-04, and on 2026-12-05 against The Scrub's guide and Boss Mod's
module (`dungeons.md` lists what each changed). What the runs don't show, so is a guess or missing:

* **After the king's third call**: he fell 4.1 s after bases 14624 and 14622 were brought in Bob's run, and before
  the call in Connor's. What comes is the guide's and Boss Mod's (the towers with three volleys of comets, three
  rings from the middle, a stack, a line at someone, a hit on his target, 29210 twice, then the calls again); **when
  each comes is a guess**, laid out as the first two calls were, and so is what each takes (the nearest thing seen:
  the spread's for a comet, 29207's for the rings, 29215's for the line, 29214's for the hit). How many get comets
  (two here) and whether the same ones each time (here yes) isn't known, nor the comets' marker (Lockon 197, by its
  name in the sheet); that they come a second apart is Bob's account of retail; nor whether the later towers stand where
  the first did (Boss Mod's module has four more places, between them, and takes either). A party slower than
  retail's eight sees this part.
* **The pool's poison** (status 3082) is from two players of one run: that it starts 3 s after the pool comes, ends
  when it's hidden, reaches 8 yalms and comes again for one who stays are readings of those two and of the three
  who got nothing. Its 470 a tick is theirs (457 to 501).
* **14622's heal** (29212) was seen once, on itself; Boss Mod's run had it on 14625. Under a fifth of either's
  health, once each, is a reading of those; how often it really comes isn't known.
* **A moogle's second cast** where it fell before one in both runs: 14620's 29216, 14622's 29211, 14623's 29191, 14624's 29193 and
  14626's 29214 come again every 20 s (the towers every 30 s), a guess; 14621's and 14625's were seen twice.
* **Whom a moogle goes for first**: retail's first targets look like whoever hit each first (`dungeons.md`); here the
  nearest of the party, until someone hits it. Whom the king looks at before he fights (a Bard 14 yalms off and a
  White Mage 5 off, 1.8 and 1.1 s after he came, neither the nearest) isn't understood; here no one until he fights.
* **A tower nobody stands in**: Boss Mod's 29195 on everyone (40 yalms round it by the sheet; "a high damaging
  raidwide" in the guide), at 1092, never seen. The towers' map effects 0 to 3 stayed as they came after a landing;
  what a second set of towers does with them wasn't seen.
* **The amounts** are a caster's or healer's of the two parties, which differed where they shouldn't: Connor's took
  0.83 of Bob's from the spread and less from the king's (shielded: 29217 took 954 there for 2100) while 29211 and
  the auto-attacks were the same in both. The spread's is between the two (1180). 29196 and 29197 (20 yalms round
  the caster) may be weaker the further off, as such attacks are elsewhere: four hits can't say. Vulnerability Up's
  fifth is from two hits on one player (and the effect's byte, 20); whether two count as 1.4 or 1.44 isn't known.
* **Never seen at all**: a wipe (here everything as at the start); 29216's damage (it caught no one: 29215's).
* **The bots**: sent to the towers two by two and away from the three rounds as retail's players went, and to whoever
  the stack is on; for the spread they stand as they stood, so those close together are caught by each other's.
  Since 2026-12-05 they leave the pool and keep out of it, the two the comets follow take them to the wall between
  two towers, and at the third call each stands in its tower's outer half (out of the first ring) and goes in once
  the towers have landed ([Party bots](party-bots.md), "What lies on the ground"). Bob's run of 2026-12-05 found the
  Duty Finder's bots never took the towers' cue (fixed the same day: a cue for everyone); the bots in the towers, the
  comets' run along the wall and the rings after them aren't played yet, and no
  retail party is recorded doing any of it (the duty has no Duty Support): it's what the guide asks of a player. A
  bot whose target stands in the pool goes no nearer than its edge, so a melee one may not reach until the tank has
  it out. The enemies' hitboxes are Boss Mod's (0.9 and 3.0; no packet carries one).
* **The coffer's loot** is one item level 75 weapon and the Mogpon Coffer (36138), as both runs' were (2208 and
  1742); the other fourteen weapons are the wiki's list for that coffer and the wand it leaves out, not recorded.
* **The claim in a duty** (every duty, found here): retail's FirstAttack for an enemy fought by a party is kind 2 with
  the party's ID (the PartyList's, eight bytes), the same for every enemy of the duty, and each player's is kind 1
  with the enemy they're fighting; Kawari sends kind 1 with whoever attacked first, for both (`first_attack.rs`). The
  seven's came 2.3 to 2.9 s after each wave was shown, the king's 1.5 s after he could be targeted, the brought
  ones' 0.7 and 2.8 s after they were shown though nobody could hit them; all seven's were cleared 3.1 s after the
  last fell, with their ActorControl 81. Not built: what sets it off isn't clear from two runs.
* The capture's packets the tables name `KeyboundOver` (16 of them) are something else on retail: eight bytes of
  zeros to the player 0.5 to 0.7 s after each hit they took and every 3 s while a damage-over-time status was on
  them. Not looked into further.

## The Jade Stoa (2026-11-24, unplayed)

From one unsynced run of two players (Bob's capture 84700114, [Dungeons](dungeons.md#the-jade-stoa)):

* Its script's name: `content/cfc_290.lua`, by the server's fallback, as its ShortCode isn't known without the game's
  sheets. The server's log names the ShortCode it looked for first; the script can be renamed to it.
* Hakutei: retail had him there from zone-in, hidden (display flags 0x60008, 0x20000 not known to Kawari), shown by
  his 9679, whose effect of kind 61 Kawari doesn't send; here he's spawned as he comes. Whether he's shown at all in
  game is untested. The same kind 61 came with each of Byakko's actions that show something only (9681, 10212, 10215,
  10222, 10794, 10821) and is left out.
* Guessed: the puddles' size (4 yalms); whom Hakutei marks for 10828 (one of the party at random: the tank in the run);
  which set of eight circles comes first (both did); the leaper's spots (the run's three, in its order); the block's
  length (205.9 s, from 205.1, 206.2 and 206.3).
* Not sent: the director's 0x80000001 [522] and 0x80000008 as the intermission begins and 0x80000009 at 201.1 s (the
  BGM change is sent as `set_bgm`); the two WalkInEvents at 184.1 s; Byakko's ActorControls 49 and 62 as he leaves and
  comes back (untargetable and targetable are `set_targetable`'s).
* With more than two in the party: retail's chasing circles came one at each of the two; here one at each member, as
  are the 10793s and 10811s. Untested with a full party of bots.
* Recorded amounts are a White Mage's at level 88 unsynced; the tank-buster's is the Gunbreaker's.

## Bob's run of the Praetorium on `f3c32e2` (2026-11-24)

* **The second boss's ring of lightning**: built from Bob's retail run (`dungeons.md`); whether its 3073 ticks over a
  long stay out there isn't known (no one stayed a second). The Death Claw's strikes after its first are a guess
  (retail's fell 2 s after it).
* **The Praetorium's ring and the bots** (since the change after `e9e57af74`): the Death Claw's 28480 has no cast, so its
  quarry can still be thrown into the ring; bracing for Augmented Suffering is untested in game.
* **Knockbacks on NPCs** (since the change after `18bcc9231`): built from what retail showed of its thrown players; how
  retail moved an NPC it threw (a Duty Support member) isn't in any capture, nor whether the client plays the
  knockback's effect on an NPC by itself (if it does, it also gets the server's two ActorMoves to the same spot).
  Only Direction 0 (away from the source) is built; the Speed column is taken as yalms a second. Untested in game, as
  are the bots going into Augmented Shatter and the reset after a wipe with a Death Claw up.
* **Iron Uprising's (28482) knockback**: it hit no one in ten casts, so its row isn't known; it does damage only.
* **The last boss's enrage** (28500 at the part's end when the gauge got full, since the change after `e89e114a7`):
  from Bob and the guide, never seen in a capture; the gauge's full (10000) and 28500's area (the Action sheet's) and
  amount (more than anyone's HP) are guesses, as is the end looked for every 10 s past the runs' 87.9 s. Whether
  28499's damage scales with the gauge below its full isn't known (605 to 1650 in the runs).
* **Everyone waits for a player a director moved** (since the same change): every in-duty move does this now (the
  lifts too), for as long as the client takes to send its ZoneIn (20 s at most). Untested in game.
* **Walkers where the navmesh and the collision disagree** (Bob's run on `095404aa3`): where the navmesh's path itself
  goes through something the collision has (a wall the navmesh doesn't), a walker still steps round it and back
  (`round_the_corner`, every 5 s); a party bot now goes round the way its player walked, an enemy doesn't. Which wall
  held the tank bot and the enemy outside the walkway, and why the navmesh had no way between them, isn't known
  without the zone's collision file (not here).
* **Gaius (ENpc 1043117) stood in the Praetorium's first boss's arena after cutscene 280** (Bob's marks of
  2026-11-25): retail let him go unseen, his spawn index taken by a helper's SpawnNpc 2.4 s into cutscene 280
  (`dungeons.md`); Kawari does the same since 2026-11-25 (`director:let_go_unseen`), untested in game. The first
  boss's 9020 helpers went the same way on retail (at 543.8 s); Kawari's still go with DeleteActors.
* Untested in game: the blasted walls coming down (2, 3, 4, 5) and walkers stepping round a wall's end (Bob's marks on
  `2f0bfd4`), the walls open at the start, Cid's run in one go, the Death Claw's tether and walk, the second
  boss on its edge facing the middle, Grand Sword at anyone, the launchers left alone; below (Bob's marks of
  2026-11-26): the arm units coming into view, the armour below in cutscene 392, the cermet blast door on its door and
  still, and the way west to it open (map effects 14 and 18) with the door's own (6 and 7). Whether 6 and 7 have
  collision isn't known (`kawari-navimesh` logs the SharedGroups that have none).
* **The Praetorium's last boss** (since `6cfc75108`, `dungeons.md`): the swords and the four come out
  and go as retail's packets show, the four rooted and holding their auto-attacks, the boss in the middle; its room's
  floor is in the navmesh once it's made again (the next visit, a minute or so). Untested in game. Not built: retail's
  ToggleWeapon and SetBattle on the swords and the four at the pull, their FirstAttack as they come out, and the four
  turning to their targets (they face the middle). Whether the four "extra" figures Bob saw were the swords that never
  vanished isn't known; the four wait at (-575, 228) from the boss's arrival as retail's did, with the same spawn.
* **Party bots' damage** (since the change after `343c01038`, `party-bots.md`): the fixes are from one run's capture,
  untested in game (with them, since the change after `566b65d0c`, the bots act from range when kept off their
  target). Not looked at yet: whether a bot's damage per hit matches a player's of its level and gear. The four's hitbox
  (from their model) wasn't read, only inferred from the melee bots' choices.
* **Other scripts naming an EObj ID two objects share**: the Praetorium's was found by Bob's screenshot (the terminal's
  shortcut shown in the first boss's door's place); other duties' scripts haven't been checked against their layouts.
  The server now warns in the log when it happens ("EObj ID … names N objects here").
* **Unspawned objects' gimmicks** (`party-bots.md`): their walls are taken to stop nobody and their floors to hold, from
  two cases in the Praetorium (4305499's barrier, 4334405's floor); a shared group whose walls stand for players with
  no object spawned would now let NPCs through.
* **The Praetorium's rubble** (material 0x2006) is passed through since the change after `f2b92b29e` (`party-bots.md`):
  untested in game. Only that one value is known to be passable; other duties' debris may use another. The
  Praetorium's navmesh and collision are made again on the next visit (a minute or so).
* **Read so far**: the Waking Sands' layer keys (92223, 92224); the five quests' steps (second fixtures, all
  matching); The Ultimate Weapon's reward (flying, riding speed); Cape Westwind's two runs (`quest-battles.md`).
* **The Ultimate Weapon's last battle** (5061), played by Bob on 2026-11-28 and 2026-11-29 and changed after each
  (`quest-battles.md`): nothing since `263c8c0d7` has been seen in game (the boss held through the middle, the
  second part going round, the role status and 3123's damage, the closing scene). Its director's steps are on the 100 ms timer
  since 2026-11-29; the boss's own casts (his timeline) still step every half second (`dungeons.md`, "The
  director's timer"). Not known from retail: anything in the arena's outer ring; why retail's Paladin hit
  1.45 to 1.56 times as hard here as in the Porta Decumana (Kawari's 1264 gives 1.30).
* **The Porta Decumana** (duty 830) is built from visit 0.18 and Connor's af05916c visit 0.12 (`dungeons.md`) and
  unplayed. Guessed or left out, because neither run shows it: what its last cast (29024, 70.7 s) does if it lands
  (9999999 to everyone within 20 yalms here); what the four of base 14594 do if one reaches the middle (it's taken away); whether felling the
  four of base 14590 early matters; the first boss below 22 % before its chain (a floor of 1 HP keeps it standing
  until the cutscene); the second fight after 325.7 s with the boss still above 30 % (the question every 7.6 s
  from 310.3 since 2026-11-18, 29022 every other time); a wipe in either fight (that fight begins again; in the second everyone is sent back to the second
  arena, `set_start`); what ActorControls 20, 49, 62 and 70 on the bosses and statuses 3009-3012 do (sent and given
  as retail did; 3009-3011 from the first since 2026-11-18); the damage of the five actions that hit no one. The
  three health lines are read from three runs each (50e72631 the third, which moved the first from 40 to 36 %):
  36 % (the talk came up to 3.2 s after it), 22 % and 30 % (between 29.7 and 32.9). `stop_cast`, `set_start`, the battle talk's style byte, the rows'
  leaps (`jump_bnpc` for ten at once) and the party warp after the cutscene are new or first used this way. The second
  fight has never been played here: Bob's first time into its arena (2026-11-28) he was walled in by its barrier, gone
  since (`dungeons.md`). The player's ActorControl 1540 through that fight isn't understood and isn't sent.
* **Duty Support's fourth set** (at 50) fights by what it did in the Porta Decumana alone, a fight that kept breaking
  its turns; its Conjurer's area heals (29321, 29320) are new in the party bot's healer (`party-npcs.md`).
* **Bob's capture 50e72631** (the same day, the same story again): the Porta Decumana's and the last battle's third
  runs are read (`dungeons.md`, `quest-battles.md`). Rock the Castrum's two talks at sequence 2 (layouts 4332251 and
  4332249, scenes 11 and 10) are the quest's side talks, which the server already answered with those scenes
  (`quest_side_talks.json`: 1007683 and 1007682); quest 1047 is scripted from it. (AcceptQuest: settled 2026-12-31,
  [Scenario Guide](quests.md#scenario-guide).)
* **Castrum Meridianum** (duty 15) is built from five runs (`dungeons.md`) and unplayed, **without its layout**: the
  places that set things off on the way (the first talks, map effects 2-3 and 8-9, the three in hiding, talks 33510,
  33513 and 33514, the objectives as a boss's room is entered) are where the party was in the runs, not the game's
  event ranges; a party that takes another line may set them off early, late or not at all (the script's `WHERE_*`).
  Cid goes on from the corner 4.0 s after the first of the party is level with him (`CID_GOES_ON_Z`, the shortest of
  4.0 to 6.0 s in four runs), also a reading of where they were rather than the game's own condition.
  What the map effects are (gates, lights) isn't known either: they're sent when retail sent them, and whether
  Kawari's collision lets the party through before them is untested. The device after the first boss sends every
  player on at once (`warp_players`), not only who used it. Also guessed: the bosses' rounds past the runs (the first's seen to 243 s, the others' twice), the last
  boss's last part past 40 s. A fall is retail's from the last room on (the entrance, then the shortcut to outside
  the last room: `update_shortcut_spot`, unplayed); before it the shortcut (2000603) isn't shown, as on retail (hidden
  until after the last room's cutscene in all five runs; shown from the start in Kawari until 2026-11-20). The heal of BNpcBase 14574 is from three uses (from 43 s into its fight, on the first of its
  side below half): when it comes again wasn't seen (`every` 43, a guess), and "below half" is anywhere from 32 to
  59 %. 28785, 28798, 29169 and 29170 hit no player but a Paladin: their `players` amounts are his times 1.5 or 1.75.
* **Not read yet**: what Cape Westwind does when it's lost (visit 0.6: the player fell 315 s in and came
  back in from Western Thanalan; the script's `onPartyWipe` is a guess); what came after the story (from 9688 s:
  warps 131089 and 131091, aetherytes, events 0xB0013 and 0xB0002, quest 524's completion with 4522's).

## Bob's Chronofoil captures 6320ae56 and 2852bd15 with Kawari Witness's facts (2026-11-18)

1 h 46: Castrum Meridianum, the Praetorium, the Porta Decumana and The Ultimate Weapon's last battle as a Paladin,
with `facts.json` (278 facts); and nine minutes in Thanalan.

* **Read so far**: Castrum Meridianum, the Porta Decumana and the last battle against their fourth runs
  (`dungeons.md`, `quest-battles.md`), with the facts about them.
* **A tank takes a damage dealer's damage**: a timeline's `players` amount is given to every job
  ([Combat](combat.md)). The Paladin's own numbers are only used, scaled up, where no other job's were recorded.
* **The Praetorium** (duty 16, `content/w1d5_re.lua`) is built from five runs and **unplayed**
  ([Dungeons](dungeons.md#the-praetorium) has what's guessed). What most needs a look in game: the armour (that the
  mount comes from the object, that its action 1128 can be used and hits, that it survives the warp below and goes
  at the cutscene); the lifts' and objects' places (no layout: each works from its own floor by height); the
  positions that set things off; the last boss's second part (the four of base 14455 at 1 HP, the gauge, its end);
  the script's name (`w1d5_re`, by analogy); since 2026-11-24, Cid's runs, the second boss's leaps to the edges and
  the launchers ([Dungeons](dungeons.md#the-praetorium-against-its-runs-2026-11-24)). Left out: the enemies' battle
  chatter, Cid's yells during cutscene 280.
* **Not read yet**: the facts about Duty Support's
  fourth set (72: its Lancer's and the others' kits in Castrum Meridianum and the Praetorium, where it had been
  built from the Porta Decumana alone), the open-world enemies whose timelines lack an action (bases 55, 62, 64,
  131, 172, 187, 201, 342, 769, 771, 791, 795: 17 actions), Cape Westwind's (the last part past 115 s, 28879,
  ActorControls 63 and 35), and ActorControls 20, 82, 911 and 2352.

## Battle talk without a portrait (2026-11-17)

* The packet's **style byte** is 0 in most battle talk, and 6 or 7 for the Porta Decumana's lines under two of its three
  speakers. `battle_talk` can send it; what the client draws for 6 and 7 isn't known.

## Levequests (2026-11-25)

* Not built: the levemetes refuse everyone (`events/generic/Levemete.lua`), and there are no leve directors, so
  nothing calls a quest's `onLeveCompleted` yet and Leves of Hawthorne (221) can't move past sequence 1. Bob's capture
  b9af1bb2 has the whole of it on retail: the Hawthorne Hut's levemete (GuildLeveAssignment 25) giving Leve 573, the
  leve (director 0x8001054e: NPCs answered with an emote, the progress in DirectorVars, its log messages and yells),
  its completion, and Qina Lyehga's turn-in (GuildLeveAssignment 2, scene 5 with [1, 573]) between 221's scenes 3 and
  4. What it shows and what's still needed: [Levequests](levequests.md) (no capture has a leve being accepted).

## Quest battle 82, the Summoner's level 50 quest and Broadening Horizons (2026-11-17)

* **Primal Burdens** (1096) is unplayed (it passes replay). Its ACTOR sides and objects that weren't used on retail
  (EOBJECT0, EOBJECT1) aren't scripted.
* **Quest battle 82** is unplayed, from one retail run. Guessed: that the creature's health moves sequences 3 and 4
  on. Not played: the master's health coming back as it takes its creature (1348), its 1159, 31085 and 31086, the
  creature's 1294, the ally's 129, what the add's Fire III hits for (it never landed).
* **Broadening Horizons** (802) is unplayed (it passes replay). Whether retail gives aethernet destination 54
  without Gridania's shards attuned isn't known; the script gives it regardless. Its ACTOR0 gives the key item and
  sequence 255 as the quest is accepted, which is why capture 898dd0b9 had only its last two talks.

## Quest battle 69 and the Paladin's level 50 quest (2026-11-17)

* **Keeping the Oath** (1060) is unplayed (it passes replay). Its EOBJECT0, EOBJECT1 and ACTOR2 to ACTOR5 weren't
  used on retail and aren't scripted.
* **Quest battle 69** is unplayed, from one whole retail run and the start of another
  ([Quest battles](quest-battles.md)). Guessed: what brings the grimoire (the master at 60 %), sequence 13's clock,
  the vyraals' 24.8 s while the grimoire stands, where the second NPCs wander. Not played: the master's Eye for an
  Eye (1159) on its own side, the adds' and allies' self-buffs (12, 14, 17, 26, 55, 59, 60), what the eye's 513
  and 514 and the vyraals' 414 leave on whom they hit (statuses not read), the master's first targets (the helper,
  then the first ally, before the player: it's sent straight at the player). Territory 313's level isn't known, so
  nothing of the open world it copies is there.
* Capture df713f2f (2026-11-17) holds only twelve lobby packets: nothing to read.
* Seen in these captures and not looked into: ActorControlSelf 701 `[598]` six times through the battle's last
  part, 112, 274 and 925.

## Bob's Chronofoil capture 7a4214b7 (2026-11-17)

None of what was built from it is tested in game: quests 1105, 1252, 1253, 1431 and 1486 (they pass replay), the
Sylphs' rank and its achievement, the Challenge Log's window, a promotion's markers and ending, the warp's 147 and
the event ending after its PrepareZoning, a city's last shard, a main aetheryte's notice.

* **The Challenge Log** opens and shows nothing under way: the 76 bytes after a category's number aren't understood
  (zeros in all seven of retail's), so nothing is counted, completed or rewarded, and the week's end only shows.
  Category 12 is answered with ActorControlSelf 525 because retail did; why isn't known, and categories 6, 7, 9 to 11,
  13 and 14 weren't opened on retail (they're sent as packets).
* **Allied societies** stop at the Sylphs' first rank (Voyce of Concern): reputation, daily quests and allowances,
  the vendors, and the other societies' first quests (which quest gives the rank isn't in a sheet column that has
  been checked, so only the one seen is recorded: `QUEST_SOCIETY_RANKS`). PlayerSetup's `beast_reputation_rank` is
  upstream's field: retail's was all zeros at the capture's login (before the rank), so the offset isn't confirmed
  with a rank in it.
* **NpcTradeTaken**: what the client does with it isn't known (nothing has been seen to depend on it). Every script with a
  trade sends it since 2026-12-27 ([NPC trades](quests.md#npc-trades)).
* **The daily reset** was captured (15:00 UTC, 2322.3 s in): ActorControlSelf 907 `[1, 20774]`, 146 `[0]`, sixteen
  583s (`[0, 4]`, `[1, 1]`, `[2, 4]`, `[3, 10]`, `[6, 2]`, `[7, 2]`, `[8, 15]`, `[10, 7]`, `[11, 7]`, `[12, 15]`,
  `[14, 5]`, `[15, 10]`, `[16, 15]`, `[18, 5]`, `[19, 8]`, `[20, 6]`), 144 `[93]`, the DailyQuests packet (1, then
  zeros) and, a second later, opcode 153 (8 bytes: 1). Kawari has no daily reset; what each of these resets isn't
  worked out.
* **Opcode 879** (520 bytes: 1, then what looks like a bitmask that differs by zone) first came in the Wolves' Den,
  answering client trigger 1201 `[0, 0, 0, 0, 1]`, and then on arriving in each zone after it (four in all). Not
  sent: what it is isn't known.
* **The Wolves' Den** itself (territory 250): ActorControlSelf 505 `[1, 0, 2000, 0, 1]` twice on arriving and
  `[0, 0, 2000, 0, 1]` on leaving aren't sent (upstream's `UnkLimitBreakController`; the PvP profile isn't built).
* **ActorControls seen and not sent**, with what came with them: 267 `[0]` (ActorControl, three times, each with
  54 `[1]`); 700 `[579, 13, 171]` and 701 `[598]`, `[563]` (ActorControlSelf, during FATEs); 310 `[31014, 2]` and 311
  `[31054]`, `[31024]`, `[31035]` (gathering points' numbers); 801 `[1]`, 3103 and 805 together (twice); 148
  `[actor, actor, 0, 868]` and 1509 `[2864 or 2876, actor, actor]` (other players); 3220, 3451 and 3100 at login.
* **Opcode 243** (8 zero bytes, named `KeyboundOver` for where it was first seen) is the open world's too: before
  every teleport's and warp's PrepareZoning and often in fights (hundreds in this capture). Kawari sends it only in
  Keybound Brawler.
* The 16-byte answer to client trigger 812 (entering a running FATE; opcode 538 then, the Fate row u16, `19 10`
  for FATE 149 and `4B 0C` for 174, then zeros and a byte, 5 and 3, at 13) is `FateStatus` since 2026-12-19
  ([FATEs](fates.md)): the progress and how many enemies the FATE is to defeat. The byte at 13 still isn't known.

## Events and Keybound Brawler (2026-11-15)

None of it played yet.

* **A quest battle's Easy** (the prompt's difficulty 1) is in no capture: it begins as Normal. Very Easy's Echo
  (status 239) doubles the player's HP from the zone-in, not as the battle commences (retail's came with the role
  status, 4 s in), and its damage over time wasn't measured (the hit is doubled, the tick as the script works it
  out). **Lethargy's** second and third on the same player last 12 s, not retail's 6 and 3.
* **The event's items** (2026-11-15): using one no longer takes the tick down, the coffer gives one of retail's 40
  recorded draws (its real table isn't known), and the MGC trader takes MGC; none seen in game yet, and the MGC
  trader's cost is read from the sheet's first cost, unchecked. What retail's other event items do when used
  (51997: ActorControlSelf 942 `[345, 1, item]`; the mount 52261: 903 `[345, 1, 430]`) wasn't compared with
  Kawari's. A bought piece of gear goes to the bags, where retail's went to the armoury chest. The last boss in its
  cutscene: built from the scene's packet, not seen.
* **Keybound Brawler** (Bob's won run on `15f6019`, 2026-11-15: the HUD comes back): which of that build's three
  changes did it isn't known (`events.md`). Its rewards weren't said to have come; their path
  (`keybound_rewards`) has no unit test, there being no test harness for a connection. Retail also sent
  UnkContentFinder2 (`[duty, 0, …]`, `[duty, 4]` at the zone-in, `[duty, 5]` on the way out) and PrepareZoning before
  the zone change, and its Condition during a director's scenes has bit 8, not Kawari's bit 7: every duty's, and
  Kawari sends them for none. From the same run, built and not seen yet: the enemies' display flags (hidden until
  they set off), the last boss in its cutscene, a blow's damage at its result's time, and the big enemies' states
  as statuses on the players. Retail's EffectResult and EffectResultBasic for each blow (the barrier's piece, the
  players) still aren't sent, only their timing kept.
* **Keybound Brawler's duty** loads, plays and takes typing on Bob's client (2026-11-15), and nothing more of it
  has been confirmed. It's built from retail's packets (`events.md`), with unit tests for its rules and its packets:
  the gauge and result packets' opcodes (385 and 674 on 7.58h1) were found by their place in the client's code, not
  from a 7.58 recording (`opcodes.md`). Not known, so not built:
  * **what catches a player** in a warning cast (49529, 49532, 49702): the client says so itself and Kawari answers
    as retail did, but which of the two is "Letterlock" and which "Cryptic Communications", and what a player does
    to avoid it, isn't known; the big enemies' states (switches 3071 and 3072) come with statuses 5348 and 5472 on
    every player now, as retail's, on the reading that the status is what hides the words;
  * **19595's 49555** (29.7 s) never landed in retail's 75 runs: Kawari's does nothing as it lands, and the rotation
    goes back to 49554. **19593's and 19594's rotations** past their second and fourth rounds, and the last boss's
    49711 past the third, weren't seen: Kawari repeats the last;
  * the last boss's four parts have the timings of retail's six longest runs (*one again* as it came second);
  * a cast's ActorControl 1522 has retail's commonest second number (6; 2 to 10 seen, meaning unknown);
  * the barrier's words go to each player after their SpawnNpc; retail's first came 0.3 s before it;
  * the helper (9020) is one actor from the first rotation that needs it; retail spawned three as the last wave began;
  * the set-up packet's number that differs each run is a random one (what the client does with it isn't known), and
    the ActorControls retail sent with the answer to a loading client (105, 200, 519, 504) and ActorControlSelf 183
    `[3046, x, y, z, 0, 0xE0000000]` (3047 for the last boss), one where each enemy comes out, aren't sent; what a
    player who leaves early is sent on retail isn't known (Kawari turns their typing off);
  * **HP for one or two players** is extrapolated from three and four; the **MGC cap** (10,000) isn't kept;
  * wave 2's three **19590s** stand at retail's commonest spots, not three of twelve at random; the big enemy gets
    its words at 78 s, where retail's varied (70.6-93.5 s, by something not found);
  * the server doesn't check that a word's enemy is one the player could have typed: the client says which.
* **The registrar's client script** (CustomTalk 986) hasn't been dumped: its script is from retail's packets alone, and
  what its scene shows when the duty can't be entered (a party member without the quest, say) isn't known.
* **The magitype master's explanation** (PreHandler 135) plays its Description without the DefaultTalk retail nested
  first (601295, argument 8): `events/generic/PreHandler.lua` starts a PreHandler's target only.
* **An event's quest and duty aren't refused while it's off**; its NPCs aren't out then, so there's nobody to offer
  them, but a quest accepted while it was on can be finished from the journal's state afterwards only if its NPCs
  are out again.
* **A player online as an event comes or goes** gets SetFestival (the first four festivals); whether the client
  brings a festival's layers out without a zone change wasn't seen on retail (no capture spans an event's start.)
* ZoneInit's and SetFestival's **festivals past the eighth** (or fourth, for SetFestival) aren't sent.

## Outer La Noscea's side quests (2026-11-16)

Nineteen quests transcribed from Bob's Chronofoil capture 651981e7 and the client's scripts (858-868, 1015,
1017-1021, 1025, 1553; `quests.md`), one run of each; none played on Kawari yet.

* Each script does what that one run did: an NPC's lines in a sequence nobody talked to them in aren't there, and
  the any-order steps were seen in one order.
* The five quest enemies (`QB_GaiUsb405_001`, `QB_GaiUsb408_001`, `QB_GaiUsb409_001` in
  `sea_s1f6_planmap.json`) have timelines from one fight of 10 to 38 s each: how often each action comes is a guess
  from one or two uses, and what statuses 63 and 207 (their self-buffs, 553 and 429) do isn't scripted.
* **Heart of the Forest** (1084) and its quest battle 76 (2026-11-16, [Quest battles](quest-battles.md)): played
  once by Bob on 2026-11-18 ("the balance of this battle seemed a tad different then in retail": the guards healed
  the one who prays from full health, fixed that day, unplayed since; their heals on them are still about a fifth
  more than retail's 8,000 to 9,600 per 20 s, since Divine Seal and Holy aren't cast and Stoneskin and Regen only
  roughly as often). From three retail runs, one won. Guessed: everyone down before the third wave's minute is up, a downed
  guard at the win. Not played: the guards' Stoneskin (retail's kept the one who prays' ticks off about 6 s at a
  time, so the battle is somewhat harder here), Regen, Divine Seal and Holy; the bursting ones' slow walk; two of
  their spots (4290121, 4290123: known of, not where). Whether enemies leave a downed guard alone as retail's did
  rests on `set_targetable` (an untargetable NPC isn't noticed; one already being fought wasn't tried). 1084's
  ACTOR1, ACTOR2 and EOBJECT1 at sequence 1 aren't scripted (not talked to on retail).
* **The Marauder's class quests** (311, 313, 314, 316; 2026-11-17, from Bob's capture 0cafbf61 and their dumps):
  untested in game. Heavy Swing on the rocks and the boulder rides the path Trial by Water's Cure took (an action on
  something the server has no actor for), which an instant weaponskill hasn't been tried on. Quest battle 25's wave
  counts are from one run. 314's enemies' cast (317) does nothing here: it hit no one in six uses, and what it does
  isn't recorded. The timelines for BNpcBases 2 and 28 (`ClsExc100Enemy_2`, `ClsExc150Enemy_28`) apply to the open
  world's 34 spots of those kinds too (they had none). Territory 262 is taken to be Lower La Noscea's copy. 310 (the
  quest other classes take the Marauder's guild's offer by) isn't scripted.
* **Lurkers in the Grotto's** 87 (13 s after 86) is from one run, and 86's 15 % from one exact and one sparse.
* The clay golems' second line follows the breath that lands (2026-11-17); in 18's and 29's October fixtures the
  landing is put in from the sequence it brought (those captures aren't at hand).
* 1036 isn't scripted: retail finished it with 4521 (Operation Archon), as 1016 with 1553.
* 1016 isn't scripted: retail finished it with 1553 (`quests_finished_with.json`), the quest its accept check
  names, and Bob's character never played it.
* `questkit clientcheck` reads none of a transcribed script's scenes (it looks for `play_scene(` with the number,
  and these call their own `play(`): "the server plays none" for all of them, as for the earlier transcribed ones.
* The capture's run of duty 6 hasn't been read into anything yet; FATE 586 is scripted ([FATEs](fates.md)), 588
  (which only went on around Bob) isn't. Its chocobo's skills and stances were (`chocobo.md`): what the companion's ActorControl 82 is besides
  the stance's look isn't known, nor what a skill learnt with the companion away is answered with (it was out for
  all five).

## The owner's rates (2026-11-15)

None of it played yet; the page not used against the running server.

* **An enemy's drop over 100 %** comes in a larger amount, not more often: `Drops.lua` has already rolled whether it
  drops when the rate is applied. Below 100 % it does come less often.
* **Not covered**: gathering, fishing and crafting yields, the items a quest gives, and gil from vendors, the
  marketboard and retainers.
* **The groups' names** on the ControlPanel's page (Arms, Tools, Armor, ...) are a reading of ItemUICategory's
  OrderMajor not checked against the sheet; the list under the tables shows what each really holds.
* **A duty's expansion** is its territory's ExVersion on the server and the content index's on the page; where the
  two differ the placeholder shows the wrong inherited rate (the server's is what counts.)

## Story copies of open-world territories (2026-11-14)

* Unplayed: Castrum Centri as Escape from Castrum Centri has it (335) with no battle NPCs, gathering points or FATEs
  (`combat.md`, "A drop-in's layer is its territory's"). The quest's own steps there (four salutes, the talk that
  moves the player, the door's cast bar into the battle) match three retail captures step for step
  (`questkit replay`, fixtures `521*.json`), but Bob stopped at the hostiles, so none has been seen in game.
* What else of the open world a story copy might still get isn't known: the fix covers what's keyed by the level
  (drop-in layers, FATE ranges). Anything keyed by the level's map ranges (sanctuaries, discoveries) is still shared.
* Retail's ZoneInit for 335 named the pop range the player arrived at (4304063) and flags 0xaa; Kawari's names
  neither (as everywhere).
* Escape from Castrum Centri (521) lets the player in without the imperial disguise on: retail's Cid has lines for
  that (scene 9), and the soldiers' scenes read what's worn themselves, but the server never checks it (no Lua call
  for what's equipped, and no recording of being turned away). Its talks that aren't steps, and Cid taking the
  player back in, are from the client's script alone and unplayed (`quests.md`).
* Ten upstream gathering drop-ins name no territory and still come out in every territory of their level.

## Area attacks to the marker's edge (2026-11-18)

* Every NPC area attack is smaller than it was: nothing past its marker's edge (it was half a yalm), and no caster's
  hitbox on a circle of CastType 2, a donut, a cross, or a line or cone of CastType 12 or 13. Measured on retail and
  tested, not played: every duty's area attacks should now be dodged where retail's are, and any that depended on the
  old reach will miss.
* Retail's NPC actions carry effect 27 with the action's ID on each target (most of them, not auto-attacks); Kawari's
  don't. Not known to show.
* Cape Westwind's second pass (`quest-battles.md`): the step after 28875 is retail's now, unplayed.
* Cape Westwind's third pass (the Paladin's two runs, 2026-11-18), all unplayed: the first part's round past
  114.9 s is one run's (once whole, once to its 59th second); the rows by nearness fit sixteen uses of sixteen but
  the rule is read from where the player stood, not from the client's script; a round's 28868 keeping its 28870
  before the push was seen once; retail's talk 33404 came 2.8 s after his health reached 1 in that run and at once
  in the other five, which isn't explained (the script goes at once, and that fixture's tolerance is 3 s for it).
  The timeline's damage is still the White Mages': the Paladin took more (28870 for 1631 and 1593, not 1205).
* Cape Westwind after Bob's second test (2026-11-18, `quest-battles.md`), unplayed: that condition 43 stops the
  client walking and leaves it its actions, and that the leap now shows as one, follow from retail's bytes and
  weren't seen. Where the helper that pulls the player in stands is the one spot seen (the players all stood where
  the cutscene puts them): whether it's fixed or 2.5 yalms from him towards wherever the player is isn't known. He
  auto-attacked a second after his leap here; whether retail's can inside that lock wasn't looked at.
* Cape Westwind's burning ground (2026-11-18), unplayed: its reach (5 yalms) is a guess; that event object 2012827
  with flags 5 is what draws it is read from retail's one SpawnObject; what bit 2 of that flags byte means isn't
  known. "leap not perfect" (Bob's third test) is answered only as far as the turn to the cast after it: the
  leap's own packets matched retail's.
* Cape Westwind's shield (status 2195 with param 394, since 2026-11-18): that the param is what draws it is read
  from retail's bytes; Bob hasn't seen it yet. The server gives it as the action's status on its user (effect 15)
  where retail's is effect 14 on its target, himself.
* Every NPC held or casting used to cover the ground it would have run meanwhile in one step when let go
  (`combat.md`, "A held NPC keeps its path ahead of it"): fixed for all of them at once, checked by its own test
  and no fight replayed. Pulls, pushes and statuses with no damage can't miss any more (they could, by the NPC's
  level against the player's).
* The 4th Cohort's four kinds in Western Thanalan only auto-attack here; retail's cast too (`combat.md`: 403, 866,
  308, 10, 404, 526, each seen once or twice in passing). Not built: no sighting long enough to say how often.

## Kawari Witness (2026-11-18)

* It ran (0.1.0, Bob's two Cape Westwind runs of 2026-11-18: 86 facts, all four hooks working). Noise found and
  taken out in 0.1.1: actions a director has an NPC use were "new" to its timeline (28879, 28880); every heal tick
  was a fact (ActorControl 1540, 40 of the 86); category 20 (a status gained) was listed with Toto-Rak's 30 and 31.
  Its `aftermath` began looking at the death it noticed a quarter-second late, so the scene that came with the
  fall wasn't in it: 0.1.1 keeps the last two seconds.
* It settles what retail can show. Lines here that say "untested in game" are about Kawari and stay as they are.
* Nothing reads `facts.json` back into the documentation: a fact is folded in by hand.
* The hand-written 46 are the guesses with a number to watch for; a guess stated only in words (which quest's NPC,
  which scene of several) is covered only where the quests' scene lists or the timelines' action lists catch it.

## Statuses enemies refuse (2026-11-18)

* Only Stun is in `status_resistance.json` (the only status retail's enemies were seen to refuse: Holy's). Sleep,
  Bind, Heavy and the rest are given in full every time, as before.
* How long an enemy goes on refusing Stun wasn't seen to end (48.6 s at the longest; 39.5 s in deea324c): forgotten
  60 s after the last that took hold, a guess. A use counts once it's 2.5 s old, which fits 96 % of retail's (the
  rest were refused a little sooner).
* The sixteen kinds that refuse it outright are those the captures show (two of them from one refusal each: 14542,
  14455); every boss not in them takes Stun as an ordinary enemy does until a capture says otherwise.
* The helpers' timeline was two files until 2026-11-18 (`combat.md`), so in every duty with helpers but one their
  recorded damage wasn't used; which duties were short (the Copperbell Mines' or all the others') depended on the
  order the server's folder listed the files in, and none has been played since the merge.
* An NPC stands through its animation lock only after a cast on itself, by Cape Westwind's boss and his four alone;
  bosses whose timelines carry `animation_locks` (most) now stand 2.1 s or so after such casts where they walked off
  before. Not checked against another duty's recording.

## A territory's own navmesh (2026-11-14)

* The territories of Mor Dhona's level do differ (309's own collision is 15,815 triangles smaller than 156's, Bob's
  server), but no run has yet started on 309's own navmesh: whether the lancer's way from its spawn is straight now
  isn't seen. A battle entered before its territory's file is made still starts on the old one (about 30 s).
* A walker goes up a bank only the navmesh has ground on after waiting 2 s at its foot (`up_the_navmesh`, unplayed);
  retail's doesn't stop. The collision's walk and the navmesh disagree about steep ground everywhere, not only
  there: the walk should take a bank Recast would, rather than be let through afterwards.
* A layer whose layer-set reference is of a kind physis doesn't know (`has_layer_set` says no) is left out of the
  collision now, as it already was of the spawns; if such a layer holds walls, NPCs walk through them.
* Every territory of a shared level makes and keeps its own navmesh and collision (disk, and a background build the
  first time each is entered). The old shared files (`l1f1.nvm`, `l1f1.col`...) stay on disk unused.
* A timeline action left out for range isn't used later: an NPC kept from its target misses those actions.

## Quest battles' line-ups (2026-11-14)

* Not played: 64's still reaper and its two event NPCs, 65's seven event NPCs and held generators, 22's and 24's
  watcher. Each event NPC is brought out with `director:spawn_bnpc` from its layer, as 59's and 60's onlookers.
* 65's bound Scions stay through the second part; retail deleted them 232 s into Bob's run (why isn't known: the
  player far off, or the script).
* `battle-sim`'s line-up check knows only what the captures have: a battle with one run can't tell a watcher who is
  always there from one who was that time, and "never moved or acted" in one short run may be an NPC no one reached.
  Duties aren't checked this way yet (`duty-sim`).

## Stability (2026-11-14)

* **Not played yet** (`stability.md`): panics kept to a connection or a step of the world, `kawari-run` restarting a
  server that ends, a stream out of step dropped after three unreadable packets, the world ending itself after 180 s
  stuck, bots made without reading the game's files. The release build with `panic = "unwind"` builds here (without
  Oodle), and `kawari-run`'s restarting was run with stand-in servers; the world server itself hasn't run (no game
  files here), so a real panic in a release build is first seen on Bob's server.
* After a panic in a step of the world, what that step was doing is half done (an actor half spawned, a message with
  no answer). The player it concerned may need to log out and in; the log says which step.
* A panic while one of the three `std::sync` locks is held (`collision.rs`'s loaded list, `bot_rotation.rs`,
  `core/src/packet/remap.rs`) poisons it: collision and rotations then answer as if they had nothing until a restart.
* The world bots' start-up (45 s with no one able to log in, every start) should be about a second now; unmeasured.
* Why a busy connection loses its place in the client's Oodle stream is still unknown; only the consequences are
  shorter now.
* The client's own crashes with no cause found: the Stone Vigil's exit (2026-11-07) and the teleport of 2026-10-27.

## Networking (2026-11-14)

* The first build with frames (`63a5f8c`) didn't load into the world: Initialize shared a frame (fixed the same
  day, `networking.md`). The fix is unplayed too; whether any other packet needs a frame of its own shows only in
  play (retail's frames say none does).
* **Not played yet**: segments sent as one frame per turn of a connection's loop, `TCP_NODELAY`, the capture written
  out every 250 ms, sheets kept, the world's larger inbox (`networking.md`). The first thing to watch is a login and
  a zone change (the largest bursts, now a few frames instead of hundreds), and a zone change with packet obfuscation
  on, which no test covers.
* A capture can miss a connection's last 250 ms when a bundle is made or the server is killed (a `!mark` is written
  at once).
* Others' movement is still sent every 500 ms; retail's is about every 313 ms. It needs movement taken out of the
  behaviour tick into its own step (`networking.md`, "Not built"), to do by itself after the above has been played.
* About seventy game-data lookups still read their sheet on every call (`GameData::kept_sheet` is there for them);
  the database is written on the connection's task.

## Bob's Chronofoil captures of 2026-11-12

* 1003 needs no script: retail finishes it with 3871 ([Quests](quests.md#quests-finished-together)).
* Quest battle 68 (Parley in the Sagolii, 2026-11-12) is from one won run: no lost run, the boss's 1098 and 1099 do
  nothing (no effect seen) and his 1056's statuses 293 and 294 last a guessed 30 s; not played in game.
* The Paladin's 1056-1059, the White Mage's 1080-1083 and 1162 (2026-11-12) are each from one run (1162 three), none
  played in game. Their enemies' timelines (`Lemur_6` … `Kamapuaa_1942`) are what they did in that run: the restless
  raptor and the Kamapuaa only briefly. The yarzon bleeders' 909 (cast on itself) showed no effect, so it does
  nothing; the green lavers' 316 gives status 151 for a guessed 30 s.
* Quest battle 63's sequence 3 waits for both the first wave and the boss under 70 %: in every run the wave fell first,
  so which one retail waits for isn't known.

## The Arcanist and Summoner quests (2026-11-12)

* Fourteen quests from Bob's Kawari Recorder export of 2026-11-12 (453-461, 1091-1095, 1103, 5466; `quests.md`) have
  no Chronofoil capture: their variables and notices are retail's, but most scene numbers come from the listeners'
  order and their flags are the fork's usual ones; the ones the export's field fights caught (455's 8 and 9, 458's 12,
  460's 22 and 23, 1094's 3, 5, 6 and 8) agreed. Grimoire Fandango's (460) scenes 14-36 are read from what each does,
  not that order; Over the Rails' (458) scene 20, a cutscene, and Shadowing the Summoner's (1093) 3, a
  ScenarioMessage, aren't played (nothing showed where); the bars of 458's and 459's landing boats are the sheet's
  EVENT_ACTION_WAITING2_MIDDLE, not seen. None is checked in game.
* **Their quest battles** (50-53, 79-81, and 65 for 521; `quest-battles.md`) come from one or two Recorder runs each:
  the rules that move them on (how many down, which health mark, how long after) are the ones that fit that run, and
  the enemies' timelines are what they did in it (an action seen once has no `every`). Not played: Sinking Doesmaga's
  (53) Doesmaga and his lackeys as event NPCs at the bow before his cutscene (the zone's own; retail took them away),
  Pincer Maneuver's (52) other grimoire (EObj 2002520) fading with the one picked up, Austerities of Earth's (80) dark
  summoner's Light Succor on his Ifrit-Egi (it heals only him), Y'mhitra's Stoneskin on you (79-81), the Echo's
  "strength beyond your limits" on a retry (81, 65; LogMessage 3212). Sequences retail never reached in these runs
  aren't scripted: 81's 4-6, 79's 6, Over the Rails' (51) talks 101 and 102. Statuses whose length wasn't seen: the
  Topaz Carbuncles' Curl (310) and Storm's stun, 80's Gravity Force's Heavy. Austerities of Wind's (81) quest line
  (LogMessage 3675) comes as its closing scene ends, as retail's; Escape from Castrum Centri's exit to Ul'dah faces
  rotation 0 (retail's facing isn't recorded). The ocn_o1e2 drop-in (51, 53: aboard the Morningstar) is new and assumes the
  level's LGB is `planmap.lgb`; none is checked in game.
* The hired fists and bow of 1093 (BNpcBase 1946, 1947) were never seen acting (Bob teleported away): their timelines
  are just the melee and archers' auto-attacks. The Allagan mirrorknights' Gust (917) never hit anyone, so its
  potency is a guess.

## Quest enemies from captures (2026-11-11)

* The 24 kinds of quest enemy added from Connor's captures (quests 986 to 3883, `quests.md`) have timelines from only
  a fight or two each: how often an action came is the median of the few gaps seen, or a guess at the pace where only
  one use was seen. 431 (BNpcBase 2893's 1.2 s cast) is left out, its effect not recorded; 878's damage type is a
  guess (slashing). None is checked in game.

## Patch 7.58h1 and upstream through `b549c14e3` (merged on `upstream-sync` on 2026-12-02, unplayed)

* The server takes a 7.58h1 client (2026.11.25.0000.0000) only. Bob logged in with one on 2026-12-02 (build
  `527791975`): the login, Limsa Lominsa, Western Thanalan, the Waking Sands and back, a `!mark`, and nothing in the
  log's problem lines but the Waking Sands' navmesh (below, known). That is all of 7.58h1 that has been played; every
  other opcode, upstream's and the fork's, is as read from his executable
  ([Fork Opcodes](opcodes.md#finding-them-on-758h1)). The first 7.58h1 retail capture (94c18fec, 2026-12-02) agrees
  with every packet of both files it holds (123 of them), the two notices apart, which it corrected.
* Client packets nothing names, seen in that session: 764 and 758 (8 bytes each, at login), 980 (632 bytes) and 583
  (32 bytes) on entering a zone. Each is a request the client builds itself (`client_writes.py --near`); what they
  ask isn't known, and nothing was seen to wait for an answer.
* **Transcribed quests that may still hold retail's order literally** (a sequence with several steps that the
  transcription didn't make a group of; found on 2026-12-02, when five of capture 1277d60a's did and six older ones
  were rewritten): Search and Seizure (230: four spots, each a range, an enemy and a writ; its third spot's counter
  moved with a talk in the one recording, which no rule explains yet) is known to; 311, 736, 803, 1162 and 3871 were
  finished by hand before and 223, 224, 227 and 229 hold hand-written counts, none re-read since. In another order
  than the recorded one such a script sets the wrong variables: the journal's counts and the objects' sparkles go
  wrong, though the quest still ends when the recorded last step is done.
* The enemies of capture 1277d60a's side quests (18 in six `QB_GaiUsb*` layers of Eastern La Noscea) are as retail
  spawned them (level, HP, flags, spot); what they hit for was recorded on a level 52 Paladin, twenty levels over
  them, so the two new timelines' `recorded_amounts` are low for a character of the quests' level. Unplayed.
* Quests done on Bob's retail character at the start of capture 1277d60a that have no script here and that no quest
  in `quests_finished_with.json` finishes: 156, 159, 198, 374, 382, 675, 1039, 1042, 1043, 1046, 1136. Either played
  outside the captures or finished with another quest; not known which. Whether Call of the Sea's successors (3872,
  3873) finish old quests with them isn't in a capture either.
* **EventResume16 (244) and LotteryDailyBoard (379)** are picks from a group the client handles identically (244,
  263, 379, 407, 421, 544, 815, 900, of which upstream has 263, 407 and 421): they work whichever retail uses, and a
  retail capture on 7.58h1 with a Mini Cactpot ticket and an arcade machine's swing would say which it is. (The
  notices were picks too until capture 94c18fec: 440 and 446.)
* Retail packets nothing names, in capture 94c18fec: 24 server opcodes (328 with 104 bytes and 542 with 808, 17 times
  each, at every zone change; 559, 598, 809, 837 a dozen times or more) and five client ones (758, 764, 822, 593,
  990, 8 bytes each). The same kind of gap as on every version; none is asked for by anything the fork does.
* Five of upstream's client opcodes are corrected in `fork_opcodes.yml` (`corrects:`): UpdatePositionHandlerInstance
  417 → 466, ApplyFieldMarkerPreset 681 → 439, EventYieldHandler16 222 → 105, EventYieldHandler32 362 → 301,
  CreateLocalLinkshellRequest (the text answer that names a retainer) 734 → 285; and
  EventYieldHandler128, which upstream doesn't know, is 625. The build says to remove each once upstream changes its
  own. Upstream's UnkSocialEvent (706) is written by nothing in the executable the way packets are; left.
* Six client packets aren't written the way `tools/opcodescan/client_writes.py` reads, so that check says nothing
  of them. Four were found another way: ReadyCheckResponse 402 and TranslateFurniture 452 from the same function on
  both executables (0x960f44 → 0x962124, 0x1a48bca → 0x1a49aaa), PingSync 134 from its builder, UpdateAdventurerPlate
  502 by fingerprint. EquipGearset2 and UnkSocialEvent are upstream's placeholders (unknown to it on 7.58 too).
* Upstream's sizes for CrossRealmListingsRequest1 and 2 (56 and 40) are shorter than what the client writes (80 and
  64), on 7.58 too. Left as upstream has them: the Party Finder isn't the fork's.
* Upstream sends InventoryTransactionFinish after a discard since 7.58h1; the fork hasn't set that against a retail
  discard.

## Upstream through `fafc3f0` (merged on 2026-12-01, in `master` since 2026-12-02, unplayed)

[Upstream Merges](upstream.md) has what changed. Not known until Bob plays it:

* Nothing of the merge has been in game: logging in with a character from before it (the database catches up as it's
  opened, [Saving](saving.md#upstream-changes-its-schema-in-place)), a duty and its exit, a quest battle (its loss, its
  win, a logout inside it), Teleport, Return, an aethernet shard and an aetheryte ticket, a lift and Aleport's ferry, a
  shop, a gearset, the mender.
* Upstream's housing (wards by number, placards, estates in the database, the residential ferries, estate teleports)
  is new here and no part of it has been set against a retail capture by the fork.
* Upstream's zone safety check sends a zone change to a duty's territory, a house or a ward that names no instance to
  New Gridania (132). The fork's duties and quest battles make their instances themselves; a script's
  `change_territory` into such a territory would be turned away. None does today: the 24 territories the fork's
  scripts and their fixtures change to (129 to 1360) have no ContentFinderCondition and no housing use (TerritoryType,
  read through the harness on 2026-12-01). A new script's might.
* A duty's director is made before the zone's objects now (upstream's order), a FATE director after it: what took
  `directors.first()` for the FATE director in a duty's instance no longer gets it. Duties have no FATEs, so nothing
  is known to break.
* `teleport_query` on the server's actor is cleared when the actor is made for the new zone, so upstream's own reading
  of a teleport's landing (ZoneIn's 110) only holds within a zone; the fork's `teleport_reason` carries it across zones
  as before. Whether upstream means to keep the query isn't known.
* Upstream's `Collect.lua` still prints `player.gil`, which upstream removed (its message says nil); left as upstream
  has it.
* A character saved in a private area (an inn room) before the merge comes back into a public instance of it once.
* Upstream's `clippy.toml` disallows `serde::Deserialize`/`Serialize` (it derives through `serde_derive` now) and
  `std::sync::Mutex`. The fork's own files still derive through `serde` in 16 places and name `std::sync::Mutex` once:
  they build, and only a clippy run complains (the fork's CI runs none).

## Upstream 7.58 (merged on `upstream-sync` on 2026-11-11)

* The item operations are counted from ItemOperation's opcode + 1 (upstream's finding, 2026-10-31), 615 on 7.58h1:
  the fork's retainer, saddlebag, repair and gearset operations keep their offsets from it. The mail actions are the
  letter packets' opcodes (upstream's).
* Upstream's chat distances (Say and custom emotes 20 yalms, Yell 100, Shout everywhere, 2026-11-02) apply to players'
  messages; the world bots' and NPCs' own lines don't go through them.

## Upstream 7.57h1 (merged into `master` on 2026-10-21)

* Automatic opcodes after a game update ([Fork Opcodes](opcodes.md#every-opcode-after-a-game-update)) haven't run on a
  live update yet, only against Bob's 10.06, 10.16 and 11.03 executables. About 17 server packets come from candidate
  lists (the notices, EventResume2/4/8, InitResponse and PingSyncReply, the inventory packets): a wrong pick shows as
  that packet doing nothing (10.16 → 10.06 also leaves three Crossworld linkshell packets among 12 candidates). 14
  client packets aren't found and wait to be learnt by size. The scrambler tables aren't found automatically (no
  pattern found for them); the item operations and the mail actions follow the found opcodes since 2026-11-11.
* The fingerprints' second dispatchers don't read a `sub` then `cmp` on the opcode (7.58's ItemMarketBoard pair), so
  such a pair comes back as candidates.
* Four fork opcodes have no finder, because their code is the same as other packets': RequestPlayerRetainerInfo,
  GatheringPointPhase, ItemMarketBoardInfo and ItemMarketBoardSummary. After a patch only the fingerprints find them
  (the two ItemMarketBoards as a pair of candidates).
* Size-change warnings cover client packets only; a server packet whose layout changed in a patch isn't noticed.

* The merged server only takes a 7.57h1 client (2026.10.16.0000.0000). All the fork's opcodes are found for it (see
  [Fork Opcodes](opcodes.md#finding-them-on-757h1)), but only MarketBoardOpened and MarketBoardPurchaseHandler have
  been seen from a 7.57h1 client so far. EventNotice2 (834) and EventNotice4 (467) are retail's, from Bob's capture of
  the Limsa opening (2026-10-20).
  The fork's inventory operations (retainer entrust/withdraw/gil/market, `BASE_INVENTORY_ACTION` + 22..26) are
  assumed to keep their offsets from the new base (234), unchecked on 7.57h1.

## Duty Finder settings

See [Duty Finder Settings](duty-finder.md). Untested in game (2026-10-28).

* A party of real players still gets no bots for its missing roles (bots can't join a party the server keeps).
* QueueRoulette's layout isn't known: its settings are assumed to be at QueueDuties' place (byte 8) and only Limited
  Leveling and the loot rules are taken from it. A bundle with a roulette queued (Limited Leveling on) would settle it.
* The roulettes' daily bonus EXP (Leveling only) is a stand-in (`LEVELING_BONUS_EXP_FACTOR`), and the gil is the
  wiki's level 90 amount scaled down by QuestExpModifier, a guess; no tomestones or seals; no Adventurer in Need
  bonus; the bonus's own packets and log lines aren't recorded (no roulette in any capture).
* Lootmaster has no window: it plays out as Greed only.
* Minimum IL doesn't lower bots' gear; no capture used it.
* The Echo at a duty's start is known only for CFC 97, 101 and 107-110; the wiki's other Coils and older savage raids
  have none here. The Echo's wipe rule (three minutes, older trials) is the wiki's, not recorded.
* Echo's damage multiplier can push a hit past 65535 (the effect's amount is 16-bit): capped there.
* Explorer Mode: only the enemies, barriers and bots are handled; whether retail also stops actions, the duty's time
  limit (5400 s was still sent) or the coffers isn't checked.
* ContentFinderUpdate's and ContentFinderFound's retail flags and party makeup aren't sent (Kawari echoes the client's
  settings); the swift first-clear bonus (LogMessage 2163) isn't given.
* Bots waiting outside a duty with no room for them (a quest battle, a party bigger than the duty's) come back only at
  the next zone change after it.

## Party NPCs (Duty Support)

* Untested in game (2026-10-23). Whether the client builds its party list from ActorControlSelf 257, 276 and 1525
  alone, as retail's capture suggests, is the first thing to check.
* Recorded: the Marauder, Lancer and Thaumaturge (a healer's party) and the Conjurer (a tank's, 2026-10-28) of
  Sastasha, the Tam-Tara Deepcroft, the Copperbell Mines and the Bowl of Embers, at each duty's level
  (`party_npc::DUTY_LEVELS`); any other member chosen (other duties' members) is a Player NPC of that role, listed in a
  Duty Finder party list beside the party NPCs' slots. A duty not in `DUTY_LEVELS` gets them at their own level (15,
  the Conjurer 16). With a ranged damage dealer the client chose the Marauder, the Conjurer and the Thaumaturge in
  Sastasha (Bob's capture cc62ad94); a melee player's party isn't recorded.
* The Conjurer (2026-10-28) heals with Cure only: its Medica (29320; 1-9 times a duty on retail, with two of the party
  below 80 % mostly), Esuna and the instant Cure (29355) aren't cast. Its kit and heal line are medians from one run
  of each duty, untested in game; how hard enemies hit it isn't measured (`damage_taken` 1).
* With a player tank, Sastasha's tank lines (14298 at Chopper, 14303 after Denn) aren't recorded: nobody says them.
  Sastasha's start line comes 43.6 s in whoever says it; the Marauder's 14294 (said with no Lancer there) came at
  23.4 s in the one run that had it. The
  Bowl of Embers' Conjurer lines (14328, 14330) and the missing 13981 are from one run.
* The members' abilities that did no damage (26230, 29303, 29766, 29311, 29767, 25082, 25083) are only animations,
  and the Lancer's 29772 doesn't heal it. Their chatter in fights is at random every 150–400 s of fighting, not
  whatever made retail's members speak.
* The third set at 41 (2026-11-17, from seven Stone Vigil runs with a Paladin; untested in game): the Lancer's kit
  and the Thaumaturge's third spell and 29313 are built; not the Thaumaturge's 3269, 27839 and 17995 as the
  second boss was pulled, once a run (a limit break by the look of it: in all seven of the Paladin's runs and none of the Summoner's five, so
  it goes by the party, not the boss alone; Kawari's party NPCs have no limit gauge: Bob's call), the Lancer's 29778 (what calls for it isn't known) and 29771's heal, 29313's other targets, nor the
  Conjurer's 29318, Medica and Esuna. Where the Lancer goes for the bosses' big moves (`party_spots`' `dps` is the
  Thaumaturge's) wasn't measured.
* The bots' diamond formation (also the Player NPCs') is measured with a healer player only.
* Getting out of area attacks (2026-10-24, `server/dodge.rs`) is untested in game, and so is bracing when there's nowhere to go (which actions retail's members used then isn't recorded; party NPCs brace with the player classes' actions by their class and level, not their kits). Every Action sheet shape is
  dodged as it's drawn (circles, cones, lines, donuts, crosses; [Combat: area shapes](combat.md)): a donut's hole read
  from its omen's name (`sircle_AABB`, AA across and a hole of BB) is the reading of the name, not checked against the
  client's marker yet, and a hitbox from the model is whichever formula the startup check finds (see its log line) and
  untested in game. Every area attack a hostile NPC casts
  counts, even one that would do nothing to them; the margin past the hit edge (half a yalm) and the reaction
  (0.8–1.3 s, quickened to 0.5–0.9 s on Bob's request) come from one fight (Tam-Tara's last boss, two casts). A bot's own cast isn't interrupted: it slides it. Dodging in turn and keeping to a boss room's floor (2026-11-04) are untested in game; only Brayflox's Longstop's
  last boss names its floor (`arena`), so in every other room a dodger with nowhere on the floor out of everything
  can still go off it (the other rooms' floors aren't known: most dungeons' layouts have no such range, and the walls
  alone don't say where the floor ends). A dodger doesn't weigh whether it can reach a spot before the attack goes
  off.
  The safe spot is checked only for standing on the navmesh, not for a path there that stays out of the area.
* How hard enemies hit them (2026-10-23) is the players' scale times retail's ratio for each member (a third for the
  Marauder), untested in game. On retail the enemies stayed on the tank (the Lancer and Thaumaturge took 330 damage
  each in 30 minutes); whether Kawari's enemies stray onto them more isn't checked.

## Beastmaster (2026-12-29)

Built from one capture that ends at level 4 (65d51be7) and the game's texts; [Beastmaster](beastmaster.md). None of it is tested in
game.

* **Guesses**, each named where it's used:
  * a capture's odds, and where Gauge's five answers change;
  * a first capture's EXP at levels other than 3;
  * the second and third horns' places in client trigger 2420 and ActorControlSelf 1545;
  * a horn's 90 s recast beginning as its familiar leaves in battle, and the packet that starts it;
  * which of the two sets of kinship statuses is for while the familiar is out; which Evasion Up Cloud Skim gives;
  * when a combo's hit lands (at Wavering Heart's end) and that it doesn't lock its user;
  * how often Doom, Tail Screw's single digit (10 %) and a nullified element (10 %) take, and that bosses (rank 2 and up) are spared;
  * how much a drain gives back (half), what Keen Edge costs (1 % of maximum HP a tick), what a block lets through (80 %);
  * a familiar's health coming back out of battle, and which statuses its Tempered Releases give (by name and text.)
* **Not done**: Slow slows an enemy's auto-attacks but not its casts, Disease doesn't cut an enemy's
  healing, the party's resistance to Sleep, Paralysis, Petrification, Blind and Poison only shows, Flying Frenzy's familiar doesn't rush.
  Statuses for the party come as they land, not among the action's own effects.
* **Threaten** (46752) is among a familiar's actions with no text; when it's used isn't known.
* The Crucible, feeding and ranks (XBMContent, XBMItem, XBMPetParamGrow) aren't built: no capture has them.
* Beasts of duties that aren't built (37, 38, 43, 45, 46, 48, 49, 50) can't be met.
* Bulwark blocks since then too, for a fifth of a hit; a shield's own block strength and rate still aren't counted.

## Joining the other classes, Beastmaster and Blue Mage (2026-12-26)

* The ten classes' pairs (183/344, 181/131, 180/132, 179/310, 1134/1107, 191/271, 193/3, 192/597, 187/608, 189/534), 5490
  and 3192 are from one retail run (capture 811cb228), none played yet. From the client's scripts only: a no to each
  guildmaster but the Thaumaturges' (344's was seen), a reward window closed, 5490's and 3192's lines between steps and
  5490's wrong emote.
* **Not captured, so not scripted**: joining the Carpenters, Blacksmiths, Armorers, Leatherworkers, Alchemists,
  Pugilists and Conjurers from another class, and each class's first quest after joining (My First ...) unless its own
  row is in [Quests](quests.md).
* **Blue Mage can be unlocked and worn, not played.** Nothing was fought with it in the capture: its spells learned from
  enemies and the sets of active spells aren't built. (Beastmaster is, since 2026-12-29: [Beastmaster](beastmaster.md).)
* **Moves to a pop range** (2026-12-26): twelve older quests put the player on one of the pop range's points now, and five
  leave the layer filter's warp to the server ([questkit](questkit.md#transcribe)). Replayed, not played again. The
  Ultimate Weapon's (4522) move into 1053 keeps its spot: the same in all three runs.

## The South Shroud's side quests (2026-12-26)

* 727 to 732, 739, 742, 766 to 773, 817, 818, 1010 and 1011 are from one retail run (capture 7f31fa4c), none played yet.
  From the client's scripts and the Quest sheet only: the orders retail's run didn't take, 1011's talk and wrong emote,
  what 817's ACTOR1 does before both enemies have fallen and says in the last sequence, and the talks that open the key
  items (732, 769).
* Guesses: how often the enemies of BNpcBase 3, 8, 13, 16, 79, 81, 84, 86, 87, 311, 2187, 2241 and 2242 use the actions seen
  once in a fight (`every` in their timelines), and the potency of 320 (a quarter over an auto-attack, from one hit). The
  haste one BNpcBase 86 had (its auto-attacks 2.1 s apart after 55) isn't done.

## The East Shroud's side quests (2026-12-26)

* 711 to 714, 716, 720 to 723, 745, 970, 972 and 973 are from one retail run (capture c55dbc93), none played yet. From
  the client's scripts and the Quest sheet only: the orders retail's run didn't take, 720's talks and wrong emotes, and the
  scene a talk to one of 712's three opens.
* Guesses: The Blood Price's (745) bottle works at 50 % of a tyrant's health and under (it worked at 49.3 %, not at
  69.5 %); 970's EOBJECT0 is counted in UI8AL (it was the last found, so retail never sent it); how often the brought out
  enemies use the actions seen once (timelines 14, 15, 44, 762 to 764: `every`), and that 334, a boar's area, hits as hard
  as its auto-attack (it caught nobody). Their level 20 and 43 amounts are what a White Mage took, one to six hits each.
* BNpcBase 762 met from afar began with 430 on itself and 968 before it came close; its timeline begins with its
  auto-attack, as the quest's did: a rotation has no "only from range".

## Ul'dah's side quests (2026-12-25)

* 149, 150, 151, 153, 165, 167, 392 to 396, 571, 572, 1427 and 4779 are from one retail run (capture 2e60b331), none
  played here. By the client's script and the Quest sheet's listeners, not seen on retail: what people say while they
  aren't the next step (393, 1427, 4779), what an emote other than the one wanted gets (167, 1427), the scene for a
  closed trade window (149, 151, 394, 395: empty, so nothing shows either way), and 393's six asked before its two.
* 153, 396, 571, 572: retail's run had every use, search and kill count; whether one can fail isn't known.

## The side quests of 2026-11-18

* Fourteen quests transcribed from one capture (dba9b575), none played: 38, 222-230, 337, 339, 1210, 1424. Who a
  talk was with is inferred for seventeen steps (the capture names client-side NPCs and objects by layout ID only):
  the three crates of 222, the three bags of 225 and the four workers of 226 are matched to their `EOBJECT`s and
  `ACTOR`s by the order of their scenes, which is how every other script of the kind goes but wasn't checked
  against the zone's layout. If one is wrong, that object answers with another's scene or not at all.
* 223, 224, 227 and 229: every kill gave its item in retail's run (4, 5, 4 and 2 kills). Whether retail's can fail
  to isn't known; here every kill counts.
* 230's four enemies have one action each from a few seconds' fight; base 778's auto-attack wasn't seen (870 here).
* 1210: six of its side talks (ENpcs 1005515 and 1005516 while the quest is open) aren't answered; the client's
  scenes and the sheet's listeners don't line up and they weren't read by hand.
* **1437, The Greatest Story Never Told**: scripted from the client's script and one retail run of its 27 paths,
  unplayed. Not seen on retail: the other two companies' and the other groups' objects; what a wrong emote does
  (nothing here); the scenes between puzzles (which is whose goes by the client's script). The emote each of the
  nine third clues wants is read from the clue's capitals at runtime (`GAME_DATA:emote_spelled_by`), never run
  against a game install: if a clue's line spells no emote the log says so and any emote is taken. The objects'
  Emote listeners are the Quest sheet's; whether the client lets the `???`s be targeted for an emote here is
  untested. A character with none of The Company You Keep done can't get past the first clue (the client's scenes
  cancel), as the client's script has it.

## Fall damage

* Mounted falls hurt since 2026-11-18 (one retail fall says so), unplayed. What a flying mount's take-off and
  landing look like in the client's position packets isn't known: the guard against hurting a flight (a drop that
  took far longer than a fall would) is a guess, and a mount that dives as fast as a fall would be hurt.
* Untested in game (2026-10-28). The formula fits the 19 retail falls whose height could be measured within 1.2 %
  (4 % at worst); falls higher than those measured aren't checked. The drop is from the last
  height the player stood at, as Kawari reads the client's UpdatePositionHandler: a fall that starts from a slope or
  a jump off a ledge counts from where they last touched the ground. Two retail landings 10.88 and 14.43 yalms down
  did no damage (perhaps onto a slope the client slid down, or into water); Kawari would hurt both. Falling into
  water, gliding and flying aren't checked: only mounted, dead and gimmick jumps are spared. In combat is Condition
  InCombat as Kawari sets it.

## Aethernet destinations

* Untested in game (2026-10-28). The gates and airship landings are taught after the last shard is attuned, after a
  quest completes and at login; a character that already had every shard is taught them at its next login. Whether
  the aethernet menu lists them at once without a re-login isn't checked. Rows with `Invisible` set outside the three
  cities' groups (later cities) are taken the same way, unverified.

## Facing at a duty's entrance (2026-10-30)

* Retail's facing is a recorded table ([Dungeons](dungeons.md#facing-at-the-entrance)); a duty not in it still faces
  the way its entrance rect does, which was wrong in most duties checked. What retail's facing comes from isn't known.
* Six weren't recorded (the player had already moved before the first position update). Haukke Manor's (1040,
  2026-11-02) is one run's ActorSetPos. Untested in game.
* Connor's captures haven't been through `chronofoil --layers` for duty entrances (found 2026-12-15, reading them
  for the quests finished together): of their 281 duty entries, 26 are ones the server wouldn't come in to as retail
  did. Entrance circles `entrance_circles.json` hasn't a layout for: territories 1036 to 1041, 1045, 537 and
  549 to 552. Facings `entrance_facing.json` hasn't: 235, 301, 302, 306, 319, 537 and 549 to 552. And 1335, where his
  capture 933b9471 turned players to -2.6037 and the table says -1.5705. Not written into the tables yet: Bob's call,
  since it changes where duties he has played start. The same goes for their parties' spots (2027-01-01): the captures
  have them for 35 more duties, 1036 to 1041 and 1045 among them, left out of `entrance_spots.json` with the circles.

## Client packets of the wrong size (2026-10-30)

* A client packet whose layout doesn't match the client's size now only warns ([Packet layouts](packet-layouts.md#client-packets-of-the-wrong-size-2026-10-30));
  the fields of a short layout read zeros past the client's bytes. CrossRealmListingsRequest2 (878) is 64 bytes on the
  client and 40 in upstream's layout, so it warns each time the Party Finder asks. Which packet the Waking Sands' door
  click came with in Bob's bundle isn't known (nothing logged the bytes); nothing else in the captures differs.
* Several packets in one TCP read ([Packet layouts](packet-layouts.md#several-packets-in-one-read-2026-11-10)): the
  lobby's fix (`take_packets`) and the zone and chat connections' (2026-11-10, the lost connection after a duty) are
  untested in game. The first reads of a zone connection (its setup, before `client_loop`) still take one packet each.

## Chocobo porters (2026-10-30)

* Untested in game. Built from nine retail rides (three routes); see [Travel](travel.md#chocobo-porters).
* Only stands 5, 15 and 19 have their route start; elsewhere the ride starts where the player stands, which may be
  off the route the client rides. A capture of each stand's ride gives its start.
* Which stands register another along with them (5 and 3 with 2, 24 with 21, 15 with 10) is a table of what was
  seen; the rule behind it, and the stands not seen, aren't known.
* The mount, the online status and `ChocoboTaxiStart` go as the client finishes zoning, not with the ActorSetPos
  before it as on retail. Whether the client minds isn't known.
* ActorControlSelf 263, 0, 928, 504, 930, 253 and 260 that came with retail's ride aren't sent, nor the
  EventFinish's 0x12.
* Logging out or disconnecting during a ride isn't handled: the character is saved wherever it was on the route.
* The checkpoints are only logged; nothing checks the client rode the route.

## Flying and riding speed (2026-10-31)

* Kawari sets ZoneInit's flying flag only where the character has completed the zone's AetherCurrentCompFlgSet, as
  retail does. Set 19 (A Realm Reborn's) comes with The Ultimate Weapon's reward since 2026-11-17, as retail's
  (`travel.md`); a character who finished the quest before then hasn't got it (the GM command gives it). Not yet
  checked in game, nor the riding speed.

## Party bots

* **Mitigation is only a brace or a tank's rotation** (2026-12-05, Bob: "are bots even using mitigation actions at
  all"): a bot uses Reprisal, Feint, Addle, a shield or its own defensive when an attack is being cast that it can't
  get out of (`dodge::choose_brace`), and a tank's rotation script uses its own in turn. Nothing is saved for a
  hit that's known to be coming without a cast (Thornmarch (Hard)'s are instant), and no party mitigation is timed
  to a duty's script. The healer bots' one heal, its heal for everyone and their gear at 50 were the fragility in
  his run and are fixed ([Party bots](party-bots.md)); the new HP at 50 isn't checked against the game's data yet.
* Stage 1 only (see [Party Bots](party-bots.md)): `!spawn playernpc` bots are in the party list only once invited,
  aren't level synced outside duties, don't follow you into another zone unless they're in your party, use
  single-target attacks and one heal only. The Duty
  Finder doesn't fill roles with them yet. In combat melee bots still stand on the same spot by their target. Bots are
  spawned as retail's chocobo companions are (for their nameplates' names): whether the client treats them as your
  chocobo anywhere else (the companion's bar, its commands) hasn't been checked. They run at NPCs' speed (6 yalms a
  second), so they fall behind when you sprint or ride.
* Bots' rotation scripts (2026-11-10) cover the ten jobs of A Realm Reborn and their classes; untested in game, checked
  with a lupa simulation against a dummy and against retail players' uses a minute. Not yet: the Heavensward and later
  jobs (Dark Knight, Astrologian, Machinist, Samurai, Red Mage, Gunbreaker, Dancer, Reaper, Sage, Viper, Pictomancer:
  no bots of them yet either), and, for the ten, what needs a gauge or system the server hasn't got: the Ninja's
  Ninjutsu is one spell (no Suiton before Trick Attack, no Huton, Doton, Katon by count), the Summoner's arcana and
  attunement are counted in the script, not the server (Gemshine is always the Ruby one), the Monk's Furies are counted
  in the script, the Bard's songs don't reset Bloodletter or build Repertoire and Soul Voice, the Paladin's Oath isn't
  kept, nothing past 50 on any gauge (Enochian, Polyglot, Paradox, Astral Soul, Beast Chakra, the dragon's eyes,
  Ninki, Kazematoi). Role actions (Lucid Dreaming, Second Wind, Swiftcast...) aren't used. Ability charges (Infuriate,
  Mudras, Bloodletter) are one at a time.
* Party bots' heals are still the bots' own choice (`heal_action`), not part of the healers' scripts.

## Quests

* **The 50 quests of Connor's Chronofoil captures** (2026-11-09: 521, 522, 978-986, 1001-1005, 1037, 1175, 1189-1192,
  1346-1363, 1442-1448, 3871-3884, 4521, 4522; Bob's dumps of 2026-11-09): untested in game, and each from one run
  (978-983 also from Bob's capture 689b15da; 1346-1347, 1352, 1356, 1358-1360 and 3879-3882 also from his b38956c9,
  which found 1346's and 1359's second waves never brought out). Written by `questkit transcribe`, so a line retail
  didn't play isn't there: talking to someone in a sequence where retail didn't does nothing, and the client's gating (IsAcceptEvent)
  wasn't checked step by step. Things done in any order are only where retail's variables showed a count with a flag
  each (talks, emotes, key items, kills); 1001 and 3871 were written by hand from their listings. Moves with no pop
  range of the quest's go to retail's spot (`change_territory` with a position). Quest battles 62 (983, three
  runs), 63 (1004, two) and 64 (1005, one: no lost run, and its worn-down ally never acted) are scripted, their
  territories taken to be copies of Coerthas and Mor Dhona from where their spots stand; 64's two talking event NPCs
  aren't put in the battle. 1651's 129, 1655's 527, 1874's 91 and 1988's 1286 give statuses whose length wasn't seen.
  **Cape Westwind** (5060, 4521) was reworked on 2026-11-18 from four retail runs after Bob's first test (five
  marks, all answered: [Quest battles](quest-battles.md)); the rework isn't played in game. Guessed: how wide his raised shield is (45° to
  each side) and whether every blocked hit is answered, 28874's unblocked damage. What the surface under the arena's
  ground is (the boss walked on it, under the ground Bob saw) isn't known: he's kept on the upper floor now, but the
  territory's layout wasn't looked at. Its drop-in names its territory because 1049's level isn't known here. **5061** (The Ultimate
  Weapon's last battle) is built since 2026-11-17 from two retail runs and not played in game (`quest-battles.md`;
  65 is since 2026-11-12). **Not scripted**: the Whorleater (Hard) (InstanceContent 20017, quest 1361): its quest moves on
  when it's cleared and lets out where retail did (`set_duty_exit`), but the duty itself doesn't exist yet. (Castrum
  Meridianum, the Praetorium, the Porta Decumana and, since 2026-12-02, Thornmarch (Hard) are in `dungeons.md`.)
* **The 21 main scenario quests of 2026-11-06** (518, 876, 878, 883, 884, 886, 887, 889, 890, 897, 910, 911, 912, 924,
  927, 938, 939, 940, 941, 3868, 3869; Bob's dumps and his two characters' runs, Chronofoil 130088ec and 3c56e09f):
  untested in game; a third character's run (Chronofoil 21f967d2, 2026-11-07, 876 before 518) matched every step,
  bar and scene. Lines for NPCs retail didn't play are numbered by the client's IsAcceptEvent order (Bringing out the
  Dead's ACTOR14-16 and 20-23 weren't talked to in any of the three runs).
  876, 890, 924, 3868 and 3869 complete 877, 896, 925, 926, 917 and 937 with them (retail's FinishQuests, no rewards).
  questkit's fixture for Following the Evidence (911) had EOBJECT3 and 4 the wrong way round: `fixture` matches a
  step's places to its listeners in the Quest sheet's order, which isn't always right (fixed by hand from the
  variables and scenes; since 2026-11-07 an existing fixture's base IDs win, so later runs keep the fix). Factual Folklore's key item on the beast (`event_item_effects.json`) gives retail's statuses
  and the fifth of its health, but what statuses 22 and 62 do to it isn't modelled.
* **The Waking Sands' 92219** (2026-11-06): it came in ZoneInit with Bringing out the Dead at sequence 2, the only visit
  after All Good Things in the captures (the third character's, 21f967d2, didn't go there); the layer that carries it belongs to ManFst405, a quest neither capture had,
  so it's taken from 876's acceptance (`layer_filters.json`). ManFst405 is Reclamation (520), whose completion moves
  the key on to 92220 (2026-11-11, `travel.md`; untested in game); what brings 92219 in before it is still the guess.
* **857, 517 and 3867** (2026-11-06, from Bob's dumps and three runs each, Chronofoil 650dbfd8, 0fd8bce0 and 48aaf6fe):
  untested in game. Lord of Crags' sequence 255 comes as the player leaves the cleared Navel (`onDutyCleared`), where
  retail sent it as Titan fell, as for the other duties' quests. All Good Things and You Can't Take It with You
  complete 871, 872 and 881 with them (retail's FinishQuests, no rewards); whether the client lists those as done
  depends on the completed-quest mask alone. Lines whose speakers retail didn't play are numbered by the client's
  IsAcceptEvent order.
* **850, 855 and 856** (2026-11-05, from Bob's dumps and three runs each, Chronofoil d65126c9, b4ce5e3f and 811eb9ff):
  untested in game. In the Company of Heroes has a line for everyone in every sequence, but retail was only seen
  playing the quest's own scenes: the rest are numbered as the client's IsAcceptEvent orders its targets (which fits
  every scene the client has), and the feasting tables' scenes are empty, so a wrong number there shows as nothing
  happening. As You Wish's destinations are put out by the client itself (no SpawnObject), as Battle Scars' palm wines.
  It Was a Very Good Year's enemy (base 1910) has a timeline from three fights; its hitbox isn't recorded.
* **The six quests after Brayflox's Longstop in Eastern La Noscea (3866, 840, 843, 845, 846, 848)** (2026-11-05, from
  Bob's dumps and three runs each, Chronofoil b766138c, 811b6f1b and 62c1dfe4): untested in game. Battle Scars' palm
  wines (layouts 4293291-4293293) are put out by the client itself on retail (no SpawnObject in any run); the server
  maps them to EOBJECT0-2 from the zone's layout, which replay can't check. That Weight counts any tainted water
  sprite the player kills; whether retail counts one killed by a party member wasn't seen (Bob was alone).
* **Ul'dah's Most Wanted (261) and its quest battle 19** (2026-11-05, from Bob's dumps and Chronofoil capture
  a763f0a0): untested in game, from one run. The second wave after the second of three thugs is down, and the 2 s
  the director waits on a death, fit that run; the quest's thugs' Feint gave Slow (status 9) on retail, which Kawari's
  Feint doesn't (nor is Slow modelled); how often the thugs' Feint and Heartstopper and the tougher thug's True Thrust
  come is a guess (each was used once). The gutless gladiator can be talked to again while his two are out (they
  aren't brought out twice); what retail does then wasn't seen.
* **On Holy Ground (264), The Rematch (265), their quest battles 22 and 23, and Paladin's Pledge (1055)** (2026-11-06,
  from Bob's dumps and Chronofoil capture accc33a9): untested in game, from one run each. 23's sequences 3 and 5 come
  where retail's player was (near the third pair, near the archers below the camp), which fits that run only; whether
  the ones along the way take the player on as they come close, and the background soldiers keep at each other, as on
  retail, is up to Kawari's aggro and the director's targeting, unseen. In 265 the second place searched first marks
  itself in UI8BH (a guess). The new NPC actions' statuses (59, 60, 99, 476, 829, 29167) last a guessed 15-600 s and do
  nothing. 1055's Paladin soul crystal comes from `finish_quest` as Seer Folly's does; Paladin's Pledge's
  GEARSET_UNLOCK (1905) isn't sent (what it unlocks wasn't looked at).
* **That Old Familiar Feeling (262), The Face of Thal (263) and their quest battles 20 and 21** (2026-11-06, from
  Bob's dumps and Chronofoil capture 941895d2): untested in game, from one run each. What brings each wave fits that
  run only: 20's second wave on a 30 s timer after sequence 3 (its first five weren't all down), both battles' third
  waves at once on the second wave's fifth (20) or sixth (21) down, 21's win on its leader's health reaching 0; the
  director hears of the first waves' deaths 2 s late, as 19's. Which way 254 and 255 are copies (Steps of Nald,
  Western Thanalan) is by the run's positions on their ground, not their TerritoryType. The NPCs' rarer actions
  (once or twice in the run) come about as often as that one run had them. Flash's blind, Fluid Aura's bind and the
  NPC Shield Bash's stun last a guessed 12, 6 and 6 s, and what statuses 13 and 15 do isn't scripted. In 263 the
  point of ambush found before both talks waits for them (UI8BH and BitFlag8 3, the client's todo); retail talked
  first.
* **Seer Folly (1079) and its quest battle 75** (2026-11-05, from Bob's dumps and Chronofoil captures 8d550e33 and
  dc565f7c): untested in game, from one run. What brings the second wave (the boss's adds down) and the third (the
  boss at 40 %) fits that run only; the QuestBattle sheet's other ten layout IDs (more raptors, bats, slugs and water
  sprites) never came, so whatever brings them (a bigger party? a longer fight?) isn't known and they aren't spawned.
  The allies' Regen, Stoneskin and Divine Seal aren't played, and the slug's Silence isn't enforced by the server
  (the client may grey out spells itself). Which of the empty scenes 3-5 EOBJECT0 and A-Ruhn-Senna play is a guess.
  ActorControlSelf 540 (sent with the soul crystal, the quest's HOW_TO_JOB) isn't understood. Equipping the soul
  crystal sends the class change as a weapon's does, with Kawari's ack first and no map markers (retail's ack comes
  after ActorControlSelf 57, and its map markers twice). Whether retail puts a job's crystal on by itself when a
  plain class weapon is equipped (a cane taken out while a conjurer, the White Mage's crystal in the armoury) wasn't
  seen; Kawari doesn't (only for a job's own weapon, as before). The class from the soul crystal over a gearset
  (2026-11-10) is untested in game.
* **The Lominsan Way (59)'s bomb phase** (2026-11-04, Bob's report after paralysis was fixed): Rive aimed at the
  player, 1769 hiding from the bomb and coming back, and the bomb's countdown lines are retail's now, untested in game.
  The Rive retail used from the hiding place about 3 s after the bomb was gone isn't played; what 1769 does if the bomb
  blows and 1771 lives wasn't seen (it comes back as after a kill). battle-sim doesn't check log lines or movement.
  Rive's knockback (2026-11-04) is untested in game, as is Rive keeping its facing when Heavy Swing comes the tick
  it goes off; the entry retail sent after it (kind 27, `00 80`, 1299) isn't.
* **Joining a class from another (177, 285, 286; the CLASSJOB unlock)** (2026-11-04, from Bob's dumps and Chronofoil
  capture d3379099, a Conjurer): untested in game. The other classes' are under "Joining the other
  classes" below. The server doesn't stop a locked class's weapon being
  equipped (the client refuses it). What 177 does for someone the client says
  doesn't qualify (its IsQuestAcceptQualified) wasn't seen: the answer it returns decides.
* **Changing class** (2026-11-04, Bob's bundle 20261104-135324 and Chronofoil capture d3379099): the reply is in
  retail's order now ([Quests](quests.md), "Changing class"), untested in game: whether that is what let the client
  change class again isn't confirmed. Still unlike retail: the InventoryActionAck for a weapon comes first (retail's
  after Equip and ActorControlSelf 57), the Equip and the stats come once more than retail's, and what
  ActorControlSelf 805 (after a gearset) and 3103 or 3101 (after its equipped container, by whether it has a glamour
  plate), all sent, mean isn't known. A gearset's moves are retail's now ([Quests](quests.md), "A gearset's moves"), untested in game; a slot the
  gearset leaves empty is sent as a Move from Equipped to the armoury, which no retail gearset showed, and the
  transactions' sequence is Kawari's item sequence (retail's is a counter of its own, e.g. 0x84482). The
  level-31 "All Classes" armour stayed on the level-1 Gladiator (`remove_incompatible_armor` checks the class, not the
  level); whether the client takes it off itself wasn't seen. A summoned pet isn't dismissed on a class change (only
  its hotbar is cleared, as retail's packets do). Another player's Equip carries the receiver's class.
* **The Gladiators' first two quests (253, 256)** (2026-11-03, from Bob's dumps and Chronofoil capture 208c3716):
  untested in game; each replays against the one run, played by a level 37 Gladiator, so 256's enemies' damage wasn't
  recorded (their timelines use the defaults). 256's marauders and Pfarmurl take any emote (the Quest sheet's emote
  listeners have no condition; retail's was 23). Its second sack's bit in UI8F (0x40) and the companions' empty
  scenes (13-16) are taken from the client's order, not seen.
* **Wrath of the Titan (516) to The Things We Do for Cheese (832)** (2026-11-03, from Bob's dumps and Chronofoil
  captures 44df02fc and c9145fdc): untested in game; each replays against both runs. The quest enemies' timelines
  (`GaiUsb*Enemy_*`) are from two fights each (one for 1889's 426, at retail's param 100 where its shared script gives
  50; one for 1887's 347). Trial by Turtle's EOBJECT1 and Hungry Hungry Goobbues' EOBJECT1-5 weren't used on retail and
  do nothing here. Wrath of the Titan's warp after its accepting cutscene is the Waking Sands' layer filter moving on
  (90344, one capture): anyone already past 516 gets 90344 there too.

* **The Twelveswood's story, Spirited Away (725) to Into the Beast's Maw (514)** (2026-10-30, from Bob's dumps and
  Chronofoil capture caa5e908): untested in game; each replays against its retail run and two more of other
  characters' (captures 1fac2416 and 2528a32d, 2026-10-30; `<quest>-1fac2416.json`, `<quest>-2528a32d.json`). Into the Beast's Maw needs
  the Thousand Maws of Toto-Rak, scripted since 2026-10-30 (see below) and untested.
  Sylphish Concerns' second destination's nibble (UI8CL) is a guess (it was the last in all three runs; the client's
  script never reads it). The quests' humanoid enemies (BNpcBase 55, 61, 62,
  64) use the Western Thanalan 4th Cohort's timelines (the same bases), not numbers from these fights.
* **The Twelveswood's story, We Come in Peace (3856) to Brotherly Love (724)** (2026-10-30, from Bob's dumps and
  Chronofoil capture 5fcc970c): untested in game; each also replays against capture 2528a32d's run
  (`<quest>-2528a32d.json`), and each but We Come in Peace against 1fac2416's (`<quest>-1fac2416.json`). The fixture
  maker read Presence of the Enemy's (719) kills in 2528a32d out of order and missed the last (it came 0.08 s into the
  box's scene, before it was answered): the fixture was put right by hand from the kills' ActorControl 6. Retail completed the old
  numbers of three (708, 717, 718) with the new ones, which Kawari does too (`mark_quest_completed`); what the old ones
  did on their own isn't known, and they aren't scripted. First Contact's (715) other emotes, Dance Dance Diplomacy's
  (3857) other-emote scenes and Presence of the Enemy's (719) box before the four are down weren't seen on retail.
  Retail's quest enemies' actions 364 (the ochu), 404, 475, 308 and 403 (719's ambushers) aren't scripted, so they're
  left out of their timelines; those timelines are from one fight each.
* **An event that combat breaks off** (Sylphish Concerns' first search in capture 1fac2416: an enemy hit the player 0.14 s
  into EOBJECT0's first scene): retail ended it with EventFinish result 11 and ActorControlSelf 140 `[handler, scene, 1]`,
  and the player searched again. Kawari doesn't break events off for combat, so neither is sent; the fixture leaves
  that attempt out.
* **The Company You Keep (Immortal Flames)** (682), **For Coin and Country** (685) and **Sylph-management** (513),
  2026-10-28: played through in game by Bob (bundle 20261028-220355, a conjurer); the others' lines in 682 go by
  IsAcceptEvent's order, not recorded.
* **A Hero in the Making** (511, 2026-10-28): played through in game by Bob. Retail talked to Tataru in territory 140
  (where she stands for sequence 1); the officers' lines (scenes 3-5, 30-32, 35-37) go by IsAcceptEvent's order, not
  recorded.
* **The Gold Saucer** (2026-10-29, [The Gold Saucer](gold-saucer.md#known-gaps)): untested in game. No chocobo racing,
  no Triple Triad (437 isn't scripted); the Jumbo Cactpot's claim is a guess (paid at the next talk) and its participant
  bonus missing; the Gold Saucer window shows nothing; no Gold Saucer bonuses. The Mini Cactpot's diagonal lines (6, 7)
  and The Finer Miner's Morbol and Titan weren't played on retail.
* **GATEs** (2026-10-29, [The Gold Saucer](gold-saucer.md#gates)): untested in game. Only Air Force One is played, so
  every slot holds one; Cliffhanger, Any Way the Wind Blows, Leap of Faith and The Slice Is Right aren't. The Gold
  Saucer's Air Force One (rows 74-76, territory 832, at :20) wasn't seen on retail since 7.4, only the Cieldalaes'. The
  entrance's first parameter and the opening's fifth are retail's numbers, not understood; the rank in the result is a
  guess (1 for S, as both runs); RideShootingEnd is retail's 40 bytes as they were. Where the duty puts the player isn't
  known (InstanceContent 62005 has no entrance; Kawari picks a pop range.) A GATE played is remembered for the
  connection only (logging out and back in lets it be played again), and from the Duty Finder's question rather than
  entering. The
  entrance's spawn lacks retail's 0x40000 display flag at the GATE's start; the place the GATE Keepers put you is 4.5
  yalms straight in front of the entrance (retail's was a little to one side.)
* **Fixed (2026-10-29, Bob's bundles 20261030-010154, -010830, -010939)**: the GATE Keepers' warp ended at the
  aetheryte, the entrance stood out all the time and couldn't be talked to, the screens didn't show the GATE; every
  arcade machine stopped at its coin (GoldSaucerArcadeMachine was read without its language, so no row was found); the
  Mini and Jumbo Cactpot brokers stuck in their quests' talk (Scratch It Rich and Hitting the Cactpot called
  `has_quest` with the event ID, which the server refuses; questkit's harness now refuses it too.)
* **The Mini Cactpot** (2026-10-30, Bob's bundle 20261030-102912): the first talk ever is retail's explanation, which
  ends the talk without a ticket (as on retail); the second sells one. The ticket itself never showed, the talk stuck
  until `!finishevent`: LotteryDailyBoard's 19 and 23 were two bytes early (fixed, not yet tested in game). Whether
  retail's explanation sells a ticket to someone who already has MGP isn't known (retail's player had none).
* **The MGP Voucher** (2026-10-29, Bob's bundle 20261030-021002): did nothing; fixed, not tested in game, and its
  packets on retail weren't recorded.
* **Warps** (2026-10-29, [Travel](travel.md#warps-and-their-conditions)): the ConditionFailEvent's packets are a guess
  (retail's success talk's); a warp with a ConfirmEvent doesn't play it (retail's airship and ferry didn't either.)
* **Mounting** (2026-10-29, [Chocobo companion](chocobo.md#riding)): retail's ActorControl 0 `[0, 1]` and 2 `[4]`
  around the Mount packet aren't sent, nor what it re-sends when you ride into a zone that has mounts. A companion put
  away by riding one's own chocobo into a zone without mounts isn't brought back. Places within a zone where mounts
  aren't allowed aren't known to the server.
* **The chocobo's colour** (2026-10-29): sent at login (ActorControlSelf 274); recolouring it isn't done.
* **The Scenario Guide** (2026-10-28, [Quests](quests.md#scenario-guide)): retail's order of the Grand Companies' three
  after 511 (681, 680, 682) is sent since 2026-10-29; whether the guide then shows 680 or 682 once accepted (rather than
  "Select a Grand Company") isn't known, on retail or here. The quest completed last is worked out from the completed
  quests, not recorded as retail must; a quest done out of the story's order (with `!quest` or ArchonEngine
  ControlPanel) could put the guide on an earlier step. Steps before the city's last quests and after We Come in Peace
  weren't in a capture. We Come in Peace (3856) isn't scripted.
* **Layer filter keys, where a step wasn't captured** (the table has every key any capture names since 2026-12-02,
  the Rising Stones' with them): the Waking Sands' 96535 is given from On the Properties of Primals (1191) reaching
  255, the first it was seen, but no capture was in the Sands between It's Possibly a Primal's end and then; the
  Rising Stones' 98264 likewise from 3882 at sequence 3 and 98268 from 1363 at 255; 98266 was never sent. What the
  Sands show after Build on the Stone (3878) ends wasn't captured (96536 stays). A visit in one of those gaps would
  say.
* **Legacy of Allag (1709) and Sanding It Down (1200)** (2026-12-08, from Bob's captures 9e8505e7 and 94d71514;
  neither played here). 1709's pairs were done first-then-second on retail: the other order's quest variables are
  the client script's flag with the rest assumed the same. Its four enemies fought once each, 30 to 40 s: two of
  their actions never landed (554 and 490: 970's and 966's amounts), how often two buff themselves (311, 424) and at
  what health two heal (120: 31 and 21 % seen, 35 here) are from one use each, and their hitboxes aren't recorded.
  The same capture was no nearer the Waking Sands after Build on the Stone ended (the entry above), and its escort
  never got further than 26 yalms from its owner (the entry below).
* **The Gift of Eternity's EVENTRANGE0 ambush** (1359, sequence 1; Bob's dump of 2026-12-09): neither run took it, so
  ENEMY0 and 1 stand where ENEMY2 and 3 stood relative to their range, moved to EVENTRANGE0's, with their stats (the
  same BNpcBases, 2890 and 2891), and scene 2 is played with scene 5's flags: a guess.
* **The Lancer's and Pugilist's class quests** (Bob's dumps and captures 06fceab1 and 01779132 of 2026-12-09; none
  played here): Spear of the Fearless' retail run used the key item on two of the four yarzon nests (EOBJECT2 and 3),
  so the other two's scenes (100, 98) and yarzons (ENEMY0-3) are the client script's, not seen; each nest's and
  pillar's other scenes (1-4, 93-99 odd, 87-91 odd: an inventory prompt and empty ones) are never played. What the
  client does with a nest whose yarzons are already out isn't known, so a second item use there sends two more. The
  two nests' yarzons retail never brought out (ENEMY0-3) are in the drop-in at nest 2's yarzons' places moved to their
  own nests, with those yarzons' stats: a guess. Courage of Stone's scenes 5 and 6, 10 and 11 (an empty scene and a
  pop message each, likely EOBJECT1's and EOBJECT3's) and 14 weren't played by retail and aren't here.
* **The Archer's class quests and quest battle 6** (Bob's dumps and capture 18cc0a29 of 2026-12-09; none played
  here): each archery butt has three client scenes and retail played the middle one, so the other two (a miss? a
  butt already shot?) are never played. What brings quest battle 6's boss and his five out isn't known: both runs had
  them as the player came by the same spot going east (not on a trip 8 yalms further north, nor 3 yalms away going
  west, nor standing 75 yalms from them), so the script takes 2 yalms of it. Its enemies' NpcYells 942 and 943 (one as
  most take the fight up, not all) aren't said; the boss's 1016 landed on no one in either run, so what it does is
  its script's guess (Trial by Water's water sprites' area hit); how often anyone's actions come is from two short
  fights. Leia's Legacy (161) stops at sequence 5 in the capture.
* **Three quests of Bob's capture ec09c9e2** (2026-12-09, a new Thaumaturge in Ul'dah: 345, 347 and 163, none
  played here). 163's five enemies each gave the quest's item in retail's run, so whether one can fall without it
  isn't known: every kill counts. 347's enemy (BNpcBase 12, level 5) has the timeline its base already had; in its
  14 s it used action 331 once (on nothing, 10.4 s in), which isn't in it. 303 finished 305 and 324
  with it and 307 finished 327 (`quests_finished_with.json`), which October's captures of the same quests (a
  Gladiator, an older game) didn't show: whether that came with a patch or goes by class isn't known.
* **The thirteen quests of Bob's capture 7b52c5a7** (2026-12-09: 1481, 1482, 1483, 1484, 1531, 1532, 1533, 1571,
  1573, 33, 36, 3186 and 164's acceptance; none played here). One run each, so where a sequence has several
  objectives only retail's order is recorded: the other orders' quest variables are the client script's flags with
  the rest assumed the same (1482's and 36's pairs, the talks of 33, 1531, 1533 and 3186; a flag retail's run never
  showed is marked in the script). 3186 (level 70) was accepted before the capture: its offer and sequence 1 are
  the client script's scenes with guessed flags and notice. 164 stops at sequence 1 (Bob only started it). Bob was
  level 88 against level 50 enemies, so the fights were 7 to 12 s (33's fourth, 60 s): the eight enemies' amounts
  are what a level 88 took, four of them used one or two actions (3120 and 2865 only a missed auto-attack), how
  often anything but 3379's 75 comes isn't known, and 33's archers (2863) and 36's 2853 keep the timelines quests
  1358 and 1346 gave their bases.
* **A quest's enemies when their player leaves without falling** (walks far off, teleports, logs out): they stay.
  Retail's leave when the player falls (built 2026-12-02, `quest_enemies_leave`); what it does in the other cases
  isn't in a capture.
* **Two followers** (2026-12-04): party bots follow their leader with their own code in `party_bot.rs` (navmesh
  first, the leader's footsteps where that fails), quest escorts with `server/follow.rs` (the leader's footsteps
  alone). The bots aren't moved onto `follow.rs`: they're played and work, and it's Bob's call.
* **You Have Selected Regicide's escort** (1190; rebuilt 2026-12-03 as a quest escort, `quests.md` "Escorts",
  unplayed since): what it does when its owner is further off than 38 yalms isn't in a capture (Bob remembers it
  staying where it is), nor what happens to it when its owner falls, nor whether the threshold can be used without
  it or how near it must be (8 yalms here, a guess). The ambushes of ranges 2 to 4 are Connor's run's, 5 and 6
  Bob's. From the threshold on (sequences 5 to 255: Kuplo Kopp, the second threshold's bar and scenes, the duty, the
  scene back in the zone, the reward) nothing has been played here; the script's steps match both captures.
* **Other quests' event objects of PopType 3** (2026-12-04): until then a talk to one had no `BASE_ID`
  (`quests.md`, "Event objects the server doesn't spawn"), so a quest script's `BASE_ID == EOBJECT…` branch for one
  never ran. 104 quest scripts have such a branch; which of them are PopType 3 objects that were reported as broken
  for another reason hasn't been gone through.
* **Map effects' barriers** (2026-11-21; on Bob's server they never worked until 2026-11-22: `kawari-navimesh` read
  ContentFinderCondition without a language and found none): only those in `resources/data/map_effect_barriers.json`
  are gimmicks (Castrum Meridianum's 0, 1, 5 and 6, from its script's packs; the Praetorium's 2, 3, 4 and 5 since
  2026-11-24); another duty's barrier a map effect
  takes down is still built into its collision and navmesh until it's listed. Which [timeline, state] puts one back
  (none seen: Castrum Meridianum's stay down) isn't known. Castrum Meridianum's navmesh and collision are made again
  whenever its list there changes (collision version 9 lists them; Bob's marks of 2026-11-24), and whether its four
  barriers then have collision of their own is said in the log as it's built ("has no collision of its own here") and
  at the duty's start ("isn't a gimmick"): unchecked until Bob's server builds it. The Black Eft's room is kept by
  `keep_in_room` (a circle of 24 yalms, its line's distance); the second and last bosses' rooms aren't (no complaint,
  their adds not measured). The three bosses' floors are Boss Mod's arenas, not the duty's own ranges (unknown); the
  second's taken square to the axes from where Bob's bots were held, not Boss Mod's third number.
* **Castrum Meridianum's shortcut before the last room** (Bob's mark of 2026-11-22, "shortcuts aren't appearing", after
  a wipe at the Magitek Vanguard F-1): the script has it only from the last room on (`SHORTCUT_LAST`, from capture
  6320ae56). Where retail's shortcut goes after the first or second boss, and when it first shows, isn't in any capture
  read: none wiped before the last room (281f92fb never showed 2000700 at all, as retail shows it only after a wipe).
  A retail run with a wipe at the second boss (or the duty's pop ranges from its layout) would give it.
* **The Scenario Guide's click opened no map** for A Hero in Need (1037; Bob's mark of 2026-11-19), most likely because it had
  stopped at a quest that isn't its own (2026-12-31, [Quests](quests.md#scenario-guide)); not yet seen to open since.

* **The Waking Sands' layer filter** is known from The Scions of the Seventh Dawn (90338) to The Black Wolf's
  Ultimatum (92221, at its sequence 255; what a visit with it at sequence 1 shows wasn't captured); later visits
  keep 92221 until their keys are in a capture read with `questkit chronofoil --layers --save`. That check only
  knows the captures it has been run on (the 86 in hand on 2026-11-15), and only the moments a capture visits: a
  key retail would give at a moment nobody captured can't be found by it. 90341 is keyed to Wood's Will Be Done (683) and the other
  companies' 684 (untested) and 685 (Bob's capture c99fe374, 2026-10-28); whether accepting 680 or 682 already brings
  it isn't recorded. Other zones with several layer filters send 0, as before.
  The server's own event objects there still follow the first filter for the territory, not the key. Untested in
  game.

* **Into a Copper Hell** (660) relies on quest battle 44's director (another branch) to set sequence 5 when the
  battle is won; without it the quest stays at 4 after the battle. Its duty step, like 245's, is forgotten if the
  player logs out inside the cleared Copperbell Mines. EOBJECT0's empty scene 11 (seq 4) does nothing here.
* **Absolutely Glamourous** (3018): retail only showed the offer (declined). The rest follows the client's script and
  3017: where ITEM0 sits at sequence 2 (UI8BL), the notices (sent without the item icons, which aren't known), and
  that Swyrgeim's scene 5 hands over ITEM1, are unverified.
* **A Wild Rose by Any Other Name** (510) moves the player after cutscene 50 with `change_territory` to the recorded
  spot (warp type Normal; retail's ActorSetPos used warp type 18). 510's ACTOR1 talk (scene 1) and 509's Tataru line
  (scene 5) were not played on retail.
* NPC trades of inventory items: the item stays in its bag until the script calls `take_handed_in_items()` (only Color
  Your World, 699, so far; the other scripted trades hand over key items). A new quest that trades an inventory item
  and forgets the call gives its reward for nothing.
* **It's Probably Pirates** (245) passes replay but hasn't been played in Kawari yet. Its duty step moves on when the
  player leaves Sastasha after its clear (`onDutyCleared`), by the exit or any other way out; retail's run only showed
  the exit. Logging out inside the cleared duty forgets the clear, so the quest stays at sequence 4. The
  sailors' and Yellowjacket's lines meanwhile (scenes 4, 6–20) are matched to them by order, unseen on retail. The
  quest's other unlock parameters (UNLOCK_LFG_PARTY, COLLECT_PARTY_UNLOCK, UNLOCK_ADD_NEW_CONTENT_TO_CF, the screen
  images) sent nothing on retail: the client shows them itself.
* Gridania's Lancer **Close to Home** (85) comes from its client script only, with a fixture adapted from 124's (no
  retail recording). The Archer's (123) matched retail's run as written (Bob's capture 18cc0a29 of 2026-12-09, from
  sequence 1: he'd accepted it before the capture), and Limsa Lominsa's Marauder one (108) since 2026-11-17 (his
  capture 0cafbf61). Gridania's three attune the simple way (no bar or nested aetheryte event), as 124's 2026-10-14
  fixture and 123's run showed.
* **Making a Name** (111) is the only way out of the Limsa opening's zone (181) in Kawari, as in Bob's retail run; if
  some other exit exists on retail, it isn't recorded. Its ferry back (scene 15, sequence 2) is from the client script
  only.
* **The Gridanian Envoy** (507) and **Call of the Sea** (674) were written from Sapphire and the recording without the
  client's script: dump them in the Quest Lab to check the scene numbers. Envoy's arrival positions are Sapphire's.
* Story quests stop after **Call of the Sea** (674), which hands over to Limsa Lominsa.
* Limsa Lominsa's story now runs to The Lominsan Envoy (546), the end of its own part, with every side quest in Bob's
  capture of 2026-10-21 (Rocks in a Hard Place, 471, from his dump of 2026-10-22). Retail also marked quests 398 and
  404 completed along with 397 and 402, as 464 with 543 (the scripts do it with `mark_quest_completed`); why (the
  sheet, presumably) isn't known.
* 412–415, 471, 544–546, 689 and 690 and quest battles 24 and 36 (2026-10-21) are untested in game; they pass replay and
  battle-sim. Their NPCs' and objects' base IDs were matched to retail's layout IDs by the scenes they play. Guesses:
  quest battle 24's territory 249 is taken for a copy of Lower La Noscea and 36's 280 for Western La Noscea (their NPCs
  are in those drop-ins); 24's first two corsairs fight once hurt (retail: when they noticed the player); 36's second
  half starts with `warp_players` where retail used a loading screen to the same spot. Bob's runs of 24
  (2026-10-22): the crash, the healing from afar and the fight through the cutscene are fixed (his third run); the
  distances that start each part, the conjurers' damage over time and the thaumaturges' Fire are fixed since, not yet
  retried in game. Sequence 3 came 4 s after the first arrow in the lost run and 1.3 s before it in the won one, so
  it isn't tied to their noticing you alone. Your own Ruin hit the corsairs for 46–50 where retail's was 38–43: Bob's
  gear (retail: Intelligence and attack magic potency 53, HP 223, defense 46, magic defense 82; Kawari 58, 245, 60,
  99; PlayerStats in the capture and the bundle, both Arcanist 14), about what 9 % more Intelligence gives. The boss,
  though, took 47 on both: retail's Ruin hit it harder than the corsairs with the same gear (47 to 41), which Kawari
  doesn't do (a lower defense for it, perhaps; not known). Damage *taken* doesn't depend on the player's gear in
  quest battles (recorded amounts). The boss and some adds have actions without scripts (see
  the battle's page). Adds still standing when a quest battle is won are stopped (`end_fight`); what retail does with
  them isn't recorded (every capture's won battles had none left), so they stay where they are rather than vanish.
* Quest battles' opening scenes now use retail's flags and EventStart flags (the UI stayed up, no skip button);
  untested in game, and which of the two the skip button needs isn't known. Quest battles 18, 37, 38 and 39 have no
  recorded opening and use the most common flags. Without a Doubt takes emote 12
  as the right one (the only one seen). The Lominsan Envoy's Zanthael yes/no (scene 2) is taken as the way back into
  the Command room, and its ticketers' later flights land at the next city's arrival, both from the client script
  only; A Mizzenmast Repast's scene 5 and Feint and Strike's EOBJECT0 (empty scenes) aren't played. Righting the
  Shipwright's ambushers use a timeline made from that fight (`RightingTheShipwrightAmbusher_170`), though base 170
  is in 19 open-world spawns too.
* 397, 402, 403 and 406 (2026-10-21) are untested in game. Their ambushers (402's two, 403's one) use the existing
  timelines of their BNpcBase (`TreeSlug_39`, `Bomb_17`), not ones made from these fights. 402's and 403's objects are
  also recognised by retail's layout IDs, in case their base IDs were matched wrongly (as Double Dealing's sack was).
* 466–469 (2026-10-21): their NPCs' and objects' base IDs were matched to retail's layout IDs by the scenes they play
  and the Quest sheet's listeners (the capture doesn't say). Double Dealing's sack of oranges was taken for EOBJECT2
  at first, so it did nothing (Bob's 2026-10-21 bundle); Loam Maintenance's three objects are matched by order
  (layouts 3929266–68 to EOBJECT0–2), untested. Double Dealing's emote takes any
  emote (the listener names none; Bob used 12); its EOBJECT1 and the EVENTRANGE0 exit listener weren't used
  on retail and do nothing; its ambushers lack the quest fields retail's SpawnNpc gives them (the player as owner,
  EVENTRANGE0 in the event field, flags 2), like the other quest-spawned enemies below. Plowshares to Swords counts every kill of ENEMY0 or ENEMY1 (each gave an
  item on retail, three of three; the listeners are drops, so retail may have a chance). Just Deserts' one-liners for
  the other NPCs (client script only) are played with HIDE_HOTBAR, a guess.
* **Just Deserts' quest battle** (29): territory 272 is taken to have Middle La Noscea's Bg, as 252 (so it loads
  `sea_s1f1`'s `QB_SubSea057_001`); if the golem doesn't appear, that's why. From a single run.
* **Lurkers in the Grotto's quest battle** (35): territory 252 is taken to have Middle La Noscea's Bg (so it loads
  `sea_s1f1`'s `QB_ManSea005_001`) from retail's positions; if its enemies don't appear, that's why. The boss's
  action 575 (every 6.4 s on the ally) has no action script, so it only auto-attacks, and the ally's 129 (on itself)
  is left out too. When the second wave comes (41 %) is read off a sparse health curve.
  Ul'dah's story stops after **Call of the Sea** (673), which hands over to Limsa Lominsa. The Ul'dahn Envoy's (528) later ticketer flights (Elyenora in sequences 4–255, L'nophlo in 8–255: a yes/no and an airship cutscene) send you to Limsa Lominsa's (POPRANGE1) or Gridania's (POPRANGE4) arrival from the client script's cutscene IDs only, unseen on retail; its POPRANGE2/3/5 are placed by order and retail's positions. Its Pugilist and
  Thaumaturge **Close to Home** (569, 570) come from their client scripts only: no retail capture, and their replay
  fixtures are 568's with their ITEM0 and ACTOR1 (ACTOR1's layout taken from the quest's todo location).
* Quest-spawned enemies take what brought them out from the current event's target (2026-10-27). For 3853's goobbue
  retail named the EVENTRANGE; whether Kawari's range events carry the range's layout ID as their target isn't
  checked. 307's layer doesn't set display flags 0x40003 as retail's spawns had.
* A bar broken off plays the quest's "...NO" scene in the five scripts that have `onEventActionInterrupted`
  (2026-12-09: 129 and 175 as retail did in Bob's capture 18cc0a29; 48, 93 and 377 from their `..._EVENTACTIONNO`
  parameters, unseen on retail). The other 140 scripts with a bar don't (`questkit clientcheck` lists those scenes as
  never played): which client scenes are their "...NO" ones isn't written anywhere but the client's empty scene
  functions, and retail played none for Steel Reason (981, capture da424662), so each waits for a recording.
* A hit on the player mid-scene ends a quest's talk since 2026-12-09 (`ZoneConnection::hit_in_event`), from two
  cases, both HIDE_HOTBAR | NO_DEFAULT_CAMERA (Spirithold Broken's scene 3 in Bob's capture 18cc0a29, Surveying the
  Damage's found scene 96 in 06fceab1). Whether retail does it for every quest event type, or for other scene flags
  than INVINCIBLE and cutscenes (which Kawari leaves alone), isn't known, nor what KeyboundOver, which came with both,
  does (it's sent with any hit that starts a fight too).
* Trial by Earth's tainted earth sprite cast Stone once in its only recorded fight: how often it casts is a guess
  (every 3 s), and its hitbox isn't recorded. Way of the Conjurer's fixture has some of the layout IDs Bob fought,
  not necessarily the ones that died.
* Like Mother, Like Daughter's quest battle (56): territory 291 is taken to have the South Shroud's Bg; the 80 % / 40 s
  and 65 % marks are from two runs (the 65 % from one: the lost run never got there); what brings the 1686 when the
  elementals haven't come is read as a 35 s timer from two spawns; the elementals' and the 1686's statuses (199, 17,
  9) last guessed times and do nothing; 1684's 863 has no effect scripted here; whom a conjurer heals is "the lowest
  below 40 %", retail's were at 11-74 %. Sylphie's own Battle talks come from her as an event NPC (kind 3); her
  standing there is a drop-in `event_npc` with `nonpop`, untested in game.
* Humanoid battle NPCs take their looks from BNpcBase's BNpcCustomize and NpcEquip, and for Trial by Wind's conjurer
  (base 1661) those gave a different person than retail drew (a Miqo'te, face 201, mouth 128: odd values); why isn't
  known (the row, the sheet's columns, or retail drawing him from elsewhere). The battle layers carry retail's
  `appearance` now; other humanoids (Yda, Papalymo, the Copperbell adventurers...) haven't been compared.
* QuestBattle row 54 doesn't name its quest (the server read 852182); a won battle falls back on the active quest that
  names it. Whether the other rows' Quest column is right was only seen through their battles working.
* Quest battles now take their ContentFinderCondition (level sync, ZoneInit); a quest battle that has none still
  syncs nobody. Kill EXP in them follows the duty rule (none while synced down), which retail's quest battles weren't
  checked for.
* Trial by Wind's and Trial by Water's quest battles (54, 16): territories 289 and 234 are taken to have the East
  Shroud's Bg from retail's positions (their NPCs are in `fst_f1f2`); if their NPCs don't appear, that's why. 54 has
  one run: its health marks (75/40/25 %), the conjurer's target order and its last arrival's kit (416, then 969 every
  3 s) come from it alone, and 416's status 57 lasts a guessed 30 s (unscripted). In 16 the lancers' 43 % yell line
  rests on five hits (43.0 % yelled, 43.2 % didn't), whom a lancer helps after his own yellowjacket falls (the
  nearest) is a guess, and the archer's Misery's End (103) is left out; the waves' "one enemy left" held in both
  runs.
* Trial by Water (92): the NPCs' lines are placed by the client script's text keys (the healer 13/14/21, the wounded
  Wood Wailer 9/15/20, Sylphie 18); which of the empty scenes (3, 4, 6, 11, 12, 16, 19, 22-33) belong to ACTOR4,
  ACTOR8-17 and EOBJECT1 isn't known, so those NPCs play nothing (as they'd show). ACTOR5, ACTOR6 and ACTOR18's
  layout IDs (3891735, 3816986, 3859524) are matched to them by their scenes, not by the game's LGB. The Cure's heal
  on the Wood Wailer isn't in Kawari's ActionEffect (retail's carried one).
* The mildewed goobbue's timeline (`MildewedGoobbue_355`) has no hitbox (none recorded) and casts on the lightning
  sprite's spacing, not retail's ~3.1 s.
* Monster timelines are keyed by BNpcBase, so 503's marshlights (base 187, name 901) fight as the coblyns that share
  the base (auto-attack 870 only; retail's marshlights also cast 516 once, about 6.5 s in). Needs per-name timelines.
* Duty, Honor, Country (551): territory 210 (w1e4) is untested in game (arriving at POPRANGE0, Owyne and Papashan there,
  leaving through the exit warp 0x2000D), as is EOBJECT0 (2001427) appearing in Central Thanalan in sequence 2; the
  client's (empty) scene 6, probably for a broken-off Waiting bar, is never played, and Kawari ends the event then.
* Quest battle 38: the sequence-4 trigger is a guess that fits all three runs; the second elite's falling line was never
  seen; the allies' Cure interval (8 s) is fitted; actions with no script are left out of the timelines (Rampart,
  Flash, Sword Oath, Foresight, Fracture, Bloodbath, Skull Sunder, Featherfoot, Second Wind, Shield Bash), so Garibald
  hits Papashan less often than on retail.
* Quest battle 38: Corrupted Tail (619) doesn't give Poison (retail: status 18, 30 s); the masked mage's spells come in
  its timeline's order from when it spawned, where retail's (Fire II, Fire, then Blizzard II ×4) starts when it's first
  hit; Thancred's Flash isn't used.
* Retail applies an action's damage when it hits (a player's cast about 0.57 s after its bar ends, though its
  ActionEffect comes 0.5 s before the bar ends); Kawari applies it at once, when its effect is sent (at the bar's end) and sends the target's UpdateHpMpTp just
  before the ActionEffect, so the HP bar can drop before the swing lands. (The result that follows, EffectResultBasic,
  is sent since 2026-10-21, see [Combat](combat.md).) Results for AoE targets other than the one shown aren't sent.
* A player's auto-attack shows animation lock 0.1, where retail sends the player's remaining lock (0.6 with a
  weaponskill, then 0.56, 0.11…, never below 0.1). Ranged classes' auto-attacks are action 7 at 25 yalms (Sapphire's;
  retail's Shot, 8, isn't in Bob's captures); damage types for classes other than Gladiator, Conjurer and White Mage
  come from their weapons; NPCs without a recorded hitbox count as 1.5 yalms for auto-attacks.
* PrepareZoning for quest moves goes out with hide_character 0 and flags 0; retail sent hide 1 with flags 1
  (HIDE_TERRITORY_NAME) for moves within a zone, 9 for airship flights and 8 for the warp NPCs (Bob's 2026-10-18
  capture, The Ul'dahn Envoy), so Kawari probably shows the territory name on in-zone loading screens. Every quest.
* NPC area attacks show their damage on the others they catch only as flying text (a one-target ActionEffect).
* Oh Captain, My Captain (quest battle 39): Fufulupa's Gut Rip (477; Critical Skill on himself before sequence 5) and
  Baldewyn's Rampart (10, once a run) have no action scripts, so neither is used (Heartstopper's recorded amounts are
  retail's critical hits, so its damage matches anyway); Fufulupa keeps his True Thrust, Feint and Leg Sweep rotation
  in the Heartstopper phase, where retail only auto-attacked (a rotation can't be switched off from Lua); the
  thaumaturge casts in a fixed order every 6 s, where retail used Blizzard II only with the player close; hitboxes are
  guessed (0.5). Quest 336's layout 3931797 is taken to be ACTOR1 (Baldewyn) from the client's script.
* Way Down in the Hole (320): in sequence 4 the client also offers ACTOR7–12 and EOBJECT0 with empty scenes (18–25);
  which scene goes with which isn't known, so the server just ends their events. The foreman's waiting scene (15) uses
  the usual talk flags; retail never played it.
* Event items: only the cast, the effect and the quest's event are done (the Casting condition with the cast, as
  retail's, `start_event_item`; a thrown one's too since 2026-11-11).
* Attuning to a main aetheryte outside a quest ends the event after the bar (`Aetheryte.lua`); inside Close to Home
  retail follows the bar with the aetheryte event's notice 0 (one argument, 0), which probably also gives the
  "attuned" message on its own, but a plain attunement hasn't been recorded to confirm it.
* Ul'dah's Close to Home: the client lets you talk to Momodi (ACTOR0) in sequence 1; its scene 7 only returns true and
  scene 6 is empty (as Gridania's 124 has 4 and 99). What retail does with it isn't known, so she just ends the event.
* A quest script without `onEnterTerritory` leaves an enter-territory event unfinished (the client waits). The fix (`02e22b5`) was rolled back with the first quest engine and not redone.
* Quest sequence/variable changes aren't logged or noted in packet captures any more (also lost in the rollback); use the captures' `UpdateQuest` packets or `//gm quest inspect`.
* `questkit replay` checks the scenes retail played and their flags (fixtures from Chronofoil), not what a scene
  shows: a scene the scaffolder guessed (marked TODO) can still be the wrong one with the right number. A progress bar
  broken off (retail then plays the "no" scene, e.g. 99 or 8) isn't replayed: Kawari's scripts get no callback for it.
  Unlocks sent as a quest completes are taken as the Quest sheet's (the server's `finish_quest`) and not checked.
* `questkit battle-sim` doesn't compare the NPCs' casts or yells, positions, enmity, or the player's health; one run
  per battle can't tell a health mark from a timer (Underneath the Sultantree's third pair, To Guard a Guardian's
  second wave, which came with five of the first six down rather than all six).
* The quest battle prompt is always allowed (`ServerRequestReply` result 0); retail presumably checks something.
* Unsolved Mystery's ambushers (BNpcBase 166, timeline `UnsolvedMysteryAmbusher_166`): one used action 426 on itself
  (status 204) about 2 s before it fell in Bob's capture b8432613; when and why isn't known (one use), so they never
  do. Their True Thrust's pace (8.8 s) is from three uses.
* Aetheryte tickets: only the Vesper Bay ticket's landing is recorded (the destination isn't read from its ItemAction
  Data, whose meaning isn't known). Item casts now come from the ItemAction's action; items with a cast there that
  retail uses instantly would now show one (none known).
* Gear coffers: retail's packets for opening one aren't recorded (Kawari gives the pieces as an event's items), nor
  what it says when the class has no set or the coffer is used in a duty (the client may refuse those itself). Only
  the Level 18 and 24 Weapon Coffers are filled in, from the wiki (whether a gladiator really gets the shield too is
  its listing's reading); the ward potions share the coffers' action and now say their contents aren't known.
* An Elezen bot's feet showed nothing in the glamour "keeper of the lilacs" (feet model 410, variant 1). Probably
  the same cause as the Hyur woman's Miqo'te legs (2026-10-27): the race rules weren't read at all (EquipRaceCategory
  in the wrong language), so nothing was left out; fixed, not yet seen in game. A glamour line whose name matches two
  items takes the later row, which may be the wrong one.
* The teleport crash of 2026-10-27 is put down to the retainer slots sent after dismissal ([Retainers](retainers.md));
  it was the one thing out of the ordinary in the packets before it, but the crash itself (inside the game) wasn't
  traced to that packet. If it comes back, its bundle and Dalamud crash log are wanted.
* Glamour plates: the second dye's bit (4) is a guess (only the first dye was seen), and what retail sends back for a
  dyed save beyond the plate isn't recorded (Kawari takes one dye and sends its slot.)
* Dressed to Deceive (574): which of each person's two later scenes is for being dressed isn't recorded (retail was
  played wearing the attire and played the first, 3, 6, 9, 12, 15); the other (4, 7, …) is taken as not dressed,
  with no progress. Amalj'aa Wrong Places' (622) other lines go by the order of the client's IsAcceptEvent.
* What Poor People Think's three paupers walk off and fade in their scenes (the client's WalkOut and Transparency);
  whether the server should take them away afterwards (they're the quest's listeners from sequence 2) isn't known, so
  it leaves them, as the client shows them.
* A Proper Burial's other lines (Marques' scenes 4, 7, 13 and 17, Ourcen's 18) go by the order in which the client's
  IsAcceptEvent offers each sequence's NPCs; retail played none of them, so which line goes with which isn't checked.
* For the Children's zombie and zombie mage (timelines `Zombie_18`, `ZombieMage_19`) were only seen at level 13. The
  same bases in Eastern Thanalan's open world are level 17 and never fought in the capture: the zombie's auto-attack is
  scaled from level 13, the mage's Thunder isn't (13 for every level). The zombie's Heartstopper (866, once, on no one)
  isn't modelled.
* Lord of the Inferno (343): its notice 3 is sent as the player leaves the cleared Bowl of Embers (`onDutyCleared`);
  retail sent it in the duty as it was won. Its others' lines in sequences 2-4 go by the order of the client's IsAcceptEvent (retail
  played none).
* The MSQ quests from captures 412ba91d, b166797f and 7d85c539 (783, 3863, 3864, 787, 786, 799, 800; 2026-11-01, three characters) are untested in game. Terror at Fallgourd's (3863) scene for a wrong emote (6) wasn't seen in any run: its flags are a guess (HIDE_HOTBAR), and only retail's emote 35 is taken as the right one. Seeing Eye to Winged Eye's (786) enemy put status 18 on the player at 16 in two runs and at 12 in the third (a level 32 character, the others 33); its 330 isn't scripted beyond the status. Power of Deduction's (799) violated corpse (EOBJECT0, empty scenes 5 and 6) isn't played.
* Retail's quest journal keeps each quest in its slot (UpdateQuest's index): finishing one empties its slot, those after it don't move up, and the next quest accepted takes the first empty one (Bob's Chronofoil captures of 2026-11-01: 786 stayed in slot 1 after 787, in slot 0, was finished). Kawari's journal is a list that closes up, and sends it all again after every finished quest.
* Key items thrown on the ground (2026-11-01, Rock of Rancor) are untested in game. How far from the spot the object can
  be is the EffectRange of the EventItem's Action (1276 for the firesand), which wasn't checked against the sheet (no
  game data where it was written; 2 yalms if it's 0): the server log says the radius and what it landed on at each
  throw ("Key item … landed at …"). Retail's Condition 4 (casting) during the bar is sent since 2026-11-11 (test
  `a_thrown_key_item_s_bar_is_a_cast`); whether moving cancels the bar wasn't seen (Kawari doesn't).
* Line of sight (`Collision::sees`, since 2026-11-02) goes from 1.5 yalms over each one's feet (a guess; retail's
  height and whether its enemies need sight for every action aren't known), to the target's middle whatever its size,
  and isn't checked for an NPC's sight aggro (`can_notice`) or for areas. Untested in game.
* Collision that's a simple shape (`kawari-navimesh`, since 2026-11-02) is placed as vnavmesh places it and checked
  against Haukke Manor's `bg.lgb` only (three walls, by their numbers); untested in game anywhere. Every zone's navmesh
  and collision are made again the first time it's entered after the update (collision version 4), which takes a while
  for open-world zones. What the shapes' materials mean (Haukke Manor's are 0x1000-0x17005, mask 0xFFFFFFFF) isn't
  known: all of them are kept, as walls and floors, so a shape that's only for the camera or for flying would stop
  walkers wrongly.
* `kawari-navimesh` can't make the Waking Sands' navmesh (territory 212, `wil_w1/evt/w1e6`): its level's bg path is empty, so it looks for `/collision/list.pcb` and panics (Bob's bundle 20261101-211113). Only the tool stops, run again at each visit; the world server goes on without a navmesh there (no enemies to move).
* Paralysis froze the player whenever a proc cut a cast short (2026-11-04, six bundles): the client waits after a
  proc for the server's next conditions, which retail sent 0.98 s after every proc and Kawari never did
  ([Combat](combat.md#paralysis-serverparalysisrs)). Now sent a second after each proc on a player, untested in game.
  A player in the middle of a progress bar gets the same; other statuses that may hold the client the same way (sleep,
  stun) weren't checked. Statuses whose param the scripts took from an ActionEffect's second byte may be wrong the
  way Paralysis's was (QB56Sprite_00313's 199 at 50, TrialByWindAdd_00416's 57 at 50, AcornArmageddon_00863's Heavy
  at 50): not checked. A cast cancelled by the player's death or a zone change leaves the Casting condition to the
  next condition update.
* Paralysis's durations came down 30, 15, 7 s as it was put on the same actor again (and once 3), which Kawari doesn't do; its chance (one roll in two) is the same whatever gave it. Whether a damage-over-time tick interrupts a progress bar wasn't seen.
* The quests from captures 9df4ff01 and 3a705e18 (743-763, 1104; 2026-10-30) are untested in game. So are 765 and 774-776 (capture a0149e5e, 2026-10-31) and 777, 778 and 782 (capture 20ef0e90, 2026-10-31; replayed against two more characters' runs, captures 9faa9bac and bd51ca23: the same steps). Big Trouble in Little Ala Mhigo's (782) bystanders in sequence 3 (ACTOR6-10, which the client accepts talks with) have no scenes: which of its scenes 14-20 belong to whom isn't known, and retail's talks to them weren't recorded; Bertliana's (9, 12, 21) flags are a guess (0x2000). In Wilred Wants You (778) ENEMY0 fell first in all three runs; talking to Wilred again after one has fallen brings it out again (either counts, as the client's script accepts both while UI8AL is below 2; what retail does then wasn't seen); He Ain't Heavy's enemy's 405 (a placed cast) takes its shape from the Action sheet, unchecked, and its 130 is one hit of two. Believe in Your Sylph's lookout
  emote relies on the client's StartEmoteEvent (fork opcode 401): the server doesn't check the player is in
  EVENTRANGE0. Its empty scenes (2, 4-6, 9-11) and Highbridge Times' and Tea for Three's other lines aren't played or
  go by the client's IsAnnounce order (retail played none). Where There Is Smoke's dusk bat's 475 (32 on the player)
  and its 181 self-heal (57; Kawari's 57 heals a fixed 52) aren't used. A Pup No Longer (1104) unlocks InstanceContent
  40001, retail's number; the Twin Adders' and Immortal Flames' versions aren't scripted.

## Central Thanalan

* Some of its monsters still weren't fought on retail: the Sun Bat, Spriggans, Cochineal Cactuar, Antling Worker,
  Amalj'aa, Qiqirn Scrambler and the guards deal the generic 12 %, and the numbers that are there are from a
  gladiator (a tank). Skills seen but not scripted: the Huge Hornet's Sharp Sting, and those listed in combat.md
  ("Open-world spawns"). Only the Star Marmot's and Huge Hornet's drops are in `Drops.lua`.
* Western Thanalan (140) has retail's spawn points from one walk around it (2026-10-18), so spots Bob didn't pass
  near are missing; most of its kinds deal the generic 12 % (damage was recorded for six), none of their skills are
  scripted, and only the Sun Midge Swarm's drop is in `Drops.lua`. Not tested in game yet.
* Ovjang (the hunt mark) stands at one of its spawn points; retail moves it between them.

## NPC conversations (Script Check)

* 34 of the 94 NPC and opening scripts leave client scenes unplayed (Script Check's "worth reading", 2026-10-27):
  mostly systems not built (Grand Company officer 1-10, retainer vocate 5-55, Wondrous Tails, Free Company, Triple
  Triad tournaments, the bicolor gemstone vendors' shops); see [questkit](questkit.md#clientcheck).

## Hunting Log

* Whole since 2026-11-14 ([Hunting Log](hunting-log.md)): the classes' five ranks, the Grand Companies' logs, rank
  bonuses, the ranks looked at. Not played in game yet. A finished rank and a company's entry are sent as retail's
  since 2026-11-16 (Bob's capture 216274f3). A log's last rank and its "Bump on a Log" achievement are retail's since
  2026-11-17 (his capture bb5fb70a: the Conjurer's). Not seen on retail, so built from the sheets and the wiki: a
  company's finished rank (and its achievement), and a company's ranks waiting on a promotion. Party members' kills
  aren't done. An achievement's item is claimed in the Achievements window since then (untested in game): ActorControlSelf
  941 `[6, 1]` isn't sent with it, how the client knows a reward is unclaimed isn't known, and an item Kawari gave
  with its achievement before can be claimed once more (nothing recorded those). Auracite (Kawari) backups and ArchonEngine ControlPanel don't carry
  the log.

## Achievement Certificates

* One certificate per 50 achievement points is the wiki's number, not checked against a retail character's points.
* When retail plays Jonathas' greeting (scene 0) isn't recorded; Kawari plays it to someone never given a certificate.
* The nested shop's five scene parameters (`0xF8380000, 248, 0, 0, 1`) aren't sent or understood.
* Auracite (Kawari) backups and ArchonEngine ControlPanel don't carry `player_currencies` (the certificate counts).

## Marketboard

* Retail refuses a search started a second after the last (error 0x70000001); Kawari answers every one. The u16
  after each item's count in a search reply is unknown (sent as 0). The search box's text isn't used.
* The purchase opcodes (MarketBoardPurchaseHandler 258, MarketBoardPurchase 610) are FFXIVOpcodes', not yet seen
  working on Kawari; the first purchase tells. They have no finders for the startup scan.
* Only Gridania's marketboard object has a script (`CmnDefMarketBoardGridania_00039`); whether the other cities'
  boards are other CustomTalk scripts hasn't been checked.
* What the search request's flag byte means (1 on the Weapons and Armor tabs, 0 on Items and Housing) isn't known;
  it's ignored, and every item of the category is listed.
* Searching by name isn't handled by the server: the captures had none, and the client seems to do it from its own
  item list, then open the item the usual way. Untested.
* Retail's order of a category's items isn't known (it isn't item level or ID); Kawari sends them by ID.
* A purchase doesn't send retail's inventory transaction for the gil, only the gil and item slots (as the NPC shops
  do); the upper 16 bits of a search result's count (1, 2 or 5 on retail) aren't known.
* Selling isn't there: players can put items up for sale with a [retainer](retainers.md), but those don't show on the
  board.

## Retainers

* Calling a retainer and their menu were tried on Kawari (2026-10-18 and 2026-10-20 bundles). The 7.57h1 opcodes are
  from the executable, not yet seen from the client except the marketboard's.
* The vocate's menu choices other than hiring and letting go (5 and 8 on retail) end the visit; hiring's yield 3 is
  answered with one 0, not retail's eight zeros on resume opcode 329 (upstream's EventResume8 is 513: which is right
  for 2026.10.06 isn't settled.)
* Approval to hire retainers (2026-10-26) comes with The Scions of the Seventh Dawn's unlock link 3 (granted from
  `RECORDED_QUEST_UNLOCKS` since its Quest row has no `REWARD…` parameter; until then the bell refused everyone). Whether retail
  also wants An Ill-Conceived Venture finished first (the vocate's own quest, which Kawari doesn't have) isn't
  recorded: no capture has a bell or vocate between the two. The vocate's answer before it (scene 3) is a guess from
  its scene's name.
* A partial gil withdrawal has no retail capture: the number is taken as the retainer's new total (Bob's client's
  40,000,000 for 20,000,000 more, 2026-12-16), so a part withdrawn is the total going down; unplayed, as are the
  gil replies' ContainerInfo and transaction (`retainers.md`).
* Retail sends a retainer's containers two or three times with an Equip in between, and ActorControlSelf 570/574 before
  their menu; Kawari sends the containers once. Scene 2's third number is guessed (5 − retainers hired).
* A retainer called at a bell that isn't in the zone's layout (one a player set down in a house) stands in front of
  the player: retail's place for those wasn't captured. The number in a retainer's spawn where a layout ID goes is
  known for ten territories and 0 elsewhere (`retainer_spawn_ids.json`); what picks it isn't known. See
  [Retainers](retainers.md). A new retainer is level 1 (retail 0) so the NPC has stats.
* Items on the market don't show on the marketboard and other players can't buy them; listings never end
  (PlayerRetainerInfo's time is 0, retail sends about a week ahead.) No ventures, no class change at the bell, no sale
  history (sent empty.) Withdrawn equipment goes to the bags (retail put a weapon in the Armoury Chest.)
* The lobby's character list doesn't show retainers (DistRetainerInfo is still empty).

## Damage formula (2026-11-10)

* Untested in game: the formula was fitted to retail captures ([Combat](combat.md)); Kawari's own damage wasn't
  checked against it with Bob's game data. Up to 50 it fits within 1-2 %; levels 51-79 and 81-89 between the anchors,
  and tanks past 50, are interpolated from the community's numbers, not recorded. Party bots use it too, so past 50
  they hit about three times as hard as before.
* Enemies more than seven levels above the player take what seven above do (0.81): further up wasn't recorded.
* Scaling added on 2026-11-12 ([Combat](combat.md)) that the captures can't check: Tenacity's and speed's coefficients
  (the community's 100 and 130), food's bonuses (no meal in the captures without a class change) and whether food or
  the party bonus comes first; materia's per-item cap (the captures' materia were all well under it). Bots get neither
  the party bonus nor food. Defense is taken against the recordings' characters' 8 % and 15 %, a median: their
  under-geared stretches (3-4 % at 24 and 28-29) recorded hits a little higher than retail's for someone geared.
* The Arcanist's Ruin at levels 3-5 did 0.79 of the formula (three groups; 8-45 fit), and enemies vary a little among
  themselves on retail (about ±3 % at the same level), which Kawari doesn't model.
* A quest battle's DPS status (1265) was only seen on an Arcanist; melee and physical ranged players get it too in
  Kawari. What it does isn't known (not damage). Whether the role statuses change damage taken isn't checked.

## Combat timing

* **Limit Break** isn't there. Retail's gauge is ActorControlSelf 505 (bars, amount, 10000 a bar, reason, 3 in Trust
  duties, 0): filled every 3 s in combat by 220 with 3 bars (8 players), 75 with 1 bar and 180 with 2 (4 players: 2
  bars only for the final boss), 140/220 in alliance raids (2 bars on trash, 3 for bosses, emptied at each boss);
  using any Limit Break empties it. Kawari's ActorControl table has 504 twice (SetStatusIcon and a SetLimitBreak) and
  a 4-value 505.
* Enmity: party members aren't put on an enemy's list at 0 when one of them engages it; Provoke adds 1 above the top
  (retail adds thousands); Shirk (25 % of the user's enmity to a party member) isn't done.
* Ground-targeted actions don't place anything (Asylum, Sacred Soil...). ZoneInit's flags in duties are 0x22 (+0x40
  for the recorder) where retail's are always 0x2A, and flying is allowed everywhere outside duties. Retail sends
  ActorControlSelf 1530 and 943 after the player's own spawn, and mounting's packets 0.58 s after the action (Kawari:
  together). StatusEffectList's header bytes 2 and 3 are the real and the synced level on retail.

* Over-time ticks aren't summed per target or put on the target's own phase, aren't scaled by Spell Speed and never
  crit; Lucid Dreaming's MP tick sends no packet.
* An enemy's **Slow** (9) slows the player by what its effect says (`gain_effect`'s fourth value), and the enemies' scripts
  that give one don't say yet (retail's: 20 for most, 15 to 60 for others). Item animation locks are 0.6 s.
* **When an action lands** ([Combat](combat.md#when-an-action-lands-serverlandingsrs)): an action in none of the captures takes
  the median, 0.8 s; an area's time on others doesn't grow with their distance, as retail's seems to.
* **A combo's share of the damage** (the damage effect's third byte, [Combat](combat.md#positionals-actionside_of-playerpositionalrear))
  is on the Samurai's actions and those with a positional; the other combo steps' (about 30: Riot Blade's 34 …) still say 0.
  The Viper's finishers had 42, 50, 56 or 63: how it's counted there isn't known.
* **What the tooltips list and the scripts don't do** (`questkit potencies`): cures as a status ends or is hit (Intervention's
  and Holy Sheltron's Knight's Benediction, Raw Intuition, Bloodwhetting, Nascent Flash, Damnation, Guardian, Riddle of
  Earth, Sacred Soil, Haima, Panhaima, Horoscope, Macrocosmos, the Liturgy of the Bell, Divine Caress, Heart of Corundum,
  Tengentsu's Foresight), Kardia's 130 (170 from 85), and Earthly Star.
* **The Samurai** ([Combat](combat.md#the-samurai)): **Meditate**'s rate (10 Kenki and a stack of Meditation every 3 s) is a
  guess: no capture has one. From 74 on nothing of the Samurai's gauge was seen (the captures are at 50), and Tengentsu's
  Foresight's healing is a guess at the usual tick.
* Kawari doesn't keep recasts itself, so it never refuses an action that comes too early (retail answers 582 "Not
  yet ready.", ActorControlSelf 700, with the elapsed time), and it acts on a request that arrives during a cast
  straight away (a second cast task beside the first), where retail answered one 1.4 s after it arrived, with the
  previous cast still on (Bob's Chronofoil captures). Black Mage's Astral Fire and Umbral Ice don't change MP costs,
  and there's no Recitation to make Scholar's heals free.
* Recasts of spells and weaponskills outside the GCD group (Drill, Gnashing Fang's own timer...) are sped up by Skill
  or Spell Speed as the client's GetAdjustedRecastTime does, but no retail capture has one to check the server's number
  against.
* Raise: Weakness and Brink of Death don't lower stats; status 418 isn't taken away on the first action; the stand-up
  doesn't wait the 3 s retail does; Weakness doesn't survive a death.
* Statuses: Temperance's healing bonus, the 5 s party auras (Temperance 1873, Asylum 1912, the bard songs), fixed status slots (retail
  keeps a status in its slot and leaves gaps; Kawari shifts them, so EffectResult indexes can be off), removed-status
  entries (retail: slot, status 0, source 0xE0000000), Arm's Length's Slow on attackers, and enemies' debuffs from
  Bob's captures (scan `enemy_statuses.csv`) aren't done.

## Duty clear rewards and enemies' gil (2026-10-28)

* Untested in game. The cleared bitmasks are indexed as upstream's unlocked ones (InstanceContent ID less 1, 10001,
  20001 or 30001), which isn't checked against the client: if it's wrong the Duty Finder shows the wrong duties as
  cleared. Characters that cleared duties before 2026-10-28 have none recorded, so each one's next clear counts as its
  first (the clear EXP and the bonus once more).
* A boss's EXP in a duty (since 2026-12-25) comes on top of its usual kill EXP for a player who isn't synced down; whether
  retail gave both isn't known (every player in the captures at hand was synced.)
* Enemies' gil is fitted to levels 15-17 only (uniform, so level 17's 9 gil comes about a fifth as often as on retail); whether higher-level duties' enemies follow the same factor isn't
  recorded. Which enemies drop is "spawned with the instance" in Kawari, which matched retail's dungeons' trash in the
  three dungeons; a duty whose script spawns its trash itself would drop nothing. Each player rolls their own amount
  (retail's other players' drops aren't in the captures). Open-world enemies give none (retail: three drops of 1 gil
  in 46 field kills, not modelled).
* Synced-down players get the clear EXP and the bonus as anyone does (retail's clears were all at the duty's level).

## Coffers and loot

* The wiki's loot lists are only in Sastasha, the Tam-Tara Deepcroft and the Copperbell Mines; their fixed-rate extras (a Triple Triad card, an orchestrion material) aren't given, and how many items a never-recorded coffer holds is taken as one.
* Untested in game (2026-10-22): opening, the rolls, the winner's item, the coffer fading out. LootMessages name bots
  by their actor ID; whether the client finds their names (they're in the party list) isn't known. Duty Support's
  personal loot (2026-10-28) is untested in game, and a full inventory then isn't recorded (Kawari says it couldn't
  add the item, and it's gone). Personal loot whenever only one player is there (Bob's rule, 2026-10-28: a party of
  bots too) is untested in game; retail's only one-player runs were Duty Support.
* A Greed or Need on a unique item the player has already isn't refused (retail answers 8). LootItem's `bonus` (set
  on retail's Aetherial Brass Wristlets, perhaps their random stats) is left at zero.
* Sastasha's coffers 98 and 100, the Tam-Tara Deepcroft's 15 and 119 and the Copperbell Mines' 59 and 65 were never
  opened in a capture and hold what their wiki lists say. An opened coffer coming back into range with some of its items
  decided isn't recorded (each of retail's 41 had none decided); Kawari lists them all.

## Party bots

* The glamour list (`glamours.txt`) is untested in game (2026-10-23): whether the client shows an NPC's glamoured
  models and both dyes as a player's. Items limited to a race or a sex aren't checked, nor whether a glamour's items
  are ones its classes could wear.
* The Glamour Collector's page reader follows Eorzea Collection's markup as of 2026-10-23 (checked on 21 live pages,
  not yet through the installed extension); a site change will need it matched again. A glamour listing more than
  one job in "Intended for" wasn't seen, so whether those come as several icons is unknown.
* The glamour API (ArchonEngine ControlPanel 2.21.0, `UI-Redesign` only) and the extension's ArchonEngine ControlPanel
  connection were checked against a test ArchonEngine ControlPanel in the workspace, not yet on Bob's server over the
  LAN or Tailscale. The server needs a build with this commit's `kawari-questdump classes` for the class list, and this
  commit's `KAWARI_DATA` path for the bots to see the list ArchonEngine ControlPanel writes.
* The tank's spot across from the party and its keeping up with the player are untested in game.
* Leaving out gear and glamour pieces a bot's race or sex may not wear (EquipRaceCategory, 2026-10-23) is untested in
  game.
* Hiding a Viera's or Hrothgar's hat when its model has no file for their race (2026-10-23) is untested in game, as is
  whether a hat they can show always has its own model file (a shared one would be hidden wrongly).
* Raising a dead bot and its getting up by itself after 30 s are untested in game (2026-10-23): whether the client
  shows a bot raised by the ZoneIn raise animation as it shows a raised player, and that a bot spawned again beside
  you stands (not dead). Healer bots casting Raise (2026-10-23) is untested in game; they don't walk to someone dead out of range
  (beyond 30 yalms), nor use Swiftcast (a role action, not in bots' kits) for it.
* Bots of every race (2026-10-23) are untested in game. How CharaMakeType's menus are read is from the sheet's layout,
  not checked against the game's data: that `Customize` is the look's byte, that the face's and ears' options are
  their values (or icons, then counted), and that a hairstyle option is a CharaMakeCustomize row. A bot with a wrong
  face or hairstyle (bald, or the default face) would show it.
* Bots shown as players work in game (Bob, 2026-10-23). Still to check: whether the party list now follows their HP,
  and what the client does with search info and the adventurer plate, which get no answer for a bot.
* Kicking a bot, leaving the party, Examine on a bot, tells to bots and bots kept as friends (the friend list's
  entries, calling one from it) are untested in game (2026-10-23); inviting one works (Bob). Kicking did nothing for
  Bob before this commit with no bundle to show why: the bot is now found by name too, and the server logs a kick
  that matches none. What the friend list's entry needs for the client to offer Invite to Party (online, same world,
  the context menu flag) is a guess from how Kawari lists players.
  Examine on a real player shows only what their spawn has (no items or stats: those are on their own connection).
  Retail's packets on the inviter's side when someone accepts weren't in the captures (only Bob being invited), so a
  bot's acceptance is sent as Kawari sends a player's.

## Sastasha

* **Its keys as key items** (2026-11-13, `questkit autoduty`): AutoDuty's route waits at the Captain's Quarters and
  the Waverider Gate until the party has key items 2000512 and 2000513, so retail gives them when the keys are taken;
  `s1d1_re.lua` only remembers that the key was taken (`has_captains_quarters_key` and the like) and gives nothing.
  How retail gives and takes them (the packets) needs one of Bob's Sastasha captures of 2026-10-22 (f4316611) or
  2026-10-23 (700cc294), which aren't in the release's `chronofoil.zip`.

* Bosses' timelines (Chopper, the quarters' reaver, both captains, Denn, Denn's adds) are from six runs' medians
  (2026-10-22/23); their actions that did no damage (351, 1000) are only animations, and when the bosses first use
  each action isn't recorded (Denn's 556 comes about 14 s in, retail's 18). Denn's adds come by time from his first
  target (47 and 63 s), which fits the Duty Support run; retail's trigger isn't known (one Duty Finder run had its
  wave 71 s after he appeared).
* The second captain's gate fight and the clams' loop are untested in game (2026-10-23). Whether the four corsairs are
  in Sastasha's layout as Kawari reads it isn't known (Bob's earlier Kawari run never spawned them); if not, the
  server logs that it couldn't find them. ActorControl 11 (retail's, with 503, which is sent since 2026-11-14)
  isn't sent.
* Boss Mod lists action 835 (no cast, on a player) for the last boss's adds (BNpcBase 418); `DennAdd_418.json` never
  uses it (`questkit sources --audit`, 2026-11-10). Not looked for in a capture yet.

## The Tam-Tara Deepcroft

* Untested in game (2026-10-24). Scripted from three retail runs (see [Dungeons](dungeons.md)).
* No shortcut (its pop ranges aren't known without the game's layout files); log 2008 near the key isn't sent.
* The gate (2000060) opens through the generic GimmickAccessor prompt; the third room's pack is held unaware until
  then. Whether players can hit it through the gate, and whether Kawari's NPCs path around the rooms' walls, isn't
  checked.
* The rooms' bosses' 912 and the last boss's statuses (208, 17) are only applied, not scripted; its drain gives back
  a quarter of the hit (retail 5-10 of 22-40), against players all of it (action.rs's drain rule).
* The timelines are by BNpcBase, so other places using bases 76, 82, 83, 125-127, 137, 567 or 1345-1388 (if any) get
  them too.
* Coffers 15 and 119 were never opened on retail and hold one of the others' items.
* The shields' tether to Galvanth comes with their spawn only (as retail's); a shield spawned before the boss would
  have no tether (the script spawns them after it).

## The Copperbell Mines

* Played through in game by Bob (2026-10-25, bundles); the fixes since (Kottos' leaps, the second and last bosses'
  helpers, the ambushes' appearing, the Duty Information counts, the entrance facing) are untested in game.
* The dropped items (2000159, 2001531, 2000179) are spawned with `spawn_eobj`, which needs them in the duty's layout
  (retail spawned them with layout ID 0); if they aren't, the server logs it and the way stays shut.
* 28462's and 28760's effect (`kk 00 1b 00 00 00 00 80` then the action ID, `kk` per target) isn't decoded or sent.
  It isn't the knockback: Rive (The Lominsan Way) had the same entry after its knockback, which is kind 31
  ([Combat](combat.md#enemy-damage-to-players)). Retail's helpers' SetTarget on the player isn't sent. 28544's and 28549's damage
  are stand-ins (28546's): nobody was caught by them in Bob's three runs.
* The second boss's 14449 helpers are hostile (display flags 0x60008): held, they don't move or fight back, but
  players and bots may still be able to target and hit them.
* The last hall's trigger is a box around where retail's started (z below 55, y below -50) checked against the first
  player only (`info.player`).
* Statuses 8, 18, 53, 203 are only applied or nothing; the shortcut and the end's log 9393 aren't sent.
* Not done from the audit of 2026-10-25: the Limit Break gauge (retail's ActorControlSelf 505, 116 in the first
  stretch; Kawari never fills it); ActorControl 13 (3, value), sent from the player every ~6 s (its handler isn't
  identified); the second gigas pair (2790237, 4023509) pulled 5 s apart where retail linked them.
* Duty clear doesn't send retail's completion EXP and gil logs (9393 with 24200, 2163 with 2700), ActorControlSelf 130 (3, 1)
  and 257 ×3, or UnkContentFinder2 (3, 4); the clear rewards need checking against the InstanceContent sheet.
* The timelines are by BNpcBase (1395-1403, 1421, 14448, 14449, 14460, 14537, 9020).

## The Thousand Maws of Toto-Rak

* Untested in game (2026-10-30), from three runs (one with Duty Support, two Duty Finder runs). The director was
  checked against all three with a throwaway lupa harness (its webs, objectives, rooms, adds, eggs, tail and end within a tick of
  retail's where the run's own positions and health allow); no questkit command does that for a duty yet.
* The drop-in's LGB (`bg/ffxiv/fst_f1/rad/f1r1/level/planmap.lgb`) is the TerritoryType's folder plus `planmap.lgb`, not
  checked against the LVB. The last boss's tail has a layout ID of the fork's (99000266); retail's had none.
* The webs' collision: party NPCs walk through a web after 2 s held up by it (as any wall in a duty), burnt or not;
  they follow the player, who can't pass one standing.
* Not done: the shortcut, the event object near the last boss 4 s into each 702, the item given as the duty was
  complete, what ActorControl 30 and 31 on the last boss do, the boss's facing for its tail. The last boss's 704 comes
  at once at 55 %; retail's waited for what the boss was doing (up to 3 s). The poisons' ticks are retail's numbers;
  how often they tick (3 s) and their 15 s are from the StatusEffectList, and 1355's and 1360's 345 and 364 were seen
  on few targets. 346 (1359) reached nobody and does nothing.
* Duty Support's Lancer (41) at 24 has a guessed 639 HP.
* The slime's status 67 (2026-10-30) is untested in game: whether the slime's PCB material is its own (not the
  floor's around it) can only be seen on a server with the game (the log names the materials, or says the floor was
  left out). Party NPCs don't get it (whether retail's Duty Support members did wasn't recorded). The first entry
  into Toto-Rak after this update makes its navmesh again (a minute or so) for the materials.

## Haukke Manor (2026-11-02)

* Untested in game, from four runs (one with Duty Support, three Duty Finder runs). The director was checked against
  the Duty Support run's steps with a throwaway lupa harness (its variables after every key and door, the rooms, the
  drops, the last fight's adds); no questkit command does that for a duty yet.
* The script's name (`f1d2_re`, the ShortCode) is by analogy, not checked against the sheet: if the server log says
  `content/f1d2_re.lua` isn't found, the director has another name.
* The way back up from the cellar (2012969) is taken to be a shortcut GimmickAccessor with its own pop range and line
  (Param1, Param2); if not, the script sends the party to pop range 9228207 itself. Which it is shows in the log only.
* The keys 2000306-2000308 and the doors 2000331, 2000339 and 2000345 weren't used on retail; they're taken to work as
  the others of their series. The stairs' locked line comes after a prompt here (retail: no prompt, the gimmick's own
  log 2004 and EventFinish result 0x65).
* The shortcut outside the last room (11438019, from its cutscene) isn't seen on retail. 2000324 (the first boss's key) is spawned with its layout ID (retail: 0).
* Duty Support's Lancer (41) at 28 has a guessed 779 HP. Not done: what the last boss's 28640, 28644 and 28649 and the
  eyes' gazes (513, 29709, 29710) do; wiki loot pools.
* **The sunken space by the west wing** (the ground floor at x -34 to -18, z 16 to 44, at -3.2, with a strip down to the
  cellar at z 36): its edge at z 45 is closed by invisible walls whose collision is a simple shape (BgParts 3819851,
  3819852 and 3867912: boxes 5.4 and 3.9 yalms high), which `kawari-navimesh` left out before 2026-11-02. They're in the
  collision now (version 4: [Combat: walking on the collision](combat.md#walking-on-the-collision)); untested in game.
  Bob's next run (bundle 20261103-051833, version 4) still had bots and enemies down there: they walked on past the
  shelf (3867912) after their patience, onto the sunken floor; they no longer go on to a floor deeper than they'd step
  down. The sunken floor still has gaps in its edge (x -34 to -32, -31 to -26, -21 to -14 at z 45) with nothing in
  Kawari's collision; whether retail has more there wasn't checked with the zone's shared groups.
* Retail's clear of a story dungeon put the player at the dungeon's door (the quest's POPRANGE0) for Skeletons in Her
  Closet and Into the Beast's Maw, whose next step is a cutscene in that zone; other quests with a dungeon and a
  POPRANGE0 weren't checked. Kawari's ZoneInit there doesn't carry the pop range's ID (retail's did); the positions are
  the captures'.
* Lady Amandine's fight (since 2026-11-03) is untested in game. Kawari doesn't send retail's opcodes 820 (as Beguiling
  Mist walks a player), 839 and UpdateClassInfo (as it ends); what ActorControl 82 (1132) shows isn't known; the eye's
  gaze comes from the director's half-second ticks (to 0.5 s). 28645, 28646 and 14506's actions are as before (their
  effects from the recordings, not looked at again.)
* The first boss's 705: the Duty Support run's first came 99 s into the fight, the Duty Finder runs' 22-27 s in; the
  timeline has the first.
* Haukke Manor's eye at the last room's door (since 2026-11-03): untested in game. Kawari doesn't send retail's
  opcode 942 `[the eye, 1]` (unknown), doesn't put the eye's health back to full as it flies (retail's did, over a
  second), and doesn't send ToggleWeapon off and SetBattle 0 at once (the eye and the party leave battle on their own as
  its enmity goes).
* Haukke Manor's doors: untested since the open ones are left open (collision version 5). That a door placed `Open`
  leaves out only its collision boxes is from the doorways' boxes in Kawari's collision (two faces 0.225 apart, 4.6
  wide, 10.5 high, with a box's material 0) and the layout's door states, not from the door's `.sgb` (not seen): a door
  whose closed collision is a mesh would still be shut.
* With party bots (a Duty Finder run, 2026-11-02): the tank and three enemies ended in the cellar under the player,
  whom the enemies' area attacks there hit through the floor, and he died. Fixed as above (area attacks' height, the
  path's drop, the doors sealed); untested in game.

## Brayflox's Longstop (2026-11-03)

* Untested in game, from two runs (one with Duty Support, one through the Duty Finder: Bob's captures 44df02fc and
  c9145fdc). The director was checked against the runs' steps with a throwaway lupa harness (its variables after the
  key, the doors and each boss, the waves, the ambushes, the dragon, the puddles).
* The dragon killing the third boss (2026-11-10) is untested in game, and the kill is credited as any death the
  director causes; retail's Defeated named a party member (a Duty Support member, the one fighting it).
* The shortcut (2000700) takes the party to the layout's pop range outside the room of the boss last pulled
  (11438223-11438226): nobody used it in either run, so that order is the layout's and the other dungeons'. The
  puddles' map effects are found by their SharedGroups in ContentDirectorManagedSG (`map_effect_at`): that its layout
  IDs are the LGB's SharedGroup instance IDs is taken from Kawari's reading of the sheet, not seen; if not, the
  indices seen on retail are used, which spot is which within a set still a guess then. The event ranges' boxes are
  copied from the layout (Kawari's map ranges ignore a box's turn: the script checks the turned box itself).
* From one or two runs: the first boss's waves after the third (the same spots again), the dragon's leaving below 71 %
  (and, if nobody wears it down, after 24.2 s: a guess from the longest seen), what 505, 506, 508, 448, 498, 29618 and
  28660 do to whoever they catch (no one was caught in either run: a plain hit for now), 982's status 60 (how long it
  lasts wasn't seen: 15 s), 991 Bravado (no effect seen), the trash's rotations for actions used once or twice (364,
  365, 498, 1010: 20-30 s guesses).
* The event NPCs after the clear come whenever the party had NPCs in it (Duty Support members or party bots): the
  director can't tell the two apart.
* Not sent: the logs 9393 and 2163 at the clear, DirectorSetupMapEffects64 at the
  start, opcodes 820 and 664 (unknown).
* Duty Support's Lancer (45) at 32 has a guessed 1120 HP; the members' kits at 32 beyond the Marauder's combo and burst
  are the trials' (see [Party NPCs](party-npcs.md)).
* Quest 832 moved to sequence 4 on retail as the player used the exit (EventNotice2 and UpdateQuest just before the
  PrepareZoning), not at the clear; the player came back where they had queued (both runs). Scripted since
  2026-11-03 (`onDutyCleared`), untested.

## The Bowl of Embers

* Untested in game (2026-10-27), as is the party wipe (`server/wipe.rs`), which now plays out in every InstanceContent
  (the dungeons too) when every player is down. In a dungeon it sends the party back to the start but leaves the
  enemies as they are (they lose their targets and go home); retail's dungeon wipes weren't checked.
* What happens when the Nail isn't killed is Cactbot's (Hellfire 44.3 s after the 50 % line); the first attempt wiped
  before. Hellfire's damage then is the killed-Nail one.
* Ifrit's hitbox (3.5) is a guess from the members' distances. Eruption goes under anyone of the party (retail's nine
  were never on the player). Retail's helpers cast at a point on the ground; Kawari's are put there and cast on
  themselves. Kawari spawns nine helpers where retail spawned twenty. BNpcBase 401's timeline (`IfritHelper_401`)
  applies to any 401 elsewhere.
* The members spawn on the player (retail's a step ahead in a wedge); the Thaumaturge's and Lancer's pull lines are
  taken as first attempt and later ones (one of each seen). Status 775 (Ifrit's during Hellfire) is only applied, with
  `set_invulnerable`; whether retail makes him untargetable then isn't recorded. The clear's logs aren't sent.

## A duty's music (2026-11-11)

* The opening scene's first parameter is the duty's InstanceContent BGM (`dungeons.md`); untested in game, and not
  checked against the game's sheet here (no game install): retail's numbers are 155 (the Howling Eye), 157 (the Navel)
  and 0 (the Stone Vigil). If a duty plays the wrong music, the column is the wrong one.

## The Navel (2026-11-06)

* Untested in game, from three runs that each won at the first attempt (Bob's Chronofoil captures 650dbfd8, 0fd8bce0,
  48aaf6fe): a wipe goes as the Bowl of Embers' (`onPartyWipe` brings Titan back), not seen on retail here; the
  Marauder's pull line is said at the first pull only.
* The Heart left standing: Cactbot's "Enrage" at 73.6 s after the second Geocrush began; Kawari takes the Heart away
  then and Earthen Fury comes as after its fall, with the broken-Heart damage. What retail's does (and whether Earthen
  Fury's damage grows with the Heart's health) isn't recorded.
* The leaps come 1 s after his health is below 80 or 50 % (2.4 s after a cast's end while he casts); retail's were 0.9
  to 3.3 s after, so the rule is a fit. Titan's hitbox (3.7) is a guess (the Duty Support Marauder's 6.7 yalms against
  Ifrit's 6.5 for his 3.5). Geocrush's fall-off is a line through 17 hits at two distances (4.6-4.8 and 18.8-22.1
  yalms); nothing between was recorded.
* Status 292 (Granite Gaol) never ends by itself (retail's gaols were broken in 11-22 s; its own time isn't known).
  It stops a gaoled NPC acting, and since 2026-11-09 holds a gaoled player as retail did (the two conditions and
  untargetable; untested in game: Bob's bundle 20261109-195426 had the player walk out). The gaol is spawned where
  the player stands 4 s after Rock Throw; retail's players were drawn a few yalms (5 in 0.8 s in two throws) before it
  closed, which Kawari doesn't do. Whether enemies leave an untargetable player alone isn't modelled.
* A wipe (Bob's bundle 20261109-195426, the first seen here): the party's NPCs got up in the arena beside the new
  Titan and fought on before the recommencement; fixed (the player's spot at the start kept as they're sent back),
  untested in game. Titan walked about 9 yalms after the bots during the Heart there; retail's walked 0, 5 and 11 in
  the three runs, so that's left as it is.
* ActorControl 30 and 31 on Titan are sent as retail's (`bnpc_control`) without knowing what they do. Since
  2026-11-09 the Heart is spawned as retail's: a part of Titan (BattleNpcSubKind 1, his actor ID in `pet_id`, display
  flags 0x40003), so the client should draw and target it in his chest (`spawn_bnpc_part`; untested in game: as an
  ordinary enemy its target ring stood on the ground before him, Bob's bundle 20261109-201914). It still carries the
  fork's layout ID 99001507 (retail's had none: the director finds it by that) and retail's MP 1080 and target (the
  player) aren't sent. ActionTimeline 1439 is played on Titan, not checked on the Heart.
* The party's NPCs go to retail's Geocrush spots at the arena's edge (tank south, healer north, DPS east; a second DPS
  to the DPS spot, retail's run had one); untested in game. Before, they dodged by the shapes, found nowhere out of it
  and stayed by the player (Bob's bundle 20261109-201914).
* "Dying too easily" (Bob's bundle 20261109-201914, a level 36 conjurer, item level 24, 1035 HP, the party's healer
  with three bots): what Titan dealt matched retail's (Tumult 131-179 against retail's 175, Geocrush 307-532 against
  347-480 at 19-22 yalms, the nearer the more, Earthen Fury 606-655 against 630, Rock Buster 344 on him once against
  357). Both deaths came from Earthen Fury or the Tumult after it with the player at 597 and 721 HP. Retail's level 36
  arcanist had 963 HP, 999 with the **party bonus**, which Kawari doesn't give: about 3 s into a duty retail raised
  Strength, Dexterity, Vitality, Intelligence and Mind by 3 % (one per role in the party: tank, healer, caster; Piety
  unchanged; 109 → 112, 148 → 152 Vitality, capture 650dbfd8). Kawari's player keeps their unbonused stats.
* Weight of the Land and Rock Throw never fell on Titan's target in the runs; Kawari keeps them off it on purpose.
  Retail's helpers cast at a point on the ground; Kawari's are put there and cast on themselves.

## Quests 519 and 520 and the Howling Eye (2026-11-08)

* Untested in game, from three runs (Bob's Chronofoil captures 6a5244ec with Duty Support, 09ecf8e7 and 6c495fc4 by
  the Duty Finder).
* Unseen on retail, so guesses: 519's Elyenora yes/no (scene 9: "yes" to POPRANGE3 in Ul'dah) and 520's (scene 2: to
  POPRANGE0); 520's last zone change taken to be POPRANGE1 (retail's ZoneInit named another pop range, 4107477, but its
  pop range field didn't match the quest's elsewhere either). 519's scene 2 (Lionnellais before the quest) isn't
  played.
* The Howling Eye: Garuda's second Mistral Shriek (64.8 s after the first) and what follows 661 come from the one run
  that got that far; after 661 she only fights by her timeline. Her timeline after she comes back is a fit to the
  runs (656 5.0 s on, 657 11.0, 658 18.8, 659 33.0). The monoliths shelter 2.0 yalms either side of the line (a guess).
  Feather Rain hit no one on retail and does nothing here but its animation. The monoliths never broke in the runs;
  whether they can isn't scripted. Her other statuses (lost on her: 9, 144, 163, 861, 1193) aren't played.

## Quests 963-975 and quest battle 86 (2026-11-08)

* Scripted from three runs each (Bob's Chronofoil captures d7993cf0, 195176f8 and 0d10bf45), untested in game.
* 968, 971 and 974 have no scripts: 3870 took their place and completes them, as retail did; nothing offers them.
* Client scenes never played: 967's 4-7 and 10-13 (empty; the campfires EOBJECT0 and EOBJECT2 are listed for sequence
  3 too, with no scene known for either), 3870's 5 and 6 (an empty scene and the pop-up message, likely for ITEM0
  used on its enemy, which no run did).
* Quest battle 86: territory 330 is taken to be Western La Noscea's ground (the run's spots stand on it). The one who
  talks heals its side below 80 %, every 14 s at most: a fit (retail's came every 14-38 s, at 21-100 %). Its Regen
  ticks only on the one the heal was aimed at. The bombs' loops are retail's positions, not the layout's own path. Bind from the thaumaturges' 1304 lasts 5 s (retail's ended after
  2.5-5.7 s, perhaps when hit, which isn't scripted). The thaumaturges' spells are timed from their pull as a set
  order; retail's nine each used a few in their own order. The fight starts as the lead-in's second scene ends, a
  second before retail's. No lost run was recorded: losing (your health at 0) is sequence 0xFE and out 5 s later, as
  the other battles.

## Quests 953-962 (2026-11-08)

* Scripted from three runs each (Bob's Chronofoil captures 4bcbd425, 18a89a32 and de5beba7), untested in game.
* Unseen on retail, so guesses: 953's Lionnellais yes/no (scene 2: "yes" sends the player to POPRANGE0 in New Gridania);
  962's ferry skipper's yes/no in sequences 2 and 255 (scenes 5 and 8: "yes" takes the player across again); 961's
  lines (4, 7, 10) and 962's (4) by when the client's IsAcceptEvent offers them.
* All Due Precautions (954) is completed with 953, as retail did, with no reward and no script of its own; 957 and 958
  weren't in the runs and have no scripts.

## The Stone Vigil (2026-11-07)

* Untested in game, from three runs (Bob's Chronofoil captures 1cefedf4 with Duty Support, three wipes, 341808b0 a
  tank's and f842581d a conjurer's Duty Finder runs); the bosses' rules are fits to them: Swinge twice below 50 %, the
  last boss's flights below 85 % (at once if its round isn't over), between 50 and 70 % at a round's end and below
  40 %, and a new round as it falls below 50 % mid-round (seen once, then in all seven runs of 2026-11-17, which
  also gave the first round's two looks at 85 %; its look between the Frost Breath and the Sheet of Ice is from one
  pull, then two more: 11.6 to 12.3 s into the round). Its first flight is at a move's time, not as it falls below
  85 % (six pulls at the Sheet of Ice's; below 85 % before the Frost Breath isn't recorded: the script flies at
  that one's time then). Where its
  rounds and flights stand when it's pulled again after a wipe follows the script's reset, not retail's (not seen).
* The first boss's run to its spot is a `sweep_bnpc` at 9 yalms a second (ActorMoves every 500 ms tick, retail's
  every 0.31 s), kept from acting on its own for the run (`busy_bnpc`); it turns to its target as it arrives.
* Hitboxes of the Stone Vigil's enemies aren't recorded (Kawari Recorder wasn't run there); they're their models'
  (`npc_hitbox_radius`), which the cones' and circles' reach start from.
* Where retail's captures had only Bob's tank hit by an action (Chudo-Yudo's and Koshchei's auto-attacks, Rake,
  Spiked Tail, Isgebind's auto-attack, the 1464s' 504, the 1466s' 737), `players` is that times 1.5, the median of
  what the other actions did to the conjurer over what they did to the tank (1.28-2.06); f842581d (the conjurer's
  Duty Finder run) isn't in the release's `chronofoil.zip`, so it wasn't used.
* How often the enemies act is now a rate over the time they fought (`every` = seconds out ÷ uses) from 1cefedf4 and
  341808b0; the first boss's from its three pulls' fighting alone (303 s).
* After a wipe the enemies are put back where they began (an ActorSetPos), where retail spawned the bosses anew; their
  statuses aren't cleared.
* The whirlwinds are untargetable and held (retail's targetability isn't recorded); the helpers that hurt as they go
  cast where the whirlwind is every 0.58 s by the director's tick (500 ms), so some casts come a tick late. Retail's
  kind 62 effect on 28731's hits (173, 64; Kawari's enum calls kind 62 `SummonPet`) isn't sent; whoever has 2656 is
  spared its next casts, as on retail.
* The last boss's Touchdown always comes as it lands; its targets were 0-4 on retail. Its round's Sheet of Ice goes on
  one of the party at random (retail's on whom isn't worked out).
* The perched dragons' ActionTimelines (7749, 7739) are retail's numbers, not checked in game; their breath is cast on
  themselves (a line ahead, as they face in the layout).
* Nothing is sent for the Duty Support members' event NPCs after the clear (none came in either run).
* The Duty Support members' chatter at 41 (the tank's 13954, the Thaumaturge's 13978 and 13979, the Conjurer's 13985)
  isn't added: each member has one list of lines, and whether these replace Brayflox's at 32 by level isn't known.
* Coffer loot: one opening each, and two for 185; the tank's run's first two bosses' items (10438; 31518 and 31527)
  aren't given to a coffer, since which coffer they came from isn't known.
* Party dodging by the duty's spots (`director:party_spots`, `party_positions`) and the sweeps' dangers are untested
  in game; a bot or party NPC whose spot no navmesh path reaches dodges by the shapes. Whether retail's members also
  had spots for the trash, the dragons' breaths and the first boss's Lion's Breath isn't known (they're not set).
* Quest 952's scene 9 (ACTOR5's yes/no) was never seen; "yes" sending the player to POPRANGE1 is a guess. The duty's
  exit spot in New Gridania is both runs' first position there (within 0.4 yalms), the facing taken from the pop range.

## Quest battles and directors

* **Map markers** (2026-11-12, [Quests](quests.md#map-markers)): built from retail's captures to fix the guide's class
  quest staying on one just completed (Bob's bundle 20261112-222427); not seen in game yet, so whether it does is
  open. Which quests retail lists isn't checked against the sheets (Kawari's conditions are the Scenario Guide's plus
  class, level and the kinds left out), nor the icons beyond the startup check; retail's other events in the list
  (handler types like 0xB0147) aren't sent.

* **Notorious Biggs' placement** (2026-11-12, Bob's bundle 20261112-195353): built from four retail runs, untested in
  game ([Quest battles](quest-battles.md#quest-battle-62--notorious-biggs-contentquestbattle62lua)). How far off a big
  enemy everyone stands depends on its hitbox, which comes from the game data's model sizes (`npc_hitbox_radius`)
  when no timeline records one: if the server's log says no formula matched, the 1655s and 1657s count as player-sized
  and are stood 3.5 yalms from, not retail's 5.5. Other battles' waves now stand 4.9 s too (`ARRIVAL_STAND_SECONDS`),
  from Biggs', QB 61's and To Guard a Guardian's retail runs; a battle whose retail adds came at once would need
  `stands_for = 0`.
* **Party bots' gear below level 50 is capped at their level** (2026-11-10), untested in game: whether the HP that
  gives matches retail's Duty Finder players at that level (about 1500 at 40-41 in capture cc62ad94) wasn't checked
  against the game data here.
* **Mounted players and events** (2026-11-10): an ordinary event no longer sends SetMode, and enemies wait while their
  target is mounted ([Quests](quests.md#an-event-leaves-the-players-mode-alone)); untested in game. Something that
  relied on the old SetMode Normal at an event's end (a mode left set by a script) would now keep it.

* **In the Eyes of Gods and Men's battle (60)** (2026-11-06): untested in game, from three won runs (captures 130088ec,
  3c56e09f, 21f967d2). Picking up the rosary is new: the director answers a talk on its object with an event action and
  no scene (`onObjectTalk`), which the client hasn't been seen to accept from Kawari yet. Whether sequence 6 waits for
  sequence 5 isn't known (the boss reached 50 % after it in all three runs, once 7.4 s after). The boss's own Cure
  under 15 % fits all three runs only roughly (its first came 0.7-8 s after it crossed). The wyvern is invulnerable and leaves on its own clock; on retail it stayed on the player (it gains no enmity
  from hits since 2026-11-10), but whether retail's ignores Provoke too isn't known. 1738's one Provoke (18) on the
  boss is scripted at 2.5 s after he arrives (retail 2.0-9.6 s), not from a rule; 1739's Stoneskin (129) isn't in its
  timeline. Since 2026-11-10's targets (bundle 20261110-095652, "far more difficult" than retail) untested in game. Losing as
  Haurchefant falls is from Bob's memory of retail, not a recording: whether the conjurer ally's fall loses it too,
  and what retail says or shows then, isn't known. Haurchefant's ride in (untested in game) follows straight lines
  between retail's points at their heights (the ground rises 2 yalms on the second leg; the client may show him off
  it). The wyvern's run off as the boss falls (2026-11-10) is a straight line too, untested in game.
  Bob's first play (bundle 20261110-081839, a level 38 conjurer) stalled on the first wave's conjurer (915 HP): it
  Cured itself for 435-475 every 6-7 s and Cure II'd for 712-737 under 24 %, retail's amounts (one Cure took it from
  2 % to 53 %) and pace (6.3 s median between its heals, 6.6 s for this one). Retail's players hit it for 210-300 a
  spell and it died between two Cures; Bob's Stone II did 130-189, and your conjurer attacked every 13.5 s where
  retail's did every 7.6 s (fixed). Whether Kawari's spell damage at level 38-40 is retail's isn't checked (only levels
  6-9 were: [Combat](combat.md)); the three runs' players' classes aren't in the fixtures.
* **The Heretic among Us's battle (61)** (2026-11-06): untested in game, from five runs (three won, two lost). Dragon's
  Blood is the director's, 12.0 s after sequence 4 (retail's 11.1-13.0 in five runs); whether something else timed it
  isn't known. The boss's adds of sequence 3 needn't be down for sequence 4 (one was still up in the third character's
  run, 21f967d2).
  The allies' Stoneskin (129) is left out; Bio's damage over time isn't scripted (only its status), nor what Eye for an
  Eye and Rouse do (their statuses, 20 s, a guess). The adds' routes down (2026-11-10) are untested in game: they're
  straight lines (`sweep_bnpc`), so the client may show them walking through the air on the drop, and where they land
  has to be on the arena's navmesh for them to fight on. 4256797 fights from its ledge with a 15-yalm reach; if its
  target moves further it walks off towards it and into the cliff as before. The archer ally's 18190 (six uses in
  five runs) isn't in its timeline.
* **Timelines whose `every` is the median gap between uses** (2026-11-10): QB60's and QB61's are now rates (uses over
  the seconds out, [Quest battles](quest-battles.md#quest-battle-61--the-heretic-among-us-contentquestbattle61lua)),
  but 41 more written the same way overstate how often their NPCs act (most by 1.2-2.5 times: QB60's marauder used
  Overpower every 11.6 s against retail's 26.5): ByTheLightsOfIshgard_46, ClsGla250Enemy_1243, ClsGla300*, EyesOnMe_1902,
  FactualFolklore_2196, QB20*, QB21*, QB23*, RoadToRedemption_1904, StoneVigilBoss1_1461, StoneVigilTrash_1462-1466,
  TheUnendingWar_724 and 725, ThreeForThree_726. Their captures are needed to redo them.
* **Field enemies' timelines of 2026-11-06** (724, 725, 726, 1902, 1904, 2196, 46): from the quests' fights alone (two
  runs each, four for 2196); base 46 and 724-726 live elsewhere in the world too, where these timelines now apply.

* **The Lominsan Way's battle (59)** (2026-11-03): untested in game, from seven runs (five lost, two won; captures
  44df02fc and c9145fdc). Its lead-in (scene 2 played from `onCommence`, the fight from its end) is new: the client
  hasn't been seen to accept a GameProgress scene right after the opening this way. Paralyze comes 3.0 s after
  sequence 4 (retail's 1.7-3.6) and sequence 5 5.0 s after it began, by the director's clock, not the cast's
  (interrupted, the sequence still comes). 1769's 15 s line and Heavy Swings come from its timeline on a fixed clock;
  retail's second line was 15 or 32 s after the first. What happens if the bomb's blast misses 1771 (it was always
  beside it) or the player kills 1769 before the fight starts isn't known. The onlooker's spawn uses `spawn_bnpc` on an
  event NPC, as Brotherly Love's does.
* **Quest battle 17 (quest 441)** (2026-11-01): from three runs (two lost, one won; capture df6f5af9; quest 441
  scripted from Bob's dump the same day). Bob played the quest and won the battle on 2026-11-02; its reward then
  crashed the server (an action's UnlockLink taken as an unlock bit, fixed the same day): the reward is untested
  since. Whether the fight
  really waits for every add once the boss is down (Bob's reading) wasn't seen: in the won run they were all down first.
  The boss's drain is in its rotation, so when it comes depends on what else it's doing (retail's first came 1.6 s
  after the first yodomi in one run and about 10 s after in the others). The paralysis's 16 s is from when it was lost
  where nothing cut it short.
* **Big Trouble in Little Ala Mhigo's battle (58)** (2026-10-31): untested in game, from three won runs (captures
  20ef0e90, 9faa9bac, bd51ca23; its client battle script has only the opening and closing scenes and sequences 1-2's
  objective). Sequence 5's three ways in (the second wave down, the boss at 40 %, 50 s after 4) were each seen once;
  the boss's mark is between 40.9 and 39.7 %. What happens if Gundobald or Wilred falls (the conjurer fell in one run
  and nothing changed), or if you don't fight, isn't known. Retail had the first wave and your side out from the moment you arrived;
  Kawari brings them out as the fight starts. The third wave's pugilists' self-heal (57) is a fixed 52 (retail's
  338); the statuses of 426 (204), 632 (197), 1288 (15), the boss's Thunder II (162) and the conjurer's Aero (143)
  aren't scripted beyond being applied, and their durations are from when they were lost.
* **Nouveau Riche's battle (13)** (2026-10-30): untested in game, from three won runs. Sequences 4 and 5 come 30 s apart
  as on retail; whether either waits for the wave before it isn't known (in every run it was down in time). Sequence 3
  came 3.0, 1.1 and 2.0 s after the last lancer's health reached 0: Kawari answers at 2 s. The second wave comes back at sequence 5 only
  where it has fallen.
* **Brotherly Love's battle (57)** (2026-10-30): untested in game, from three won runs (its client battle script, dumped
  2026-10-30, has only the opening and closing scenes and sequences 1-2's objective). Sequence 3 at the first
  thaumaturge's death or 30 s, sequence 4 at 37 s and sequence 6 at the leader's 40 % are readings of the runs
  (sequence 6 came 26.2, 2.6 and 0.1 s after sequence 5, at 35 and 39.9 % and with the leader already down, so not a
  timer). Sequence 4 came at 36.5, 37.0 and 38.6 s: what holds it past 37 isn't known (no death, cast or position fits
  all three). What happens if you don't fight isn't known. The beast's 604 is a hit to 20 % of Yda's and
  Papalymo's HP, cast once by the director: retail's effect on them was kind 48 (unknown to Kawari; a knockback? they
  moved 26-37 yalms over the fight), the first left both at exactly 80 % and the second took nothing. Yda's 63 and
  Papalymo's 151 durations are guesses, and the statuses they give aren't scripted. Played by Bob (bundles
  20261030-110117 and -110334): Yda stopped short of the beast for good (a wall; NPCs in content now walk on through
  one after 2 s, not yet tested in game) and the beast vanished at the end instead of running off and fading (it runs
  home and fades now, at Kawari's run speed, not retail's slower one; NPCs have no speed of their own yet). Where the
  wall was isn't known: the server logs the next one (`held up by a wall`). Open-world enemies walk on too since
  2026-11-01 (a Ziz held up for good in the North Shroud, Bob's bundle 20261101-215226): the collision there stops
  steps the navmesh allows, and where isn't known yet, the log says (`held up by a wall at`).
* **AoE amounts from Chronofoil runs before 2026-10-30**: questkit read AoeEffects' effects six bytes off (fixed), so
  timelines' `recorded_amounts` for area actions taken from those runs' reports (Like Mother, Like Daughter's 1684s'
  440, others) should be read again from their runs.
* **The Company You Keep's battles (46, 47, 48)**: untested in game (2026-10-28). Sequences 5-8 (the vanguard at 70
  and 40 %, then its Drill Cannons) fit the three won runs, and nothing else was seen to come with them; that the
  Drill Cannons, not something they come with, move it on is a reading of the runs (2.85-2.9 s after the cast began
  every time). Only 46's conjurer's last words are recorded (none for 47's or 48's allies, nor a loss of either: they
  fail as 46 does). No client battle script was dumped for any of them. Flash, Rampart, Raging Strikes, Life Surge
  and 983 aren't modelled, nor 48's archer's and conjurer's own actions beyond their timelines. Battle 48 is from one
  run, 681's quest (also one run) untested in game.
* **The companies' first steps** (683-685, Grand Company enlistment, 2026-10-28): untested in game (684 replays
  against an arcanist's run, Bob's capture cc62ad94). An achievement's ActorControl 518 (2026-10-28, after 515, to
  the player and those around) is sent as retail did; what the client does with it isn't known. A company's Hunting Log
  is kept since 2026-11-14 ([Hunting Log](hunting-log.md)), and seals from it and from quests are capped by rank
  (`give_company_seals`); other ways of getting seals aren't.

* **NPC shouts** (`Timeline::shouts`, combat.md): the lines are retail's for the battles in Bob's captures, from one to
  seven runs each. Where a line came with a later use (Garibald's fifth Heavy Swing, Yda's (249) fifth 70, Miraudont's
  third 82) it's that use's, from one run; an HP or time trigger would fit as well, and isn't known. What the client
  shows for a line (a balloon, chat) isn't checked in game.

* **Into a Copper Hell (44)**: untested in game (2026-10-25). Territory 274's drop-in (`wil_w1t1`) appends a guessed LGB
  for Ul'dah - Steps of Nald; if 274 loads other LGBs, the three adventurers won't spawn. Statuses 71, 99 are only applied.

* **Battle talk**: every quest battle uses the window (DirectorPopupMessage) with retail's text IDs. Papalymo's heal in
  Chasing Shadows says nothing since 2026-12-09 (retail's one heal, Bob's capture c0a12d38, had no line); where his
  heal starts (below 80 %) is from that one heal at 77 % and 18cc0a29's archer not healed above 85 %.
* After winning a quest battle, Kawari moves the quest on as "Duty Complete" plays; retail sends the UpdateQuest after
  the closing scene (seen in all four battles of Bob's Chronofoil captures). The client doesn't seem to mind.
* Open-world monsters' speech bubbles aren't sent (retail: an idle level 6 monster in the Central Shroud, and one
  fighting other NPCs, each with a value in NpcYell's `param1`, 88 and 37, whose meaning isn't known).
* NPCs fighting each other without `recorded_amounts` use their stat-based damage (unscaled); only Leia's Legacy and
  To Guard a Guardian have recorded amounts so far.
* An NPC's area attack aimed at another NPC only hits that NPC (the player standing in it isn't caught); on retail the
  lostwings' Power Wave sometimes caught the player too.
* The 24 action scripts added for these battles' NPCs (Heartstopper, Quick Nock, Fire II…) have their damage from the
  recording for those NPCs; their potency for a player who uses the same action isn't verified, and none of them give
  their statuses (Windbite, Venomous Bite, Terror Eye…).
* When allies heal (thresholds and how often) is fitted to the recording, not known rules.
* How near Papalymo stays to you in Chasing Shadows (15 yalms) is a guess until a recording of it shows it.
  `keep_near` takes the NPC to its anchor itself (not to the edge of the distance), and retargets don't consider
  whether a target is out of the anchor's reach.
* Class rotations time a re-applied debuff per target (`refresh`) instead of reading the target's statuses, and
  don't yet know procs (`ActionProcStatus`) or charges. The quest battles' timelines are still fixed timepoints:
  they move to rotations as Recorder 2.7 recordings of them come in.
* Eastern, Southern and Northern Thanalan's and Mor Dhona's monsters have no timelines (no Recorder export of those
  zones): default auto-attack, hitbox and damage, no skills. Northern Thanalan's drop-in only has the 99 spawn points
  of a short visit.
* Kawari sends character data flags 0 for passive monsters, where retail sends 0x1, and no Behavior for monsters
  (retail: 30246 for most); what either changes in the client isn't known.
* Guards ([Combat](combat.md)): untested in game since they fight. They notice monsters with the aggressive monsters'
  rule (15 yalms in front, 11 all round), measured from one retail engagement; none of their kinds has a timeline, so
  they auto-attack only (retail's Lalafell also used 717 and 718). Talking to one that's fighting plays its line
  (retail ended the event at once).
* Which open-world monsters stand still (`stationary`) is what the captures show; a spot never seen idle for a minute, of a kind
  that was seen to move somewhere, wanders.
* La Noscea's monsters have no timelines (default auto-attack, hitbox and damage), and its zones' `Bg` folders weren't
  checked against the game (see Combat).
* To Guard a Guardian: which six Ixali come first is a guess from where they stand. Where the navmesh has holes,
  NPCs in content walk straight across them (rocks included) rather than stall the battle. Dying sends you back out to the
  instructor (as any lost quest battle does); whether retail offers a retry first isn't recorded.
* The new quest battles' timelines (which skills, how often) are loops fitted to how many times the recording saw
  each skill used.
* Retail sends the player out of a lost battle; the delays are copied from recordings, not from known rules.
* Lord of the Inferno's battle (45): won in game (Bob's bundle of 2026-10-28); the exit to Southern Thanalan after it
  is untested. Territory 275's own layer `QB_ManFst209_001`
  (86868, filter 86631) has event NPCs 1004667 and 1004668; retail showed only 1004668 (the scout, which the script
  also spawns from the drop-in), so the scout may show twice and 1004667 once.
* Lord of the Inferno's battle (45): the 55 s from the third wave to the win held in all three won runs (55.1 s each);
  the second wave's 30 s from four runs. Retail's NPCs fought on through the closing
  cutscene, Kawari's stop, so the second gladiator's last words after the win (retail's first won run) won't come. The Flames' 14 and 718
  and the Amalj'aa's 426 aren't modelled.
* Underneath the Sultantree: the stranger's Flash, Sentinel and Sword Oath (seen on retail, none of them damage) have
  no action scripts and aren't in his rotation. The blanga
  never went after the player on retail, so its hits on a player use the generic damage. Kawari ends the battle once
  everything is down (Sapphire's rule); on retail the blanga happened to fall last.

## Walking on the collision (2026-10-26)

* Untested in game: it was checked on made-up geometry (slopes, steps, walls, a ledge, a bridge) only, since the
  workspace has no game files. The first entry into each zone on this build makes its navmesh and collision again
  (`kawari-navimesh`, in the background; open-world zones take a while), and until then NPCs keep to the navmesh's
  floor as before.
* Since 2026-11-10 (64-bit polygon references) every zone's navmesh is made again on its first entry, and until it
  is the zone has none: enemies and bots there walk straight at their targets over the collision for that minute or
  so. The fix for Coerthas Central Highlands (the world server panicked loading its navmesh, Bob's log of 2026-11-10)
  was checked by tests only (a navmesh of 5000 tiles of up to 600 polygons is taken; an older file isn't read; one
  Detour won't take is left out without a panic): the workspace has no game files, so the zone's own numbers aren't
  known.
* The collision is all of a zone's collision meshes as they load, as the navmesh's is: a collision box that a
  layer switches off later (or on) is still there (or not), for NPCs as for the navmesh. Bg parts whose collision
  isn't a "replace" mesh (`ModelCollisionType::Replace`) and sphere, cylinder and plane collision boxes aren't in
  either.
* Gimmicks (an event object's bound shared groups) go from the collision when the server hides the object, not
  when a shared group's own timeline plays (a door swinging open on retail while its object stays): such a door's
  collision stays shut. An event object the server doesn't spawn (pop type other than 1) leaves its gimmick standing.
  Untested in game: whether the Copperbell Mines' entrance barrier and Tam-Tara Deepcroft's hold-ups were gimmicks is
  what the next runs' logs say (the navmesh tool's count, `The gimmick of event object …` and `held up by the gimmick`
  lines, or `held up by the zone's collision, and no ground` when it was something else).
* The navmesh tool builds from every layer of the zone's LGBs, the world server spawns from those in the territory's
  layer set only; the tool now logs how many collision triangles come from the others, to see whether that matters.
* Bots don't ride lifts: they're put beside the player once 25 yalms behind for 3 s (`CATCH_UP_DISTANCE`,
  `CATCH_UP_AFTER`, guesses), not carried down with them. Retail's Duty Support on a lift isn't recorded.
* An NPC already inside a wall or a rock (left there by earlier straight walking, or spawned in one) can be boxed in:
  every way out goes into the far side of it.
* A ledge's drop is instant (it's on the floor below the next tick, and the client glides it down over the half
  second), not a fall at a player's speed.
* `OPEN_WORLD_MAX_DROP` and `PATH_DROP_MARGIN` (3 yalms) are guesses, and `AREA_HALF_HEIGHT` (5) too; and how retail's Duty Support members follow a player who jumps off a
  ledge (down after them, or round by the path) isn't recorded.
* The generator's other changes (the heights the navmesh covers taken from the geometry, the climb in cell heights,
  ledges filtered) change every navmesh made again; paths that worked could differ.

## Combat

* Launchers (2026-11-21, untested in game): only those in `resources/data/launchers.json` (Castrum Meridianum's four,
  the Praetorium's ten)
  go on; another duty's unseen spot-raining NPCs stand idle until they're listed. What sets one going in retail (the
  party's nearness, 12 yalms from its spots, is read from the five runs; a range in the layout may be what it really
  is) isn't known, and a launcher's next spot is any of retail's but the last, not retail's own order.

* Enemies' area attacks by retail's numbers (2026-11-21, `questkit rates`; untested in game). What the numbers can't
  say: whether a `chance` (some of a pack cast it, not all) is a roll as Kawari has it or something else retail picks
  by (who's nearest, who's fighting whom); each NPC draws its first use from retail's own (`first_uses`), but not by
  anything retail might go by (its health, its distance to the party), which the fixtures don't show; an action a fixture never saw used twice by
  one NPC is once a fight (`every` the longest any fought). A rotation's cast now waits a tick when its NPC took a step,
  party bots' rotation spells too (they stop to cast, as players do; their heals go another way and don't wait); a bot
  that never stopped walking would never cast them (not seen). Quest-battle timelines aren't in duty fixtures, so `rates` doesn't check them.
* Passive monsters (no HOSTILE character flag) are on the monsters' side again, by battalion (2026-11-04, untested in
  game): a player's single-target hits on one give enmity, so it fights back and its kill is credited (quests,
  Hunting Log, EXP). Kills of passive monsters from 2026-11-01 to then weren't counted anywhere and aren't made up.
* ClientTrigger 441 is unknown: it came twice just before an EquipGearset (Lira Ormont, 2026-10-26); retail's meaning wasn't checked.
* NPCs no longer redraw their weapon after every action (2026-10-25: retail never did; the redraw dated from the
  old 0.6 s animation lock and swing 0, which now match retail). If NPCs drop their battle stance between attacks
  again, look at the NPC ActionEffect.
* Area results beyond eight targets fall back to flying text (only AoeEffect8 is laid out, not 16/24/32).
* **Duty Finder bots** (2026-10-22, untested in game): bots are listed as a Duty Finder party of players (retail's
  Duty Support list, recorded on 2026-10-23, is for [Party NPCs](party-npcs.md)); whether the client takes an NPC's actor ID there (HP bars, targeting
  from the list) is the first thing to check. Their HP in the list isn't updated by the server, no PartyMemberPositions
  are sent for them, and they don't know Sastasha's route (the tank bot follows you).
* **Carbuncle** (2026-10-22, untested in game): it isn't summoned again after zoning (retail resummons it as you load
  in), it doesn't fight, and pet actions other than Away (Heel, Place…) do nothing. The 50-yalm catch-up distance is a guess.
* **Enemies and the navmesh's edge**: an enemy walks straight on from the edge to a player within 15 yalms of it; a
  player standing off the navmesh further than that can't be reached, and after 7 s the enemy gives up if the player
  is beyond its leash (since 2026-10-22; before, it gave up at once).

* **Enemy damage** without a `damage_to_players` recording falls back to 12 % of a player-style calculation; retail's
  enemy formula is unknown. Only Central Shroud monsters have recordings.
* **Area attacks** on several players show only the main target in the ActionEffect packet (only the one-target
  opcode is known); the others get flying text and HP updates.
* **Drop rates** are a 50 % guess except for anoles, ground squirrels and trickster imps; drops cover the Central
  Shroud only.
* **Aggro** (11 yalms all round, 15 in front), **leash distance** (40 yalms) and speeds (6 and 2 yalms a second) are
  global; retail's assist (same-kind enemies joining) isn't done. Respawn delays follow retail's level steps but not
  its 120 s spots. Regeneration ticks once per instance rather than on each actor's own phase. Enemies above level 50
  outside Heavensward and Shadowbringers field zones, and duty enemies without an `hp`, still use the player-style
  HP.
* Player **HP** ([Combat](combat.md)) is retail's at every measured level; levels 23–29, 38–49, 55–59, 61–66,
  71–75, 77–79 and 91–100 are interpolated (or extrapolated), and tanks below 50 and above 80 use a ratio. The party
  bonus (+1–5 % on retail, a few seconds after zoning) and food's HP aren't applied.
* **Class actions 1–50** ([Combat](combat.md#class-and-role-actions-levels-150)): no egis or fairy,
  movement actions do nothing on the server, barriers don't absorb damage, Bloodbath doesn't heal, Cover
  doesn't redirect, Thrill of Battle doesn't raise max HP, Peloton is the caster's only.
* **The ARR jobs at 51–100** ([Combat](combat.md#the-arr-jobs-levels-51100), 2026-11-10, untested in game): the
  ActorGauge offsets of the Warrior, Monk, Dragoon,
  Bard, Ninja, Black Mage and Scholar gauges are FFXIVClientStructs' less 7 as the Paladin's and Summoner's are in Bob's
  captures, not seen for those jobs (a gauge showing nothing or the wrong thing would be that); ground-targeted actions
  (Liturgy of the Bell, Sacred Soil, Ley Lines, Doton, Earthly Star) put their effect on the caster or the target;
  the Army's Paeon's speed-up, Triplecast, the Mage's Ballad's Bloodletter resets, Ten Chi Jin's
  three-mudra lock, Deployment Tactics' spread, Excogitation's trigger (it heals at once), Fey Union's drain, Expedient's
  speed and the demi-summons and Seraph as pets aren't done; Lightwyrm Trance uses Dreadwyrm Trance's status (no row of
  its own in Boss Mod's list). The Summoner's arcanum order and attunement counts and the Ninja's mudra IDs 18805-18807
  are from retail's captures; the rest of the mechanics are from the job guide's text.
* **The jobs from Heavensward on** ([Combat](combat.md#the-jobs-from-heavensward-on-levels-1100), 2026-11-10,
  untested in game): their gauges' offsets are FFXIVClientStructs' less 7 (only the Dark Knight's
  is seen in Bob's captures). No pets (the simulacrum, turret and queen hit with the job's weaponskills; the Pictomancer's
  muses hit at once), barriers don't absorb (so The Blackest Night's Dark Arts comes at once, and the
  Sage gets no Addersting: Toxikon is never usable), Kardia's heals, Synastry's echo, Collective Unconscious's regen,
  Excogitation-like delayed heals (Exaltation, Catharsis of Corundum, Vigilant) land at once or not at all, ground areas (Salted Earth, Earthly Star, Doton) go on the target or the caster,
  movement actions (Shadowstride, Trajectory, Slither, En Avant, Smudge, Hell's Ingress, the Red Mage's Corps-a-corps,
  Displacement) don't move anyone, Devilment's and Chain Stratagem's critical rates aren't counted, Heat Blast doesn't
  take time off Gauss Round and Ricochet, the Scarlet Delirium chain's MP (200) is a guess, and the Red Mage's 45960-45962
  are taken to be the Magicked Swordplay Enchanted ones. Bots of these jobs (now in the Duty Finder draw) are untested
  in game: their gear, glamours and weapons by ClassJobCategory.
* **Healer bots' heals** are one single-target GCD heal (`heal_action`); they don't use the healers' abilities
  (Lustrate, Excogitation, Indomitability, Tetragrammaton, Divine Benison...) or area heals, and the rotation scripts
  can't see the party's HP.
* Barriers (since 2026-11-11, [Combat](combat.md#barriers)) are the 7.x tooltips' sizes; retail's Galvanize after
  Adloquium left 2.43-2.50 times the heal as shield nine times in Bob's captures (other players' Scholars, Duty Finder)
  and 1.18-1.93 four times, not worked out (a critical heal's Catalyze, two barriers at once, or the tooltip being
  another level's). Celestial Intersection and Improvised Finish give no barrier yet (their scripts give no status to
  hold one); Haima's five Haimatinon don't renew it; Divine Caress doesn't leave Divine Aura.
* Sprint and Jog over a zone change: Kawari drops statuses there; retail sometimes kept Jog in the new zone's list and
  sometimes didn't (no rule found yet, [Combat](combat.md#sprint-and-jog)). 8 of 37 retail Sprints lasted 10 s instead
  of 20 (all on the new 2026.10.06 characters), unexplained.
* No Limit Break gauge or Limit Break actions.

* **Teleport animation stayed on** after a teleport within the same zone (Bentbranch, 2026-10-16; Moraby Drydocks,
  2026-10-22): Kawari sent warp type 1 where retail sends 4 (see [Travel](travel.md#teleporting)); fixed 2026-10-22,
  untested in game. Retail's ActorControlSelf 263/253 around the warp still aren't sent.
* Anything that keeps a player's connection busy for a second or so (a slow sheet read in a loop, say) desyncs the
  client's Oodle stream: every later packet from it fails to parse. Since 2026-11-14 the connection is dropped after
  three such packets (`stability.md`), so the client shows the connection lost instead of freezing. Why a delay
  breaks the stream, rather than only slowing it, isn't known.

## Items

Everything of 2026-12-28 ([Items](items.md)) is from captures or sheets and **not played yet**.

* **Folklore tomes** (4107) aren't handled. PlayerSetup's three 2-byte masks (Miner, Botanist, Fisher) and the bit (the
  GatheringSubCategory row's place in its class's) are known, but the client is told of a new one by a packet of its own
  (a u16 row and a u8, `0x140be4830`) whose opcode isn't: no capture has a tome used. They say "Unhandled item type".
* **Coffers**: 22357's contents aren't known to anyone. Which come in high quality is known for two. Retail's odds for the
  seven that give one thing aren't known, only how often each came to LuminaSupplemental's players. 1952 in a duty is by
  the line's own words. A piece goes to the bags; retail puts gear in the armoury chest by a setting of the client's.
* **Guesses, no retail use recorded**: Phoenix Down's revive (as Raise's), the status potions (841; their Poison does no
  damage), Company Seal Vouchers' and certifications' packets, a Fantasia being used up as it's used, and that Storm Tracers,
  Reagan Pepper, crackers and the like are used up as confetti is.
* **Items that still do nothing**, and are kept: crafting and gathering manuals (816), regeneration potions of the deep
  dungeons (8667: status 648 for 30 s from 20309, its ticks not worked out), Sanction (850), chocobo feed (2483), Triple
  Triad card packs, eggs and gift bags (2120), Tales of Adventure (25174), field notes (19743), Occult Crescent's soul
  shards (43142), relic scrolls (1058), Company-issue tonics (1053), and a few one-off ones. Their numbers in the
  ItemAction sheet aren't statuses or actions, and no capture has one used.
* A used item's recast is only told to the client; an early use isn't refused.
* A Cordial's GP comes with its effect; retail's came 0.62 s later with the EffectResult.
* Fashion accessories learned here before 2026-12-28 are other ones than their items' (the row was taken for the Order).

## Spiritbond, condition and materia extraction

* Materia extraction follows retail's own (ClientTrigger 437 and action 2469, Bob's capture abdc2c14, since
  2026-12-05) and isn't played against the client yet: from worn gear only was recorded, a full bag's refusal
  wasn't, and ActorControlSelf 521, 57, 540 and UpdateClassInfo after it aren't sent. Self-repair still follows
  retail's desynthesis flow (ClientTrigger 2800, EventStart type 0x19, scene 0, yield, return), uncaptured and
  untested in game.
* Combat spiritbond at duty/FATE completion is a stand-in fitted to the captures (`spiritbond::content_base`).
* Quick synthesis doesn't wear gear per item; failed duties and FATEs don't wear or bond at all (retail: treasure
  dungeons and FATEs still do); fishing, Reduced Durability Loss and the self-repair "repair all" mode 3 aren't done.
* Gear for every class (MaterializeType 1, 7, 10) extracts any War or Magic materia (one retail ring gave a White
  Mage Skill Speed); a crafter's or gatherer's own from it is a guess. Materia from a shop or a reward comes without
  its Materia row and grade in the item (only extracted materia has them).

## Character windows

* **Hair highlights** of characters saved before `77d5315`, or imported from an Auracite dump (its plugin always
  writes `has_highlights` false), are off until set again at the aesthetician (or with a Fantasia) (character windows, "Hair highlights").

* **Adventurer Plate**: Kawari has no free companies, so the crest and FC name are empty. CharaCardData's byte 0x43 (`unk13`, 1 on retail), the state number at 0x1C (2) and Data32's first u32 (0 on
  retail; FFXIVClientStructs calls it a timestamp) aren't understood. Plates saved before
  `update-2026-10-20_adventurer_plate_saved` show timestamp 0 until saved again.
* **Achievements**: only Types 2, 3, 6, 8, 9 and 20 and counter 11 are completed automatically (of 33 Types and 1128
  counters), and what those Types mean is the community's reading of the sheet, not checked on retail. Mapping the
  Realm needs every part of the map discovered, and Kawari reveals map parts one at a time as the player walks into
  them (retail sometimes reveals a whole map at once, see `server/zone.rs`), so it depends on that working for every
  part of a zone. Nearly completed lists are always empty. Whether retail also sends
  LogMessage 952 ("… earned the achievement …") on completion, or the client prints it, isn't known.

* `!` debug commands are only recognised in zone chat (Say/Shout/Yell); in Party, Tell, Linkshell, Free Company or
  Novice Network chat they're posted as ordinary messages (upstream's behaviour).

## Glamour dresser, plates and armoire

* New and untested in game (2026-10-24): the dresser, plates and armoire follow Bob's retail capture.
* Applying a glamour plate (character window, gearsets with a plate linked) and the mender's repairs follow Bob's
  capture of 2026-10-24 and are untested in game. ActorControlSelf 1801 and the repair ones (90, 91, 93) are sent as
  retail without being understood; 57 and 804 after a plate aren't sent.
* A gearset's linked plate (2026-11-02): the plain EquipGearset's plate byte is now applied, as retail did (until now
  only EquipGearsetGlamour's was); untested in game. Bob's client sent no plate at all for his linked gearset in Old
  Gridania (three clicks at two places, each soon after he had set a portrait) and did in New Gridania: why isn't
  known (the client's own check; Kawari has nothing to apply then).
* Not done: outfit sets, armoire items on plates, glamour prisms, dyeing a dresser item, self-repair, materia
  extraction. SaveGlamourPlate's last 124 bytes and its second 12 flags aren't understood; ArmoireInfo's meaning
  isn't known (it's sent as retail's 1 and zeros).
* Gold Saucer tabs: the Chocobo tab (1900) isn't answered (opcode 661 is the racing chocobo, RaceChocoboManager's
  layout, and Kawari has none; ActorControlSelf 933 `[3]` isn't understood), nor is 2010 (opcode 410, AgentId 0xB9,
  layout partly read); GoldSaucerInformation for the General tab is sent as zeros. Mahjong's 2001 `[0, 1500, 1500]`
  is sent. Nor is the free company's activity list (client opcode 708, paged), or CustomTalk 200
  (CmnDefMiniGame) at the Hourglass.

## Crafting

* Rewritten to Bob's retail capture of 2026-10-24 and untested in game since. Retail's pauses (the GainEffects ~2 s
  after a step, back to the log 1.5–3 s after the item, a quick synthesis' items every ~2 s) are sent at once.
* Scene params 1–3 and 18 were 0 on retail too; StartCraft's 136153 isn't understood.
* EXP is a stand-in between the recipe levels retail showed (1, 71, and 50 made at 72): no sheet column for it has been found.
  That quality's bonus grows evenly up to its 300 % at full isn't seen either.
* Condition chances are Craftimizer's (Teamcraft's differ); whether Heart and Soul, Quick Innovation and Careful
  Observation change the condition is disputed (Kawari: only Careful Observation does).
* The buffs' Action rows also come as ActionRequests, which the action pipeline sees as unscripted actions (a warning).
* An emptied material stack goes as an UpdateInventorySlot of an empty item (as item moves do); retail's capture had
  no stack emptied by a synthesis.
* Recipes made before 2026-10-26 aren't in the Crafting Log (Quick Synthesis) until made again.
* Not done: trial synthesis, collectables (collectability, CollectablesShop), food and potions, specialist and Manipulation's quest unlock
  (the client greys those actions; the server doesn't check), crafting leves.

## Gathering

* **Fishing** (2026-11-13): what bites, when and how hard is built from the community's catch logs
  (`fishing.rs`, [Gathering](gathering.md#fishing)); the packets aren't, for want of a retail capture of some fishing.
  Lures, Patience, Chum, Identical Cast, Surface Slap, ocean fishing and spearfishing aren't in the rules.
* **Triple Triad** (2026-11-13): the match's rules are built (`triple_triad.rs`, [Gold Saucer](gold-saucer.md#triple-triad));
  the packets, the NPCs' decks read from the TripleTriad sheet, retail's NPC choice of move and the rewards aren't,
  for want of a retail capture of a match.

* Rewritten to Bob's retail capture of 2026-10-24 and untested in game since. Actions at a node go through the action
  pipeline as if the client had sent an ActionRequest; whether the pipeline lets them through while at a node isn't
  tested.
* The window's slots keep the sheet's order (retail shuffles them per base); the "rare" flag (16) and the boon 255 of
  some unspoiled items aren't worked out; a level 60 harvesting node once had flags 0x798.
* The gathering chance is fitted to two old (2013) measurements (retail showed 100 everywhere for Bob's high-level
  gatherers); a capture of a low-level gatherer on items near its level would check it; EXP below 22 levels under the gatherer and the
  ranged node bonuses' upper ends aren't known; one returning point in the capture (ActorControlSelf 109 for 30631
  where 30503 was expected) isn't explained.
* GP is gear only (no base GP known; ParamGrow has none); the GP traits' quests aren't checked.
* Points come from Bob's captures: 20 zones only (none in Western La Noscea, the Sea of Clouds and most of
  Thanalan, nor Endwalker's and Dawntrail's zones). GatherBuddy Reborn's `world_locations.json` has 2,116 points'
  positions but no layout IDs.
* The Giving Land gives its status but no extra crystals (its yield isn't known); Revisit, Nymeia's Ward, Eureka
  Moment's traits, collectables (Collect, Scour, Brazen, Meticulous, Scrutiny, Collector's Focus, Priming Touch),
  folklore tomes, Truth being needed for unspoiled points, Lay of the Land, hidden items' chances and treasure maps
  aren't done. Spearfishing and fishing are separate (upstream's fishing).
* A used-up timed point stays visible (empty) until it despawns; each player sees their own phases and integrity.

## Grand Companies

See [Grand Companies](grand-company.md). Untested in game (2026-10-29).

* **Promotions** are played as retail's one captured (Private Third Class to Second, capture 7a4214b7, 2026-11-17),
  a rank without a reward; what follows a rank's reward scene (5, 6, 9, 10) is still a guess. What the new rank
  unlocks isn't given: expert delivery, the company leves, changing companies.
* **Changing companies** (the officer's scene 7, for a member of another company) isn't done; the event ends.
* **Supply and provisioning missions** open and close, but handing items in (seals, EXP) isn't recorded or done.
* **The quartermaster** sends no InventoryTransactions (retail sent three a purchase). Ventures (21072, which Kawari
  keeps as a currency) bought there aren't checked. A purchase over the seals the client showed is refused with no
  message.
* **My Little Chocobo**: a name longer than 17 bytes comes in a text yield of a size not recorded (the client's
  limit isn't known: Kawari takes up to 20 characters), and retail's answer to an unusable name isn't known (Kawari
  resumes the yield with 0). Retail's Unknown452 after the hand-over and Unknown159 (seen after the officer's menu and
  the whistle) aren't sent. The Maelstrom's version (701) has only its acceptance recorded.

## Chocobo companion

* Untested in game (2026-10-24). Its fighting is from one capture at level 88 with Attacker at 6: how its HP and
  damage grow with level (ParamGrow's HpModifier is the stand-in), its skills' timing in Defender Stance, and the
  whole of Healer Stance (the Wiki's account) aren't recorded. Choco Guard does nothing (its status isn't known),
  Choco Surge doesn't raise healing, Choco Regen's ticks aren't scaled, Choco Medica heals one target, the
  Accuracy, Critical Hit and Attack Speed traits do nothing, and its attack range (3 yalms) is a guess.
* Companion EXP from a kill is a stand-in: as much as its owner's base EXP for it (retail's monsters well below Bob
  gave neither of them any). Retail's rank-up and onion packets aren't recorded (only CompanionUpdate is sent); the
  Challenge Log's Bosom Buddies, chocobo raising at a stable, the favourite feed, colouring, renaming (My Little Chocobo names it), its party-list
  entry, Examine on it and pillion on one's own chocobo aren't done.
* ActorControl 36/267 and 54 after it appears aren't understood; retail's spawn display flag 0x20 is left out.
* The premium saddlebag isn't offered; the saddlebag can be opened anywhere.

## Auracite backups

* Gear sets, hotbars and macros come back only through the plugin's settings-file restore (they live on the PC);
  backups made before kawari-diagnostics `babddba` don't have the files, nor the adventurer plate.
* Only the members in [Auracite Backups](auracite.md#what-each-importer-takes) are imported. Gear sets, retainers
  (no appearance in the backup to hire them with), achievements, hotbars, macros, tribal reputation, logs and records
  are only kept (`auracite_extended`) until Kawari has somewhere for them.
* A quest's flags and accepting class aren't kept (Kawari's `PersistentQuest` has neither); the export writes them as 0.
* ArchonEngine ControlPanel's character snapshots and restores don't cover the `auracite_extended` row.

## Settings backup

* The game's Server Backup (client settings and character configuration) isn't served: it uses its own TCP
  connection (`SaveDataBankHost`/`SaveDataBankPort`, default config-dl.ffxiv.com:55000), which Bob's Chronofoil
  captures of 2026-10-24/25 don't include. Its protocol is unknown until it's recorded with `tools/sdbrelay`
  ([Settings Backup](settings-backup.md)); until then gear sets, hotbars and macros come back through Auracite
  (Kawari)'s settings-file restore.

## Systems (upstream gaps the fork hasn't touched)

Duty completion isn't saved per player; housing doesn't persist
furniture; market board, trade, retainers, blacklist and fellowships are placeholders. See `FORK_ROADMAP.md`.

## The world server's two tasks (2026-11-05)

* The message loop and the tick no longer deadlock ([Timing](timing.md#the-worlds-turn-2026-11-05)), but the locks
  inside a step are still taken in either order (`data` then `network` in about 75 places, the other way in about 45);
  that's only safe while those two tasks are the only ones that take them, each holding the turn. A new task that
  touches the world must take the turn too. A step that never ends (a loop that doesn't finish) stops the world for
  180 s, then the server ends itself and `kawari-run` starts it again (`stability.md`, 2026-11-14).

## ArchonEngine ControlPanel

* Gil purchases only work while the character is logged out (by design, see [Saving](saving.md)).
* 162 costume sets in the Shop have no contents yet and can't be bought until an admin adds them.
* Store items arrive as items; what they do when used depends on server support.
* Packet captures (`data/captures`, one file per connection while capturing is on) have no limit; only Diagnostics'
  clear button removes them.
* The battle replay (2.25.0) was checked in a test ArchonEngine ControlPanel with an action index made from exported
  sheets (no Omen sheet there, so every cone came out 90°), not yet on Bob's server with `kawari-questdump actions` from
  his own install. Actors show by BNpcBase and level, not their names (no BNpcName list read from the game yet). A
  capture is read from Kawari's decoded text, so a packet whose Debug text changes shape (a renamed field) silently
  drops out of it.
* `!mark` and Kawari Probe 0.7.0's *why am I stuck* window are built and tested outside the game only (the Probe in CI,
  `!mark`'s parsing in a test); neither has been used in game yet. The Probe's three hooks (UseAction,
  ShowLogMessage, ShowLogMessageUInt) come from ClientStructs; a wrong one shows as failed in the window, the rest
  still read.

## Achievements

* Achievement items (the Achievement sheet's Item) are given as an obtained item with its log line; no retail
  completion with one was recorded, so the packets, and what happens with a full inventory (retail may keep it for
  Jonathas), aren't checked. Titles from elsewhere (quests, Grand Company ranks, PvP) aren't given.

## FATEs

* Six FATEs are scripted from retail ([FATEs](fates.md)): 586 and 493, boss FATEs, 555, fifteen enemies to defeat, 227 and 487, the same
  beside guards, and 466, objects to keep whole, each from one or two players' runs; the last four not played on Kawari. The other FATEs a zone picks still run with nothing in
  them. What a FATE's progress and rewards do with several players wasn't captured.
* **The FATE framework** (2026-12-20, after Bob's mark that basic FATE logic was missing), what is known to be
  missing or unchecked still:
  * One above a FATE's level is left be by its enemies and can't act on them (built), but an area action of theirs
    aimed at something else still lands on a FATE's enemy beside it, and an enemy already fighting someone who
    then turns their sync off keeps fighting them. Neither is in a capture.
  * Leaving a FATE's area while synced: retail ends the sync (not captured; Bob never left one synced). Kawari
    keeps it until the FATE ends or the zone is left.
  * Retail's 2351/2352 for a FATE's start NPC at zone-in and zone-out, and 2357 for each FATE at zone-out, aren't
    sent.
  * With one player in every capture: who is told of kills and counted as taking part when several fight, how
    rewards are rated (the medal), and what a party shares, aren't known.
  * Each other kind (escort, gather, chain) needs a capture.
  * **FATEs 227, 466 and 487** (2026-12-30, [FATEs](fates.md#a-fates-own-side-and-enemies-who-come-from-afar-fateown_side-fate_castrs)), run in a test
    world only, not in game. Guesses: which guard or object an enemy goes for (random), 487's guards' posts (they stood
    elsewhere each time), that 466 fails with its last object rather than by the clock, how often 487's enemies would use 595, 596 and
    308 again (none lived to), what a guard does whom nobody relieves in 487 and 466 (none fell). The 8-byte packet (opcode 621: the NPC's ID)
    retail sends right before ActorControl 54 isn't sent. 466's enemies' 738 on players and most amounts on players weren't seen.
* **Which FATEs come when** (2026-12-30, [FATEs](fates.md#which-fates-a-zone-has-and-when)): not played on Kawari yet.
  * Who shares a group is worked out from who was never there together: sure for a zone watched for ten hours (155, 818),
    a best guess for one watched for two (139, 147). How the next of a group is picked, and what rolls the gap, isn't known; both are random here.
  * Places in a group of several may be several groups of one the captures couldn't tell apart (399's seven).
  * Chained FATEs (501's 502 to 504, 505's 506) still don't follow the one before them: the sheet's `FATEChain` ones are left out, as upstream has it.
  * Zones not watched for an hour (397, 398, 400, 401, 402, 621 and others) have upstream's five at random, with the gaps.
* **FATE 555** (2026-12-19), not from the capture or not built:
  * First played on 2026-12-19 (`3d47d21`): the enemies came, fought and were counted by the server, but they
    didn't pose, and the client showed no progress. Their poses, Behavior 30344 and the answer to ClientTrigger 812
    are built since. Played again on `d68b8a4`: still no progress on the client, and Bob saw no pose in his fights.
    Since then each kill is told with a `FateStatus` (and the first with `FateTakingPart`) as retail's were, and
    the pose's ten seconds count from the enemy's first being hit. Played on `fe67ed2`: the progress showed, but
    the zone brought each fallen zombie back as its own, uncounted (fixed, `actor::comes_back`); not played to its
    end yet. Should the progress ever not show, what's left unlike retail at a FATE's start is its first packets (retail: ActorControl 2353
    `[555, 1]`, UnkFate, 2356, ActorControl 2353 `[555, 4]`, FateUpdate 0, UnkFate, ActorControlSelf 2353, 2370;
    Kawari sends its 2353s as ActorControlSelf, the first UnkFate with no start time, and no 2370 for a horde.)
  * `FateStatus` and `FateTakingPart` go to the FATE's participants (those who have fought in it); with one player
    in the capture, whether retail sends them to others in its area isn't known. What `FateTakingPart` is for is
    a guess from when it came.
  * The pose's two ways (health at 73.5 % or under; ten seconds after its first hit) are fitted to 22 of the 24 seen; what the
    number after the yell's line is (0 to 98, sent as a random one) isn't known.
  * `FateStatus` isn't answered for a FATE that has just ended (retail answered the client's 812 right after 555
    ended, with its last progress), and what its byte at 13 says isn't known (sent as recorded).
  * Layout 4492745's spot is the middle of the two spawns seen of it (13 yalms apart), and the three spots are the
    middles of their spawns, not the layout's own (FATE enemies aren't in the client's files).
  * The enemies' timelines give each action a `first_uses` spread and an `every` from 2 to 4 gaps; 718's `every`
    isn't retail's (no enemy lived to use it twice). 866's area and what its hit does beyond the damage weren't read.
  * Whether a quest's credit takes more than fighting in it.
  * Kawari's packets at a FATE's start are its own order (retail's first 2353 and its `[fate, 4]` go to everyone as
    ActorControl, and a FateUpdate 0 comes between the two UnkFates).
* A FATE that fails sends its state 0 `FAILED_GONE_AFTER` (1.2 s) later unless it has a side of its own; retail's comes with
  the last of its NPCs gone.
* Entering a zone, Kawari sends FateInit before CreateFateContext; retail creates the contexts first (during the
  loading screen) and sends FateInit after the player has loaded in. Not known to break anything.
* What 2352 (`UnkFate2`, sent with the FATE start NPC's actor ID on leaving) does isn't known.
* FATE rewards ([Level Sync](level-sync.md#fate-rewards)) are gold rank's EXP, gil and Grand Company seals, for whoever helped
  defeat its enemies; no items, ranks or the reward window (opcode 291 on 2026.09.15, 72 bytes, not known for 2026.10.06).

## Combat (found 2026-10-17)

* Enemy area attacks now count a player half a yalm past their edge as caught (was a whole yalm); retail's exact margin
  isn't measured (Bob's retail captures have no area attack on him that he dodged).
* The blanga's timeline casts Terror Eye 6 s in and every 20 s, at its target; retail's cast it once in its 28 s, at
  the ground among the allies. One run; needs more before changing it.

## Packet layouts (from retail captures)

* **EffectResult / EffectResultBasic**: the HP is the packet's own actor's (retail sends each actor's result from that
  actor); the ID at 8, which Kawari calls `target_id`, is sometimes someone else (20 of 96 EffectResults in To Guard a
  Guardian).
* **To Guard a Guardian's masked mage**: retail spawns it not hostile and, when it engages, sends ToggleWeapon,
  SetEventState 0, SetBattle 1 and SetTarget. Kawari now spawns it not hostile and lets the first hit start it, but
  sends none of those: check in game that it can be attacked and its nameplate turns hostile.
* **Display flags 0x008 and 0x200**: To Guard a Guardian's scenery NPCs have them (no health bar, not targetable on
  retail); which bit does which isn't known (Kawari calls 0x008 `UNK2`, 0x200 has no name). They're copied as a pair.
* **The gargoyle's wait** in To Guard a Guardian is 5 s after it appears, retail's time; Kawari has no "player has
  loaded in" trigger for scripts, so a slow load could let it set off early.

## Packet layouts (from the client)

Confident findings from `kawari-opcodescan layouts` on 2026.10.16 that haven't been acted on yet. The client reads
bytes Kawari pads or calls `unk` in FinishQuest, Countdown, FriendRemoved, MarketBoardPurchase,
ZoneInit, AoeEffect8, PlayerClassInfo, ContentFinderCommencing and Mount. The table is in
[Packet Layouts from the Client](packet-layouts.md#leads-confident-findings-worth-checking-next). Each needs the
handler read or a recording before a struct changes.

* 34 server and 5 client packets aren't mapped at all, mostly handlers reached through virtual calls.

## Packet sizes (from retail captures)

Packets whose size on retail isn't what `opcodes.yml` says, from Bob's Chronofoil captures (every version since June
2026; checked 2026-10-17). Kawari serializes each packet from its struct, so the effect depends on the packet:

* **EventScene255**: 1048 bytes on retail (2026.06.18, 09.15, 10.06), 1052 in `opcodes.yml`. Kawari sends it for
  scenes with 129–255 arguments (`event_scene.rs`): check the struct.
* **TitleList**: 120 bytes on retail (06.18–09.15), 112 in `opcodes.yml`. Kawari sends a 112-byte unlock bitmask
  (`TITLE_UNLOCK_BITMASK_SIZE`), so titles in retail's last 8 bytes probably can't show as unlocked.
* **DeepDungeonParty**: 24 bytes on retail (10.06, the Palace of the Dead), 20 in `opcodes.yml`; for the
  `Deep-Dungeon` branch.
* **StatusEffectListDouble**: 744 bytes on retail (about 22,000 packets over three versions), 720 in `opcodes.yml`.
  Kawari doesn't send it. Retail sent it for players only, never NPCs (20,537 for others, 2,221 for oneself, against
  StatusEffectList's 44,688, 10,080 and 37,901 for NPCs), and its first byte isn't a ClassJob as StatusEffectList's is,
  so its header differs and isn't worked out; which players get it (54 of 1,306 players only ever had it, 7 both) isn't
  either.
* **CrossRealmListingsRequest2** (client): 64 bytes on retail, 40 in `opcodes.yml`.

## Duty scripts against duty-sim (2026-11-10)

`questkit duty-sim` passes clean since its second pass (21 of 21 runs, `duties/known.json` empty;
[Testing](testing.md#duty-sim)). What's left from it, none of it played:

* The seven new or changed `onPartyWipe`s ([Dungeons](dungeons.md#at-a-wipe-duty-by-duty-2026-11-10)) were never seen
  on retail and are only rehearsed in the simulator. Not handled: a boss that has fallen while its add or the dragon
  still stands (Brayflox: no music at the next pull); Toto-Rak's last boss's tail model after a wipe; whether
  Brayflox's ledge goblin calls again.
* **Sastasha's captains run off** instead of dying (retail's, eight runs), by the simulator only: whether
  `retreat_bnpc` finds the way down the corridor on Kawari's navmesh isn't known (he's taken away 22 or 24 s later
  wherever he is, and the way on opens as he turns either way). What retail sends as he turns and when his coffers
  come wasn't read. Denn now comes only as someone walks into the cove's range (`EVENT_RANGE_BOSS`, the one that has
  played his cutscene): if that range didn't fire, he wouldn't come.
* **The Tam-Tara rooms' boss** comes as the last of the pack falls; in three of fifteen retail rooms it came with one
  still standing at 1-5 %, by a rule not found.
* `duty-sim` doesn't fight: enmity, hits and the party's NPCs aren't in it, and a boss retail pulled more than once
  isn't rehearsed. Event ranges are written into a fixture by hand (Sastasha's cove, at retail's time: it shows that
  the range brings Denn, not that the server fires it). `cargo test` (with `bundle_tests.rs`) runs on PRs, pushes to
  master and by hand, not on every push to `test-pending`.

## Bundle 20261110-182408 (the Stone Vigil, 2026-11-10)

Fixed in code and by test or simulation; none played yet.

* The toss: the one hit lands where they stood (retail's ActorControl 220 said so too). Whether the client shows the throw from kind 62 and 220 alone isn't known until it's played.
* "Bots don't attack during dodging": a waiting bot is given its target's position; there's no test (it needs the
  game's data).
* "Party bots normally wouldn't dodge but player bots should" was read as: Duty Support members keep their set
  spots, Player NPCs dodge by the shapes they see. If he meant something else, this is the place to change
  (`party_bot`'s `authored`).

## The Howling Eye, fleshed out (2026-11-11)

* What Garuda does after 661 (Aerial Blast again, the satin plumes, 661) is a guess: retail's one run that got there
  ended at 3 %. Eye of the Storm's damage (1061) is a guess: nobody was ever in its ring. 659 after a return comes
  once a phase as recorded; when it comes again isn't known (the pull's 49.5 s).
* A cracked monolith's threshold (65 %) is somewhere in 60.6-69.5 %, from four sightings.

## A duty's beginning (2026-11-11)

* A duty waits for every player's opening before it begins, and holds its enemies and the party's bots meanwhile;
  a player who never finishes it (a crash in the opening) holds the duty until they leave and someone else is ready.
* "Moving sometimes stutters" on the airship (bundle 20261111-112150): nothing on the server's side shows it (every
  PingSync answered within a millisecond, no position sent to the player there.)

## Mounts in quests (2026-11-14)

* Not played in game yet. Wedge putting the player back on the reaper in 1005's ride (scenes 17, 23, 30) is the
  client's script with scene 9's retail ending; no capture got off the reaper in those sequences.
* `fixture --chronofoil` now keeps mounts, dismounts and yield IDs; older fixtures have them only where the captures
  showed them (1005's three, 1190, 1192); a fixture made before from a capture with others lacks them. The captures
  at hand were all read: no other quest put the player on a mount.

## Quest travel (2026-11-14; the airship ticketers of 2026-11-11)

Rides are answered in every sequence the client offers them ([Quests](quests.md), Quest travel). None played in game
yet; all unseen on retail (where they go is a recorded ride's).

* Only quests with a script and a client script listing in the dumps `questkit travel` was given are covered (774
  listings, 305 scripted quests); a quest scripted later needs `questkit travel` run again with the dumps (CI has
  none, so it can't).
* Questions no recording shows the way of: Grehfarr's in 107 (scenes 5 and 13), Cid's in 521 (14, 26, 31, 36), and
  1000460's in 1189, 1191 and 1448's sequence 255 (no copy of the question left for it). L'nophlo, Limsa Lominsa's
  ticketer, has no recorded ride in any quest.
* A quest not yet scripted can't be travelled through at all.
* The 561 talks the scripts left unanswered are all answered now (272 lines from the client's script,
  `quest_side_talks.json`; 289 NPCs with nothing to say), and none has a recording or has been played in game: a
  wrong one would be an NPC saying a neighbour's line, or one silent who has a line (`quests.md`, Side talk). The 67
  read by hand (`tools/questkit/sidetalk_hand.json`) are the ones to look at first, and of those 782's youths in
  sequence 3 (which two of the three speak), and the scenes that are more than a talk, whose flags are a guess from
  like scenes: 1005's sequences 9 and 10, 1190's Kuplo Kopp in 4, 1358's private and corpses, 3874's F'lhaminn.
* 3872's privates have a line for after the salute that may never be seen: their salute's scene walks them off.
* Quest battles, from going over 65 against every packet of its retail runs (2026-11-14), unplayed:
  * 79's crimson nails spawned unseen and were never brought into view; they are now with the trial's nails'
    numbers (timeline 142, 0.7 s), since the one Recorder run of 79 doesn't have retail's.
  * The weather retail forced in 12, 36 and 38 (19 as their cutscene begins) and 56 (10 with sequence 3, 1 with 5)
    is set now, and the zone's own comes back as a battle is won or lost: with "Duty Complete", which is when
    retail's did in 12, 36 and 38 and about 4 s before it did in 56 and 65 (as the player left).
  * A thaumaturge NPC's Astral Fire or Umbral Ice doesn't run out (`thunderhead.rs`): 48 of 8,637 of retail's
    spells went otherwise, most looking like an element that had. What the client does with ActorControl 503 isn't
    known, nor whether retail numbers an enemy again when it comes back onto the list (Kawari does). ActorControl 11
    (a player, `[enemy, 1 or 2]`; a handful in the captures) still isn't sent.
  * A summoned pet's coming into view is from other players' and Bob's own summonings in the captures; a party
    bot's pet and Urianger's carbuncle in 65 (a battle NPC of the layout) come as they did.
  * The fixtures made before 2026-11-14 have no yell, weather or warp events (`questkit.md`): a battle with a
    Chronofoil run could be remade to hold its script to them.
* Escape from Castrum Centri's battle (65): that Biggs or Wedge falling loses it is Bob's, from the story, with no
  retail run of it; Urianger and Papalymo falling in the second part doesn't lose it (not known either way). Its two
  event objects by the bound Scions are spawned as retail's were, unseen in game: if they aren't in the instance's
  layout as the server reads it, they come without their layout ID and show nothing.
* The quest battle prompt's reply counts losses since logging in only, and the easier battle the client then offers
  isn't acted on (the Echo isn't played). SpawnObject's third byte has a flag 4 on retail that Kawari doesn't send.
* An ally with a tank's role `protect`s unless told not to: where retail's ally only fights its own enemy (Biggs),
  that takes everyone off the player and onto the ally. `battle-sim` doesn't model who attacks whom, so it can't
  tell; the other quest battles' tanks weren't looked at again.
* `questkit travel` writes `quest_travel.json` from the dump folders it's given alone, so run with fewer dumps than
  last time it drops the other quests' rides (`questkit sidetalk` keeps them; travel should).

## Bob's marks of 2026-11-11 (quest battle 86, cast aims)

None of it played yet.

* Quest battle 86's talker engages and leaves the fight as retail's did (`engage_bnpc`); whether the client shows its
  red nameplate and drawn weapon from those ActorControls alone is untested.
* Casts are aimed as retail's for the 706 actions seen on themselves or on no one; the three seen both ways (120, 129,
  135) and every action not seen still go by CastType.
* The win's exit (territory 138, retail's pop range 4294805) has no fixture: `battle-sim` doesn't follow the player
  out.

## World bots (2026-11-11)

Stage 1 of [World Bots](world-bots.md); nothing seen in game yet.

* The places are found from each zone's layout: whether the marketboards' CustomTalk names (`CmnDefMarketBoard…`)
  and the innkeepers' Warps find every board and inn, and nothing else, is only known when the server logs them
  (`!worldbots` in the zone.)
* Retail's standing spots are kept for the six city zones only; elsewhere bots stand in a ring round their place.
* The shares of their trips, an inn's stay and a loading screen's length are guesses.
* No weapons drawn, minions, mounts or crafting yet; they don't turn to face their place after a walk.
* Sitting (2026-11-11): how often a bot goes to a seat or sits on the ground is a guess; seats are retail's 47 in the
  six city zones only.
* A spot must be reachable on the navmesh from the zone's landing: a zone whose navmesh doesn't join up (a raised
  walkway the navmesh lacks) puts fewer spots there; recorded spots aren't checked (retail stood there.)
* Friends kept from a world bot before 2026-11-11's second pass have the content ID of the actor it was then, so
  they're called as a copy, never found in the crowd.
* Searching for one, or a tell to one, finds no character.
* How long world bots wait after a client comes in (3 s) and how many come a tick (4) are guesses: if the zone's NPCs
  still load late in a busy city, they want longer or fewer.

## Raises, boss-fight spots and drop rates (2026-11-10)

None of it played yet.

* **Transcendent** (418) stops hits and ends at the raised one's first action; damage over time still ticks through
  it, and how long retail's lasts is the wiki's 5 s (nobody was raised in Bob's captures.)
* **Boss-fight spots** are where retail's party stood on the whole (medians by role), not each boss's own: a boss with
  attacks on its sides would catch the healer or the ranged there until they dodge. Duty Support members' authored
  spots (`party_spots`) still come first where a duty has them.
* **Mounts and minions** drop at 90 % (or the duty's rate), but no scripted duty's coffer lists one yet.

## Public sources (2026-11-10)

* `questkit sources --duty`'s drafts have no timing for dungeons before cactbot has timelines (A Realm Reborn's have
  triggers only), no damage, HP or levels, and the helpers' actions (the invisible 9020 actors') aren't placed: the
  README lists them for the director. A draft isn't a duty until a capture or Bob's run checks it.
* The Boss Mod reader takes shapes written in a component's constructor line; shapes built in code (rotating cones,
  shapes chosen by a status) are missed, and 4 cones and some rings it read wrongly are filtered by range
  (15-340 degrees; a hole smaller than its ring) rather than understood.
* `public_action_areas.json` is checked against the captures only where an enemy used the cone there: 29 of 838
  (`questkit chronofoil --areas`). Ring holes aren't checked.
* A draft made with `--captures` takes `every` as the median time between an enemy's uses of an action and the damage
  as a median over every run: phases (what a boss does below some HP), the order within a rotation, who it aims at and
  the adds' spawn times aren't worked out (`questkit battle` on the capture's `--battle` shows them). The helpers'
  spots are listed, not turned into director calls.

## The capture pipeline (2026-11-10)

* `--battle`, `--hits`, `--quest` and `--dropin` still read captures themselves, not the ledger
  ([the plan](capture-pipeline.md), stage B's "done when").
* The ledger reads the plain StatusEffectList only (StatusEffectList3, -Double and -PlayerDouble are skipped, and
  the Double is 9,290 to 715 times a version not its table's size), and keeps no `move` events.
* `--actions` has no MP cost (retail doesn't send one per use) and its shortest gap is a recast only for actions used
  back to back.
* `--controls`: 155 ActorControl categories and 31 ClientTrigger categories in the captures have no name in Kawari's
  enums (the tables are in the diagnostics repository, `facts/controls.json`); most of the plentiful ones are sent
  once a zone change (57, 361, 1207, 1208, 143, 1530, 943, 383, 573 to oneself, about 1,250 each in 123 captures).
* `questkit rotation` has no damage, so it can't say a rotation is good, only that it runs, is never idle and uses
  what retail's players use (`--against`); `--against` fails nothing.

## Build and tests

* `inventory::equipped::tests::test_item_level` needs a real game install, so `cargo test --workspace` fails without
  one.
* CI's "Quest replays and scripts" job runs questkit's own tests (`python -m unittest discover tools/questkit/tests`);
  run them before pushing. They failed from 2026-10-20 (`85124c4`) to 2026-10-21 (see the changelog) without anyone
  noticing. "Build and test" (the full Rust build) only runs on pushes to `master`, pull requests and by hand, so a
  branch's run being green doesn't mean the Rust side was built there.
* Running `cargo fmt` on the workspace reformats upstream files; only check the files you changed
  (`rustfmt --check --edition 2024 <files>`).

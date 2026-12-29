# Beastmaster

The limited job of 7.5: it captures beasts, calls them with three Battlehorns, and fights beside the one that's out. How it's
unlocked is the quest's business ([5490](quests.md)); the gourd that teaches the Cu Sith is an item ([Items](items.md#beasts)).

Code: `servers/world/src/server/familiar.rs` (captures, Battlehorns, the familiar, what an action does besides hitting),
`server/instinct.rs` (the Inner Compass' combos), `server/pet.rs` (a pet leaving, the Carbuncle's too),
`zone_connection/unlock.rs` (the list of beasts, the horns), `GameData::beast_of`, the `unlock.battlehorns` column, and the
scripts of its 38 actions, the beasts' 100, their auto-attacks, Aetheric Burst and Threaten under `resources/scripts/actions/`.

**Sources**: Bob's Chronofoil capture 65d51be7 (2026-12-29: levels 1 to 4 in western Thanalan; two captures that failed and one
that took, four summonings of the sabotender and the Cu Sith, a zone change with one out, five fights); the game's own texts and
sheets (XBMPet, Pet, BNpcBase, ModelChara, Action, Trait, Status) for everything later; FFXIVClientStructs' BeastmasterGauge for
the gauge and the combos' rules; the Console Games Wiki and Icy Veins for the combos' multipliers and the horns' recast. **Nothing
past level 4 has been seen on retail**, and none of it is tested in game.

## Which enemies, and which beast

The game's own sheets say it, so there's no list in the server:

* **BNpcBase's Unknown10 is 5** for an enemy a pact can be forged with: 396 of them. Gauge answered as it says: the cactuar and
  the giant tortoise (5) could be, the little ladybug (0) not.
* Its **beast** is the one whose familiar (BNpcBase 18915 and the beast's number) has its model (ModelChara's Type and Model.)
  Each of the 396 has exactly one such family. The goobbue and the rotting goobbue share a model and are told apart by its Base.

The fifty, with the place the Master's Bestiary gives for each, and the enemies in this server's own zones and duties that are it
(their levels in brackets). Those with none are in duties that aren't built here (Cutter's Cry and later), but for the Cu Sith,
which only the gourd teaches.

| | Beast | Kin | Trick | The bestiary says | Here |
|---|---|---|---|---|---|
| 1 | Cu Sith | Beastkin | Rampant | Captured via quest | — |
| 2 | Squirrel | Beastkin | Rampant | Central Shroud | ground squirrel (1–2), star marmot (1–2), deepvoid deathmouse (35–37) and 1 more |
| 3 | Lamb | Beastkin | Rampant | Middle La Noscea | lost lamb (3–4), ornery karakul (35–39) |
| 4 | Pugil | Wavekin | Durant | Middle La Noscea | pugil (4–6), mud pugil (29–30), swamp pugil (32) and 2 more |
| 5 | Opo-opo | Beastkin | Rampant | North Shroud | opo-opo (5–9), galago (8), gully galago (32) |
| 6 | Dodo | Cloudkin | Eldritch | Lower La Noscea | wild dodo (4–9), fat dodo (12–14) |
| 7 | Coblyn | Soulkin | Eldritch | Western Thanalan | silver coblyn (4–6), rusty coblyn (6–8), prism coblyn (10) and 4 more |
| 8 | Diremite | Vilekin | Rampant | Central Shroud | diremite (10–12), dwarf diremite (12), Graffias (24) |
| 9 | Megalocrab | Wavekin | Durant | Middle La Noscea | megalocrab (10–13), snipper (32) |
| 10 | Wespe | Vilekin | Volant | Central Thanalan | huge hornet (1–4), wespe (10–13), killer wespe (13) and 1 more |
| 11 | Vulture | Cloudkin | Volant | Western Thanalan | circling vulture (5), nesting buzzard (6), northern vulture (8–20) and 6 more |
| 12 | Mandragora | Seedkin | Rampant | Middle La Noscea | tiny mandragora (5–8), mandragora (13) |
| 13 | Geshunpest | Ashkin | Eldritch | Central Shroud | geshunpest (14) |
| 14 | Puk | Scalekin | Rampant | Middle La Noscea | puk hatchling (4–15), prison pteroc (24), pteroc (30) |
| 15 | Crab | Wavekin | Durant | Western Thanalan | thickshell (13), fossilshell (15), stoneshell (21) |
| 16 | Mantis | Vilekin | Durant | Western La Noscea | killer mantis (16), preying mantis (40) |
| 17 | Slime | Ashkin | Eldritch | Copperbell Mines | Ichorous Ire (17), Sewer Syrup (50) |
| 18 | Dullahan | Soulkin | Durant | Halatali | dullahan (47–48) |
| 19 | Bat | Cloudkin | Volant | Lower La Noscea | cave bat (7), sun bat (10–14), black bat (15–24) and 4 more |
| 20 | Flying Trap | Seedkin | Volant | Central Shroud | roseling (10), roselet (10–13), Mun-Tuy sapling (24) |
| 21 | Ziz | Scalekin | Durant | Western La Noscea | Rothlyt pelican (16), ziz gorlin (20), axe beak (25–26) and 3 more |
| 22 | Sabotender | Seedkin | Rampant | Western Thanalan | cactuar (3–4), cochineal cactuar (11), sabotender (25–27) and 1 more |
| 23 | Golem | Soulkin | Eldritch | Southern Thanalan | clay golem (28), pumice golem (28), sandstone golem (29) and 3 more |
| 24 | Apkallu | Cloudkin | Durant | Eastern La Noscea | apkallu (30), Bloody Mary (50) |
| 25 | Adamantoise | Scalekin | Eldritch | Central Thanalan | giant tortoise (12–17), adamantoise (31–33), bronze tortoise (43) and 1 more |
| 26 | Buffalo | Beastkin | Rampant | Middle La Noscea | wounded aurochs (8), large buffalo (31) |
| 27 | Uragnite | Wavekin | Durant | Western Thanalan | scaphite (14), living fossil (17), uragnite (30–33) |
| 28 | Worm | Vilekin | Eldritch | Southern Thanalan | sandworm (31–32) |
| 29 | Spriggan | Soulkin | Rampant | Central Thanalan | spriggan graverobber (7), spriggan copper copper (17), spriggan copper carrier (17) and 1 more |
| 30 | Goobbue | Beastkin | Rampant | Lower La Noscea | mossless goobbue (12–17), goobbue (33), mildewed goobbue (34) and 1 more |
| 31 | Gigantoad | Wavekin | Eldritch | Lower La Noscea | rivertoad (4), lumber toad (6–13), sandtoad (9) and 7 more |
| 32 | Colibri | Cloudkin | Volant | Eastern La Noscea | painted colibri (32), colibri (33), Myradrosh (50) |
| 33 | Coeurl | Beastkin | Eldritch | Outer La Noscea | Chopper (15), master coeurl (24), deep jungle coeurl (32) and 3 more |
| 34 | Raptor | Scalekin | Durant | Central Shroud | young anole (8), plainstrider (8–11), anole (9) and 3 more |
| 35 | Drake | Scalekin | Rampant | Southern Thanalan | ashdrake (32), sundrake (32), inferno drake (32) and 1 more |
| 36 | Treant | Seedkin | Eldritch | Central Shroud | treant sapling (12–17), diseased treant (21), treant (36–39) and 3 more |
| 37 | Antling | Vilekin | Rampant | Cutter's Cry | — |
| 38 | Chimera | Beastkin | Rampant | Cutter's Cry | — |
| 39 | Morbol | Seedkin | Rampant | Central Shroud | stroper (31–34), halitostroper (31), morbol (43–44) |
| 40 | Ghost | Ashkin | Volant | Middle La Noscea | bogy (7), errant soul (17), bloated bogy (20) and 1 more |
| 41 | Salamander | Wavekin | Durant | Central Shroud | black eft (6), eft (10), bark eft (23) and 6 more |
| 42 | Cobra | Scalekin | Durant | Mor Dhona | lake cobra (45) |
| 43 | Hydra | Scalekin | Durant | A Relic Reborn: the Hydra | — |
| 44 | Damselfly | Vilekin | Volant | The Lost City of Amdapor | Monarch Ogrefly (50) |
| 45 | Rotting Goobbue | Ashkin | Eldritch | The Lost City of Amdapor | — |
| 46 | Zu | Cloudkin | Volant | Pharos Sirius | — |
| 47 | Ice Golem | Soulkin | Durant | Snowcloak | ice soldier (50), Wandil (50) |
| 48 | Karlabos | Wavekin | Durant | Sastasha (Hard) | — |
| 49 | Rafflesia | Seedkin | Eldritch | The Second Coil of Bahamut - Turn 1 | — |
| 50 | Behemoth | Beastkin | Eldritch | The Labyrinth of the Ancients | — |

## Capturing

* **Gauge** (44882) says how likely it is, in a log line on the target (ActorControlSelf 528): 11217 no pact with it, 11443 above
  your level, 11425 already befriended, and 11218 to 11222 from the least likely to the surest. It doesn't anger what it looks at.
* **Capture** (44880): 100 potency, never the last point of its target's health; 0.6 s later Interest Captured (4626) on it and
  Capturing Interest (4624) on its user, 120 s each. What's decided is decided by the target's health as Capture was used.
* As the enemy falls, the pact is forged or not, with the kill's credit (a familiar's kill is its master's). If it is: EXP
  (220 at level 3, a fifth of the level's, no bonus on it), then ActorControl 1547 `[the enemy, the Pet row, the XBMPet row]`,
  and the client asks for its list. If it isn't, retail said nothing at all.

**The odds are a guess.** The game only says that they're better the lower the target's health and the further below your level it
is, and never above it; nobody has published numbers. The server takes what's gone of its health, plus 5 % for each level below you,
never less than 5 %; and Gauge's five answers are a fifth of the scale each (the one that can be checked: a cactuar of Bob's level at
34 % of its health was the fourth of the five.)

## Battlehorns

The Master's Bestiary assigns them (client trigger 2420 with three XBMPet rows); the server answers with ActorControlSelf 1545 and
the horns as they are. Every character gets one at login, with zeros for none; the list of beasts isn't sent then, the client asks
for it as the bestiary opens. Only beasts you have, one horn each, and horns 2 and 3 from levels 10 and 20. They're kept in `unlock.battlehorns`. Giving the horn of the familiar that's
out to another beast sends it away.

A horn's cast is 1 s; whoever is out goes, and its beast comes: SetPetParameters, SetupPet, the gauge with the horn, its spawn
(BNpcBase 18915 and its number, BNpcName 14406 and it, its master's level, 92 % of their HP), and Appear 0.8 s after. From 18 it
brings One with Nature; from 30 and 34 it makes Tempered Release and Borrow ready again.

It goes by "Away" (pet action 1), Parting Blow, Final Sting, another horn, its master's fall or another class. In battle its horn's
recast (90 s) begins then; out of battle it doesn't. It comes along to another zone. Its size is the client's own setting and never
reaches the server.

## Fighting

* It hits with its master's stats: its scripts' potencies go through the same formula, with criticals, variance and statuses
  (`plays_as_player`.) Its auto-attack does what 160 would (the capture's.)
* It swings in the instant its master strikes, again 1.38 s later, then every 3.05 s; from 8 each swing gives 12 Familiar TP.
* Enemies can turn on it, and it can fall; out of battle its health comes back.
* **Trick** (47093) spends the Familiar TP (100 to 250) on its beast's instinctual skill; **Tempered Release** (44890, 47092) spends
  One with Nature on its other one; **Parting Blow** has it leave with Aetheric Burst. It obeys 0.2 s after it's told.
* **Borrow** (44895) gives its kin's kinship, which decides what Beast Mode is: 4644 to 4651 while it's out, then 4602 to 4609 for
  90 s. One at a time.

## The Inner Compass

The four axes and the beasts' Tricks each have an affinity: Volant, Rampant, Durant, Eldritch, clockwise. One leaves its heart for
7 s; the next within that makes a combo:

* the next one clockwise, an **intentional** one, which leaves Sunstrider (from Volant and Durant) or Moonstalker (from Rampant and
  Eldritch) for 7 s;
* any other pair an **instinctual** one, of the affinity that completed it;
* Sunstrider and Moonstalker, one on the other, **Universality**.

Wavering Heart lasts 2.22 s, during which nothing pairs, and the combo's own action (44910 to 44916) lands at its end: the completing
skill's potency × 1.2, 1.5 or 2 for the kind, and half as much again for each combo in a row, up to three times. It's unique damage
and neither critical nor direct. A combo completed by the player gives a Mastered Instinct from 28, by the familiar a Natural
Instinct from 40, up to three, for Rally and Rallying Cheer.

## The gauge

ActorGauge for ClassJob 43, FFXIVClientStructs' offsets less 7: TP 0x08, Familiar TP 0x09, what the last Trick spent 0x0A, the horn out
0x0B (retail's 1 at that byte), the compass' state 0x0C (7 while the heart wavers), the affinity 0x0D, combos in a row 0x0E, the
kinship 0x0F (kin in the high four bits, horn in the low), the instincts 0x10 (Natural, then Mastered, two bits each.)

## For scripts

Reusable by anything: `effects:party_effect(status, seconds, strength)`, `party_cleanse()`, `on_enemies()` (an area that hurts no
one but is for enemies), `more_on(status, damage)`, `strips(gauge, amount)`, `on_cleanse(gauge, amount, percent)`,
`master_absorbs(percent)`, `doom(percent)`, `hp_to_a_digit(percent)`, `throws(yalms)` (less than nothing draws in),
`unknown_effect(62, value, 0x80)`; `player:target_has(status)`, `player.target_health`, `player.target_casting`.

Tests: `familiar::tests` (the capture's Gauge answers, HP, spawn and swings; the whole way through the pipeline), `instinct::tests`,
`every_action_s_script_runs_on_the_server`. What's guessed or missing: [Known Issues](known-issues.md#beastmaster-2026-12-29).

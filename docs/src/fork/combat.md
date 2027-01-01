# Combat and NPCs

What the fork changed about fighting: how damage is worked out, how enemies behave, what they give when they die, and
the White Mage kit. Numbers come from retail recordings (Kawari Bestiary, then Kawari Recorder) unless a line says
otherwise.

## Player stats and damage

**Stats** (`zone_connection/stats.rs`, `use_retail_formula`): a player's main stats start from the level's **main
modifier** (`level_main`, Sapphire's table, levels 1–10 checked against retail) instead of ParamGrow `BaseSpeed`.
Determination starts there too; Critical Hit and Direct Hit at `BaseSpeed`, as retail shows. Before this a level 7
Conjurer had 81 Mind (retail 35–38) and killed everything in one or two hits.

**Max HP** (`retail_max_hp`): `floor(base[level] × job HP modifier / 100) + floor(per_vit[level, tank] × (Vitality −
level main))`, the shape Akh Morning describes, with retail 7.x's numbers fitted from Bob's Chronofoil captures:

* his own PlayerStats (exact Vitality and HP: levels 1–22, 30–37, 50, 54, 60, 67, 70, 76, 80, 86–90 on Conjurer,
  White Mage, Samurai, Reaper, Gunbreaker, Paladin, Dark Knight, Black Mage, Pictomancer, Viper);
* level-synced party members (sync 50 and 80, 82 players): synced gear is capped, so a player's Vitality is the naked
  value (level main × the job's Vitality % + race) plus every slot's cap (ItemLevel[sync].Vitality × slot share ×
  MeldParam: 90 % for caster/healer gear, 100 % for the rest; [Level Sync](level-sync.md)). Their zone-in max HP
  (before the party bonus arrives, about 3 s later) matched to the point; the rest had food or were barely above the
  sync. All 112 of Bob's own points but the transition oddities match within 1 HP.

| Level | 1 | 10 | 18 | 22 | 30 | 36 | 50 | 54 | 60 | 70 | 76 | 80 | 86 | 90 | 100 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | 86 | 167 | 279 | 371 | 537 | 747 | 1400 | 1440 | 1500 | 1700 | 1880 | 2000 | 2600 | 3000 | 4000* |
| per Vitality | 5.6 | 5.6 | 5.6 | 5.6 | 8.0 | 9.0 | 11.2 | 11.9 | | 14.0 | | 18.8 | 22.1 | 24.3 | |
| tanks | | | | | | | 15.5 | | 17.5 | | 23.5 | 26.6 | | | |

(* extrapolated: +100 a level as from 80 to 90.) The base rises +9 a level to 10, +14 to 20, then faster; levels
between measured ones are interpolated. Tanks' per-Vitality outside 50–80 is the non-tank value × 15.5/11.2 (below)
or × 26.6/18.8 (above). Tanks are ClassJob Role 1. Checked by `retail_max_hp_matches_captures`. ParamGrow's
HpModifier and Sapphire's 5.x level table don't give these numbers.

**Regeneration** (`server/mod.rs`, every `PLAYER_REGEN_INTERVAL`, 3 s, as retail's tick): MP **200 a tick in combat**
plus Piety's bonus (`floor(150 × (Piety − the level's main stat) / level divisor)`: exact for all 17 of Bob's retail
points, e.g. 46 Piety at 14 → 203, 440 synced to 50 → 304, 1247 at 80 → 304; it used ParamGrow's BaseSpeed instead of
the main stat, 43 too little at 50), **600 out of combat**; HP **floor(max / 100) in combat** and **floor(max / 10)
out of it** (45 groups from level 6 to 90 exact). Retail keeps going while casting and ticks each actor on its own 3 s
phase (Kawari: one timer per instance). UpdateHpMpTp's third field is the max MP (10000 for players). Enemies out of
combat (and going home after giving up a chase) regain 10 % of their max HP a tick (149 retail samples). Measured in Bob's Chronofoil captures (2026-10-14/16): a conjurer casting
Stone (200 MP) every 2.5 s went +3 or −197 a tick, so barely drained at all. Kawari regenerated nothing in combat (and
everything every 500 ms out of it), so casters ran dry mid-fight and couldn't cast until it ended (2026-10-17 bundle).

**Damage and healing** use retail's formula, fitted to Bob's Chronofoil captures (since 2026-11-10;
`zone_connection/stats.rs`, `retail_damage`):

```text
damage = floor(floor(potency × f(AP) × f(DET) / 100 / 1000) × f(WD) / 100)

f(AP)  = floor(c × (attack power − level_main) / level_main) + 100        (hundredths)
f(DET) = floor(140 × (determination − level_main) / level_div) + 1000      (thousandths)
f(WD)  = floor(level_main × class modifier for the stat / 1000) + weapon damage (physical or magic)
auto-attacks: f(WD) × weapon delay / 3 s, potency 90
c: damage 75 up to level 50, 165 at 80, 195 at 90, 237 at 100 (tanks 115, 156, 190 there); healing 75 up to 50,
   145.8 at 90; straight lines between (ATTACK_POWER_ANCHORS, TANK_ATTACK_POWER_ANCHORS, HEALING_POTENCY_ANCHORS)
```

`level_div` is ParamGrow's `LevelModifier`. Attack power is Strength, or Dexterity for Dexterity classes; magic attack
is Intelligence, or **Mind for healers**; healing potency is Mind. Traits are applied by the scripts (`whmPotency`,
`classPotency`); variance, criticals and statuses afterwards (below).

How it was found (`questkit chronofoil <captures> --hits hits.jsonl.gz`, [questkit](questkit.md)): 124 captures
(June to November 2026, Bob's characters and Connor's) gave about 24,000 of the players' own hits and heals with
their class, level, PlayerStats, main hand and the target's level. The weapon's damage isn't in a capture (only its
item ID), so each weapon's was fitted along with the rest: a weapon used over several levels pins it (40 of them,
level 1 to 45). Non-critical hits only, single targets at or below the player's level, and heals (no enemy in them):

* **Up to level 50, c is 75 over the level's main stat**, for damage and healing alike and for tanks too: Conjurer and
  White Mage Stone, Stone II, Cure, Medica and Cure II at 6-44 (8 weapons), Arcanist Ruin and Physick at 8-45 (8),
  Gladiator and Paladin Fast Blade and auto-attacks at 1-44 (10) fit within 1-2 % (heals 0.5 %, the Arcanist's 1 %).
  Sapphire's 125 over `level_div`, Kawari's before, fitted worse each time (heals 0.70 % to 0.58 %, the Arcanist 1.24 %
  to 1.03 %). The two differ by a few percent up to 50 (at level 10 125/78 against 75/35 of a point: 5 % less
  damage), but past it Sapphire's grows with `level_div` (1300 at 80, 1900 at 90) and fell far behind: a level 80
  White Mage's Glare with 1557 and 1933 Mind did 3533.5 and 4507.1 (1.2755 times; Sapphire's f(AP) 1.166, this one
  1.265), and a level 86-88 White Mage's Glare III 4700-4900 where Sapphire's gave about a third of it.
* **Past 50 healing grows more slowly than damage:** at 87 Cure II healed 2.0225 times what Glare III did with the
  same 1928 Mind (capture 281f92fb), which the anchors give (2.020); one f(AP) for both gave the potencies' 2.58.
  The anchors at 80, 90 and 100 are the community's (Allagan Studies); level 80's Glare and 87's heals agree with them,
  levels 51-79 and the tanks past 50 weren't recorded (interpolated).
* **Determination** 140 over `level_div` (retail's; 130 fitted as well), with the level divisor table checked against
  the MP ticks (Piety, below).
* **Potencies** that fit: Stone 140, Stone II 190, Cure 450, Medica 300, Cure II 700 (800 at 85), Physick 400, Fast
  Blade 150. Ruin 220 fitted a little better than the script's 240, but the Arcanist's Intelligence modifier trades
  off against it, so it's left as it is.
* **Variance** ±5 % on damage, about ±3.5 % on heals (Cure at 17: 104-111 around 107.3).
* **Quest battles' role statuses:** the same characters hit 1.25-1.31 times as hard in quest battles as elsewhere (tanks
  and healers), and healed the same: retail gives each player a status for their role as the battle begins (with
  scene 60000, in StatusEffectList alone, from no one, with no end): tanks 1264, healers 1041, the Arcanist 1265 (its
  damage unchanged; a quest's solo duty that is an InstanceContent has them too, since 2026-11-29:
  `quest-battles.md`, The Ultimate Weapon's last battle). Kawari gives them (`director::QUEST_BATTLE_ROLE_STATUSES`) and 1264 and 1041 add 30 % to damage
  (`modifiers::DAMAGE_DEALT`). In The Eyes of Gods and Men's battle a level 40 White Mage's Stone II did 208-224 to
  the enemy conjurers, 1.29 times the formula's; Kawari's player did 130-150 without it (Bob's bundle
  20261110-081839).
* **Enemies above the player** took less: about 0.89-0.90 of it at one to three levels above, 0.86 at four or five,
  0.81 at six or seven (open world, a few hundred hits). Kawari does the same since 2026-11-12
  (`modifiers::level_gap_multiplier`: 0.895, 0.86, 0.81, the last kept further up, which wasn't recorded).

**Gear** (`GameData::equipped_item_stats`): an item gives its BaseParam values, defense and magic defense, plus its HQ
bonuses (`BaseParamValueSpecial`, item flag 1) when it's HQ. An HQ weapon's bonuses to Physical Damage (12) and Magic Damage (13) aren't
attributes: they add to its weapon damage in f(WD) (`GameData::weapon_damage`, since 2026-11-12; before, an HQ
weapon hit and healed as its NQ), and under sync the weapon's damage is capped at the sync item level's ([Level
Sync](level-sync.md)). Bots and Duty Support members get f(WD) from the main hand of the gear they're given
(`party_bot::bot_parameters`); the Duty Support members were given none until 2026-11-12, so their spells and heals
without a recorded amount had only the level's share of f(WD) ([Party NPCs](party-npcs.md)). Checked against retail PlayerStats (Bob's captures, a
White Mage at 86 in HQ gear): Vitality 1757 = 370 naked + 1261 + 126 HQ, Mind 1885 = 424 + 1330 + 131, defense 1413 =
1267 + 146, every value to the point. **Materia** count since 2026-11-12 (`GameData::materia_bonuses`): each its
Materia.Value at its grade, all of one attribute on an item together up to the item's cap at its own item level
(`round(ItemLevel[item level] × slot percent × MeldParam / 100000)` less what it has), none on an item synced down.
Retail counted them: a level 27 Arcanist's earring with a Critical Hit, a Determination and a Direct Hit materia worth
1 each (Bob's capture cc62ad94) had PlayerStats 164, 97 and 162, the level's 155, 85 and 155 plus the gear's 8, 11 and
6 plus 1 each. (The newer materia rows, 438-483, are the small ones Bob's accessories had.)

**The party bonus** (since 2026-11-12, `stats::party_bonus_percent`, `ZoneConnection::set_party_bonus`): in a party of
two or more, 1 % per party bonus group among the members the party list shows (ClassJob.PartyBonus: tanks, healers,
melee, physical ranged with the Rogue's line, casters) on Strength, Dexterity, Vitality, Intelligence and Mind, rounded
down; Piety and the substats unchanged; sent again (PlayerStats) with each party list, as retail. From about 1,250 of
retail's PlayerStats with a party in Bob's captures: a White Mage's Mind 1891 and Vitality 1762 were 1928 and 1797 with
two groups and 1947 and 1814 with three, 5 groups gave 5 % (with a Ninja: the Rogue's line counts as physical ranged,
as the sheet has it), two tanks 1 %, alone none, in the open world too. Bots don't get it.

**Food** (since 2026-11-12, `GameData::food_bonuses`, `BaseParameters::add_food`): while Well Fed (status 48, its param
the ItemFood row, plus 10000 for HQ food as retail's 10427), each of the row's bonuses: a percentage of the stat with
gear, rounded down, up to its maximum (the HQ columns for HQ food), or a flat amount; the server tells the connection
Well Fed's param with each status list (`FromServer::WellFed`) and the stats follow. The game data's numbers: the only
meal in the captures came with a change of class, so the bonus itself isn't checked; it's applied before the party
bonus (which comes first on retail isn't known; they only meet on Vitality). HQ items are used as the client asks for
them, the ID plus 1,000,000 (`action::item_and_hq`; before, they were ignored).

PlayerStats' `base_*` values are the **naked** stats at
the real level (retail: a level 6 Conjurer with 34 Mind sends 27; synced to 31, the unsynced naked 430), so the
character window shows the gear's bonus; `delay` is the weapon's (2400 for a Maple Wand). Under level sync items are
capped, see [Level Sync](level-sync.md).

### Damage past 65535 (`core/src/ipc/zone/server/action_effect.rs`)

A Damage effect's amount is a u16; past that, retail puts the amount's high byte in the byte two before it and sets
0x40 in the byte before it (`damage_fields`, `damage_amount`, `DAMAGE_PAST_U16`): 9999999, The Ultimate Weapon's last
battle's helper's 29565 on the player, went out as `03 00 00 00 98 40 7F 96` (Bob's Chronofoil capture 9ba7d981).
`effects:damage(type, amount)` takes any amount up to 0xFFFFFF since 2026-11-28 (a u16 before: 9999999 was a Lua
error, so that 29565 and the Porta Decumana's 29024 did nothing). Such an amount is what the script gives: it isn't
rolled (no miss, parry, critical hit or variance), scaled for a bot, or lessened by what the one hit has up, and what
it takes off is all of it.

### An NPC's action closes with its own number (`action::closes_with_its_number`)

Every action of an enemy or a battle's ally that named a target on retail ended that target's effects with
`1B 00 00 00 00 80` and the action's ID (an ExecuteCombo for itself): 114 of 114, 88 of 88 and 83 of 83 in Bob's three
runs of The Ultimate Weapon's last battle, 254 of 255 in the Porta Decumana, the bosses' auto-attacks among them, and
each target of an area (28 of 30). Since 2026-11-28 the server adds it as the packet is put together, for any NPC
that isn't a party bot, a Duty Support member, a pet or a chocobo (theirs don't have it); a script's own
`execute_combo` is that one, not a second. Before, only the scripts that asked had it.

`effects:for_the_fallen()`: the action's effects land on someone at 0 HP, where anything but a raise's offer is
otherwise dropped (The Ultimate Weapon's last battle's ally's 29344, which gives the fallen player status 3123).

`effects:spare_bearers(given, borne)`: the action doesn't give status `given` to a target bearing `borne` (that
battle's boss's 29340 and 29341 gave 3122 before the ally's 3123 was on the player, never after: 3 of 3 and 0 of 4 in
each run).

### Maximum HP from a status (`modifiers::MAX_HP`, `effect::refresh_max_hp`)

A status in `MAX_HP` multiplies its bearer's maximum HP (3123, The Ultimate Weapon's last battle's ally's: 2.0). When
a player's status list changes and the multiplier with it, their connection is told (`FromServer::EchoMultiplier`,
with the duty's Echo, which raises it the same way) and sends their stats again; `Instance::max_hp_given` holds what
each was last told. Their HP isn't filled.

**Effect kinds 50 and 73** (`TargetEffectKind::Unknown50`, `Unknown73`; `effects:unknown_effect(kind, value,
sixth_byte)`): sent as retail sent them in that battle (`32 00 00 00 00 00 01 00` in the ally's 29344,
`49 00 00 00 00 80 06 00` in the boss's 29754); what they do isn't known. `effects:gain_effect` takes the effect's
first two bytes as a fourth and fifth argument (150 and 100 there).

### Damage and healing modifiers (`server/modifiers.rs`)

Applied after an action's script returns, by the server, so scripts only give the base amount and the statuses:

* **Player actions:** ±5 % variance (`PLAYER_VARIANCE`); a critical hit with the chance and multiplier from Critical
  Hit (`⌊200 × (CRIT − sub) / div + 50⌋ / 1000`, `⌊200 × (CRIT − sub) / div + 1400⌋ / 1000`: 5 % for ×1.4 at base),
  flag `0x20` on the damage effect (heals: `0x20` in their second byte); a direct hit from Direct Hit Rate
  (`⌊550 × (DH − sub) / div⌋ / 1000`, ×1.25, flag `0x40`). Retail (Bob's captures): ±5 % (Stone at 7: 19–22), crits 4 %
  at Conjurer 1–17 and 12 % at White Mage 80–88 for about ×1.35–1.5, direct hits almost never early on.
* **Statuses** by ID (the game's tooltip numbers): damage dealt Fight or Flight 76 +25 %, Raging Strikes 125 +15 %,
  Lance Charge 1864, Power Surge 2720, Surging Tempest 2677 +10 %; on an enemy Feint 1195 (−10 % physical, −5 % magic),
  Addle 1203 (the reverse), Reprisal 1193 −10 %; damage taken Rampart 1191 −20 %, Sentinel 74 −30 %, Sheltron 728
  −15 %, Vengeance 89 −30 %, Temperance 1872 −10 %, Trick Attack 3254 +10 %; Hallowed Ground 82 turns hits into
  "Invulnerable", Holmgang 409 keeps HP at 1 or more; healing received Mantra 102 +10 %, Thrill of Battle 87 +20 %,
  Rampart +15 %.
* **Tank Mastery:** Gladiators, Marauders and their jobs (and DRK/GNB) take 20 % less from enemies.
* **Vulnerability Up** (status 1789; since 2026-12-04, `modifiers::VULNERABILITY_UP`, `action::status_as_taken`): given
  again it's **one more**, and each is **a fifth more damage taken** from enemies. Thornmarch (Hard), Bob's Chronofoil
  capture a6893e03: the effect's parameter and the status's were the new count (1, 2, 3, each for 60 s again), the
  effect's first byte 20, and a Samurai with one took 1.20 times what the rest of the party did from the next two
  hits on everyone (1453 for their 1209, 1389 for their 1109; 1.00 and 1.04 times theirs without it). The captures'
  fact table (`facts/statuses.json` in the diagnostics repository) has it counted the same way from 48 other
  actions, up to 6. Until then every script's `gain_effect(1789, 1, …)` left one however many came, and it changed
  nothing. The count adds (1.2, 1.4, 1.6: whether retail's multiply isn't known), to 16 here (retail's most isn't
  known). An action's script gives one (`effects:gain_effect(1789, 1, 60.0, 20)`, the 20 retail's first byte) and
  the server counts. Only on someone an enemy hits (a player, a party bot): an enemy with it takes what it did.
  Since 2026-12-24 such statuses are a table (`modifiers::COUNTED`: the status, its most, and how much more each has its bearer take
  or deal), with 202 (20 % taken, to 8) and 443 (Damage Up, 3 % dealt, to 16) of the Akh Afah Amphitheatre (Hard) in it,
  and it counts on **everyone an area catches** (`action::count_up`): until then only on an action's own target, so
  whoever a helper's circle caught twice had one.
  Test `vulnerability_up_counts_up_and_each_is_a_fifth_more`.
* **Defense** (since 2026-11-12, `modifiers::defence_multiplier`): a hit loses `floor(15 × defense / level divisor)` %,
  physical hits by Defense, magic and breath by Magic Defense, unique ones by neither. Fitted to Bob's Chronofoil
  captures (10,600 enemy hits on his characters; 149 pairs of the same enemy's auto-attack on characters with different
  defense, 52 of other actions, levels 1-50): 15 with Tank Mastery's 0.8 is within the noise of the best fit (18.5,
  0.86), and spells fit Magic Defense better in 6 of 7 clear pairs. The amounts Kawari scales enemy hits to were
  recorded on Bob's casters and healers, whose gear took a median 8 % of physical and 15 % of magic damage at nearly
  every level, so a player's mitigation counts against that (`RECORDED_PHYSICAL_MITIGATION`, `_MAGIC_`): geared like
  them, retail's damage; less defense, more. Before, gear changed nothing, and tanks had a flat 0.83 for their armour
  (`TANK_ARMOUR`, from the Stone Vigil, where his Paladin at 42 took a median 0.67 of what his Arcanist at 41 did from
  the same actions; the formula gives 0.68 from their defense, about 400 against 160, with Tank Mastery).
* **Tenacity** (since 2026-11-12, the community's formula, Allagan Studies): above the level's base it adds
  `floor(100 × (TNC − base) / div)` thousandths to damage and healing dealt (`BaseParameters::tenacity_factor`) and takes
  as much off hits taken. Bob's tanks below 50 had 20-30 over the base, under 1 %, inside the formula fit's 1-2 %, so
  the captures can't check it.
* **Damage and healing over time** (since 2026-11-12, `modifiers::scale_periodic_by_speed`): × `(1000 + floor(130 ×
  (speed − base) / div)) / 1000`, Spell Speed for spells and Skill Speed for the rest, the community's formula (the
  same 130 as cast times); Bob's characters below 50 had speed at or near the base, so it isn't checked either.
* **Enemy hits on players** keep their own variance and criticals (`roll_npc_hit`), then get the enemy's debuffs and the
  player's defences above.
* **Crowd control:** Stun (2) and Sleep (3) stop an enemy completely, Bind (13) keeps it in place; Sleep ends when it's
  hit (`npc_behavior`, `action.rs`). Petrification (1) stops an NPC too (since 2026-11-06: quest battle 61's Stone
  Gaze, 9 s; retail's petrified allies did nothing for it seven times in ten), as does the Navel's Granite Gaol (292).
  A **player** with one of these is held as retail held them (since 2026-11-09, `server/mod.rs`): the conditions
  SufferingStatusAffliction and SufferingStatusAffliction2, which stop the client moving and acting, and
  untargetable (ActorControl 54), until it goes ([Dungeons](dungeons.md#the-navel), the gaols). The Porta Decumana's
  gaol (3249) is one too (since 2026-11-28), and a **party NPC** with one is untargetable the same way: ActorControl 54
  as it comes and goes, and enemies, the party's bots and area actions leave it be while it holds them
  (`Instance::incapacitated_party`, `npc_behavior::cannot_be_targeted`; retail's three Duty Support members gaoled with
  the player, every run).
* **A player who dies mid-cast** stops casting (since 2026-11-10): the Casting condition goes off as they die, and no
  CancelCast is sent, as retail (four deaths 0.4-0.8 s into Cure and Stone casts in Bob's Chronofoil captures: the
  Condition sent at the death had InCombat and the duty's two, no Casting; no ActorControl 15 followed). Kawari
  dropped the dead player's tasks, the cast's among them, and that task was what took Casting off, so it stayed set
  and the client refused every action afterwards (Bob's bundle 20261110-141944: "it all sees me as casting", after a
  wipe 1.5 s into a Cure II). `actor.rs`'s `kill_actor`; test `a_player_who_dies_mid_cast_stops_casting`.
* **Interrupts** (Head Graze, Interject) cancel only the target's cast and send ActorControl 15 (CancelCast) to everyone
  nearby; they used to delete every queued task of the target, so its statuses never wore off.

**Damage Up (290) goes by its parameter** (2026-12-30, `modifiers::damage_up`): four times with 44, what Castrum Meridianum's
first boss's soldiers give themselves with 28777 (their swings on Duty Support's members 30 without, 120 and 124 with: five
runs, 13 hits), 1.3 times with 0, Garuda's from her sister's red tether (1141 and 1053 before, 1500 and 1376 with; three
hits). A parameter not seen is worth nothing.

### Combos, animation lock, and actions without a script

* **Combos** (Bob's Chronofoil captures, 3,295 combo steps): only actions in a combo change it, those with an
  ActionCombo or that are another action's ActionCombo (`takes_part_in_combos`). Other spells and weaponskills in
  between don't break it (263 steps after Burst Strike, Inner Beast, Bloodspiller... kept full potency), and neither
  do abilities, items or mounts; a step of the same chain or another chain's starter does. The window is 30 s. Every
  player spell and weaponskill gets the ExecuteCombo effect (kind 27, value the action, param 128) with 1 when it continued a combo and 0
  otherwise, and abilities and auto-attacks none (Fight or Flight 0 of 20, Low Blow 0 of 12, Sprint 0 of 43: sent on Fight or Flight
  it made the client drop the Fast Blade → Riot Blade combo, 2026-10-20); a combo step used out of its combo gets none. (Kawari only broke combos on other spells/weaponskills'
  ActionCategory before, and put a running counter in the effect.)
* **Animation lock** (ActionEffect): 0.1 after a spell with a cast, after auto-attacks and after mounting, 2.1 after
  Teleport and Return, 0.6 otherwise; and retail's own for some actions (`SPECIAL_ANIMATION_LOCKS`: 0.35, 0.5, 0.7,
  0.77, 0.8 or 1.5 s, e.g. Jump 0.8), every use the same in Bob's captures. Retail's items: medicines 1.1, food 2.1,
  items 4745–4751 3.1 (Kawari: 0.6).
* **Each hit's result:** after an ActionEffect, the target sends its result as the hit lands: EffectResultBasic
  (opcode 235 on 7.57, 24 bytes: count 1, the ActionEffect's global sequence, the target, its HP, 8 zero bytes), or
  EffectResult when it gained statuses, both under **the ActionEffect's own global sequence**. Retail (Bob's
  Chronofoil capture of 2026-10-21): 6,603 of 6,838 results share their effect's sequence, sent 0.5 s after it (3,677
  of 6,180; 0.8–1.1 s for most others), and for a player's cast about 0.57 s after its bar ends (Ruin: 1.07 s after its
  early effect). The client holds an action's damage until its result comes: Kawari sent none for plain damage and
  gave EffectResults the next sequence, so each spell's damage only showed when the next spell's effect arrived (Bob,
  2026-10-21). Kawari now sends EffectResultBasic 0.5 s after the effect (`server/action.rs`, a queued `EffectResultLands`) to each target the effect showed on, unless it got an EffectResult. Its HP is the target's as the result goes out, not as the action went off: with several attackers, a result landing after other hits put back what they had taken and the next took it off again, the enemy's bar losing, gaining and losing health (169 times in one of Bob's Copperbell Mines runs, 2026-10-25).
* **Casts land as the bar ends:** on retail a player's ActionEffect comes half a second before its bar ends (0.50–0.54 s
  for 4,165 of 4,805 casts of 1.1–7.7 s, Teleport too; mounts and items at the end), but the target's side (FirstAttack,
  aggro, its health in EffectResultBasic, death) comes 1.07 s after that effect, about 0.57 s after the bar (Bob's
  Chronofoil capture of 2026-10-21, Ruin), and the target's UpdateHpMpTp isn't sent. Kawari applies an action's
  effects (health, death, EXP) the moment it sends them, so from 2026-10-18 to 2026-10-21 its casts landing early took
  the target's health and killed it before the bar had ended (Bob's 2026-10-21 bundle); they land when the bar ends
  again, the result 0.5 s later, and moving in the last half second doesn't interrupt them (slidecasting,
  `SLIDECAST_WINDOW_MS`). Summoning a mount isn't interrupted by moving at all ([Chocobo](chocobo.md#riding)).
* **Recast** (ActorControlSelf 17, `SetCooldownTimerMax`: CooldownGroup − 1, the action, the recast in 10 ms units)
  is sent with every action a player uses, as retail does with the cast bar or the effect. It's worked out as the
  client does (`client_rules.rs`, ported from ActionManager.GetAdjustedRecastTime and GetMaxCharges of the 2026.10.16
  client, unchanged in the 2026-10-20 build):
  * Recast100ms × 100, plus the learnt traits' Value × 100 (Enhanced Swiftcast's −20 s from its level; 19 actions);
  * for a spell or weaponskill with at most one charge at the player's level, sped up like a cast time
    (`1000 − floor(130 × (speed − BaseSpeed) / LevelModifier)` per mille, then haste), never under 1.5 s;
  * otherwise × the action's charges at the highest level: the timer (RecastDetail.Total) is the whole charge gauge,
    which the client's GetRecastTimeForGroup cuts down while the extra charges aren't learnt. Charges are 1 when the
    row's MaxCharges is 0, else the Value of the first learnt trait of the action's chain (Essential Dignity: Enhanced
    Essential Dignity II, then I), else MaxCharges (38 actions have a chain).

  A trait is learnt when its ClassJobCategory has the class, its Level is set and reached, and its Quest (none has one)
  is done. The action → trait tables are compiled into the client's code, not in a sheet:
  `python3 tools/clientlogic/clientlogic.py <ffxiv_dx11.exe> --rust` reads them (finding the two functions by
  signature and following their compare chains), for re-checking after a game update.
  Checked against retail: 5,394 of 6,043 GCDs exact (the misses: one synced Spell Speed where retail is 1 lower, and
  an action sending the 2.5 s group timer); a white mage synced to 80 (real 86) got 60 s for Divine Benison and 120 s
  for Tetragrammaton (twice the recast, though their second-charge traits are level 88 and 98), 60 s for Swiftcast
  (its −20 s trait is level 94) and the plain recast for the rest (Chronofoil capture 0.1). Before 2026-10-25 Kawari
  sent Recast100ms × the row's MaxCharges (30 s for Divine Benison) and didn't apply traits.
* **Refused actions** (ActorControlSelf **700**, `ActionRejected`: the LogMessage, the request's action type, the
  action, and a fourth value): the client prints the message and drops the request. In Bob's Chronofoil captures (42
  sessions, 2026-06 to 2026-10) retail refused 18 requests: 563 "Invalid target." nine times, eight of them for a
  target killed 0–0.2 s before the request arrived (the ninth had gone); 579 "Cannot execute at this time." twice
  (once the caster had just died, once something else changed their Condition); 582 "Not yet ready." three times
  for a Glare III sent during the previous GCD's cast, with the recast group's elapsed time in hundredths of a second
  as the fourth value (120, 151, 191); 1952 four times for an item used where it can't be. Kawari answers the first
  two cases the same way (`rejection`, since 2026-10-25): a player's action while dead (579), and one aimed at a
  character with no health left, unless the action may be used on the dead (563; Action.DeadTargetBehaviour, Raise).
  Retail never refused for range, facing or line of sight, so Kawari doesn't either. What the client checks itself
  before sending (ActionManager.GetActionInRangeOrLoS and GetActionRange, 2026.10.16 client):
  * ground distance (x and z) at most Range + the caster's hitbox radius + the target's (in PvP, against a player, the
    caster's radius isn't added), and a height difference at most the larger of Range and the target's radius
    (except in zones with a flag the client reads), else 566 "Target is not in range.";
  * Range is the Action row's; −1 is the weapon's reach (melee and ranged auto-attack distance), and Embrace, Fey
    Union and Seraphic Veil (802, 7438, 16548) reach 30 yalms; under Briny Veil (status 433) it's cut by Range ×
    stacks / 16;
  * NeedToFaceTarget: the target within 45° either side of where the caster faces (unless closer than 0.06 yalms),
    else 565; RequiresLineOfSight: a ray from 2 yalms up on the caster to 2 yalms up on the target, else 562 "Target
    not in line of sight." Neither when the target is the caster.
* **MP costs** as the client works them out (ActionManager.GetActionCost, 2026.10.16 client): PrimaryCostValue ×
  ParamGrow.MpModifier of the caster's level / 100, and MpModifier is 10000 at every level, so the sheet's value × 100
  at every level, as Kawari charges. The client's own exceptions: Cure II costs nothing under Freecure (155) and Fire
  III under Firestarter (165), both done in the scripts; Adloquium, Succor, Indomitable, Excogitation and Concitation
  under Recitation (1896); Black Mage's Astral Fire and Umbral Ice change fire and ice spells' costs (×2, or nothing).
* **Auto-attacks** come every weapon delay × haste / 100 (2 s without a weapon); they were every 2 s for everyone.
  Retail: Paladin 2.27 s for a 2.24 weapon, Warrior 3.38–3.40 for 3.36, Monk 2.05 (2.56 × 0.8 with Greased Lightning),
  Bob's 2.41 for 2.4. As on retail (Bob's Chronofoil captures, 663 of his auto-attacks), a swing (`auto_attack_target`)
  goes to the player's **current target**, not the one auto-attack was turned on with (after a target switch the next
  swing went to the new target, never the old one, and the client doesn't re-send ToggleAutoAttack), only to a living
  enemy (or duel opponent) within **3.5 yalms of its hitbox** (3 + the player's 0.5, on the ground; Archers, Bards,
  Machinists and Dancers 25, Sapphire's), and never while casting (2 of 663 during a cast). A Gladiator's 597 all came
  within 3.6 yalms of the hitbox, and none in 17 s spent 3.6–4.7 off. A swing that can't be made stays ready and comes
  as soon as it can (retail: 0.1 s after stepping back in). Auto-attack stays on meanwhile; the client turns it off a
  median 0.05 s after its target's HP reaches 0. Kawari used to keep hitting the toggled target from any distance
  (9–21 yalms in the 2026-10-20 bundle). Each swing shows the weapon's damage type (retail 0x71 slashing for
  Gladiators, 0x73 blunt for Conjurers/White Mages; Kawari sent 7 "Physical") and one of three swing animations
  (ActionEffect byte 30, `animation_variation`, 0–2 at random), and names its target with object type 0. Its damage
  was always applied (HP, enmity, UpdateHpMpTp, sent just before the ActionEffect); the auto-attack to Fast Blade ratio
  is retail's (level 15 Gladiator: 13 / 36 on retail, 10 / 27 on Kawari).
* **The client only turns auto-attack on in battle** (`set_player_battle`, `mod.rs`): it wants ActorControl **4**
  (SetBattle `[1]`) on the player first. Retail sends it with the HaterList that gets its first enemy (1,367 of 1,367 in
  Bob's Chronofoil captures since 2026-11-03) and `[0]` with the one that loses its last (1,365 of 1,372), after the list,
  to the player and those near. Up to the 2026.10.16 client a weaponskill turned it on without; since 2026.11.03 one used
  before the 4 did so none of 198 times (it came on 1–2 s later, in battle) and one used in battle 107 of 121. Kawari
  never sent it for players, so nobody has swung on their own since that patch: not a Samurai in quest battle 157
  (2026-12-28) nor a Gladiator with 45 Fast Blades (2026-12-26); in between Bob played White Mage. Each
  ToggleAutoAttack is answered with ActorControl **1** `[on, its last number]` to the player alone, 0.06 s after, and a
  player's own ToggleWeapon with ActorControl 0 `[shown, flag, 0]` (the last number is 1 when the server put the weapon
  away).
* **Over-time ticks:** a damage tick is ActorControl **1541** (0, amount, source, 0xFFFFFFFF), a heal tick **1540**
  (0, amount, source, 1 if critical), each ±5 %; heal ticks went out as 1540 for both with the status ID. Retail adds
  all of a target's DoTs into one packet (and HoTs into another), ticks 1.5 s after the target's regeneration tick on
  its own 3 s phase, the first on the next such tick (0–4.5 s after the action, not a fixed 3 s), and scales ticks by
  Spell Speed (`1 + floor(130 × (speed − sub) / div) / 1000`); Lucid Dreaming's MP is ActorControl 23 (0, 11, 550,
  source). Kawari ticks each effect 3 s apart from when it was applied.
* An action **without a script** still gets an ActionEffect (with no effects) so the client's hotbar doesn't hang; the
  "Effect N isn't scripted" message for statuses is debug-level now (most statuses need no script).
* **Statuses** in StatusEffectList carry the time **left** (retail counts it down); Kawari sent each status's starting
  duration every time, so timers jumped back whenever the list was re-sent. Refreshing a status takes its new param and
  source, and the source (the caster) is filled in.

### When an action lands (`server/landings.rs`)

What an action gives (statuses, damage and healing over time, barriers) comes a time after its ActionEffect that is the
action's own, with the EffectResult that shows it and the StatusEffectList after it; so does the client's word that a hit
is home (EffectResultBasic). Until 2026-12-29 statuses came at once and every hit half a second on.

* The times are retail's: every use of 2,263 actions in Bob's Chronofoil captures (246 of them), the median for whoever
  used it and for anyone else, in **`resources/data/action_landings.json`** (`questkit landings <captures> --save`). Four
  uses in five are within 0.005 s of each other for most. Fight or Flight 0.62 s, Sprint 0.13, Raise 0.58, Regen 1.02,
  Disembowel 1.65, Holy 2.1 to 2.4. An area's comes sooner on its user (Medica 1.02, 1.29 on the others); how it grows
  with the distance isn't worked out. An action in no capture takes the median, 0.8 s. Medicine is 0.62 s, food 0.89.
* A status does nothing before it lands. One who died meanwhile doesn't get it (a raise's offer is for the dead). One that
  counts up counts on from one still on its way (`landings::count_on_its_way`).
* Damage, healing, enmity and the gauge are worked out as the action goes off, as before. A director's `onActionLanded`
  still comes 0.5 s after the effect: the duties' scripts were timed by it.

Tests `a_status_lands_with_its_action_s_result`, `retails_times`.

### Statuses that have to be held (`server/channel.rs`)

Meditate, Flamethrower, Passage of Arms, Collective Unconscious, Improvisation, Ten Chi Jin, Anatman and the rest of the 28
whose Flags are 27 in the Status sheet end as whoever has them moves, turns or uses another action, landed or still on
their way (Ten Chi Jin's mudras don't end it.) Only time ended them until 2026-12-29. Test `meditate_is_held`.

### Statuses with a strength, and haste (`StatusEffects::strengths`, `modifiers::haste`)

The effect that gives a status (14 on the target, 15 on oneself) says how strong it is in its **first byte**, in percent
and signed: Fugetsu 10 (13 from 78), Fuka −10 (−13), Presence of Mind −20 (457 of 457), Slow 15 to 60, Haste −30,
Swiftscaled −15, Fight or Flight 25, Rampart −20 … (every status in Bob's Chronofoil captures). A script gives it as
`gain_effect_self`'s fourth value or `gain_effect`'s, the bearer keeps it, and what depends on it reads it there:
`modifiers::DAMAGE_DEALT_BY_STRENGTH` (Fugetsu so far; the other rows still have their percentage in the table) and
**haste**.

Haste is PlayerStats' (100 is none) and the client never works it out: the packet comes with the status list as the status
lands or goes, with the time between auto-attacks changed too (2640 → 2376 at 90). They multiply: Slow's 120 with
Presence of Mind was 96, its 160 128. `modifiers::HASTE` has the statuses (8, 9, 157, 738, 1091, 1299, 1932, 3669); the
status list tells the player's connection (`FromServer::Haste`), which sends the stats again, and recasts (never under
1.5 s), casts and auto-attacks follow. Greased Lightning is always there for a Pugilist or Monk (`trait_haste`: 95, 90
from 20, 85 from 40, 80 from 76; retail's PlayerStats had 95 at 4 all 73 times). A party bot has its own the same way.

**Damage over time** keeps what its caster's damage buffs were as it was given (`scale_periodic_by_buffs`): a Samurai's
Higanbana under Fugetsu ticked 64–66 where 45 without it would be 54.

### Positionals (`action::side_of`, `player:positional("rear")`)

A target's ring is four quarters: 90° in front, 90° behind, a flank either side. `player:positional("rear")` or
`("flank")` is whether the one using the action stands there (or has True North, or the target has no sides: the BNpcBase sheet's IsOmnidirectional), and `sidedPotency` (Global.lua) adds
what it's worth. Bob's captures bear the front quarter out (39 of 40 Gekkos and Kashas without the bonus were made within
45° of the front). Done for the Samurai's Gekko and Kasha (+50), the Monk's Snap Punch, Pouncing Coeurl and Demolish (+60),
the Dragoon's Chaos Thrust, Chaotic Spring, Wheeling Thrust and Fang and Claw (+40), the Ninja's Aeolian Edge, Armor Crush
(+60) and Trick Attack (+100), the Reaper's Gibbet and Gallows and their Executioner's (+60) and the Viper's four
finishers (+60). Party bots get them by where they stand.

The **damage effect's third byte** is how much of the potency is its combo's and its side's, in percent, floored
(`bonusPercent`): Jinpu 100 / 260 has 61, Gekko 100 / 310 67 and 72 from the rear; Snap Punch 20 on 290 and 13 on 440 (its
Fury isn't counted). The client shows it by the number.

### What a job gauge gains, in the results (effect 62)

After the damage: `3E`, how much (the Sen's own bit), a second amount, 0, 0, `80` and the gauge's number: Sen 184,
Meditation 255, Beast 52, Ninki 159, Heat 169, Battery 245, White and Black Mana 186 (one effect, two amounts), Faerie
Gauge 195, Blood 214, Feathers 235, Esprit 236, Cartridges 237, Soul 256, Shroud 257 (`JobGauge::shown_gains`). Kenki has
none. Numbers seen that aren't plain gains (the Black Mage's 45, 53 and 67, the Monk's 325, the Viper's 332, the
Pictomancer's) aren't sent.

**ExecuteCombo** (27) isn't on an action the Action sheet says PreservesCombo: none of 71 such spells and weaponskills had
one, 216 of the other 236 did. Kawari put one on the Samurai's Iaijutsu.

## Attacks turned back (`server/reflect.rs`)

(2026-12-09, The Whorleater (Hard).) A status can turn an attack back on whoever made it. Leviathan's head under 478
(his 2165; Veil of the Whorl: "reflecting damage dealt by ranged attacks") turns shots back, his tail under 477 (its
2164; Mantle of the Whorl: "by magic attacks") spells (Bob's Chronofoil captures 1890bb0c, 2f153964 and
a992d4c2: every hit of that kind on that part, none of the other.) Retail's target's effect list is the hit, then
`[28, 6]` (the head's; `[28, 7]` the tail's), `[27, 2163]` (`[27, 2162]`), then the damage on the attacker: type byte
0x65 (water magic) 562 from the head (334 to a tank), 0x72 (unaspected piercing) 472 from the tail, flags 0xA0 (on the
source, 0x20.) Here `action::reflect_attack` puts the three in after the hit, before the combo marker, for a player's
or a bot's single-target damage, and takes the amount off them: a shot is an Archer's, Bard's, Machinist's or
Dancer's auto-attack or anything with a reach over 5 yalms (`reflect::MELEE_RANGE`), a spell is magic damage at any
reach. The amounts are retail's medians, the same whatever was dealt (the damage dealt didn't change them.)

## One health for two (`director:share_health`)

(2026-12-09.) Two NPCs of a director's can have one health (`Instance::shared_health`): whatever one has after a hit,
a tick or a heal, the other has too (`action::share_health`, from the hit's own health update and `periodic.rs`), and
it's sent. Leviathan's head and tail: the captures' samples of the two agreed whenever both were seen, and they fell
in the same instant. `director:share_health(one, other)`; `director:share_health(one)` alone parts them.

## An action made weaker for a while (`director:scale_action`)

(2026-12-09.) `director:scale_action(action, factor)` scales the damage of an action of the director's NPCs by
`factor` (on its target and on whoever its area takes in) until it's called again with 1 or nothing
(`Instance::action_scales`): Tidal Wave (1872) under the Whorleater's barrier, 600 to 1390 to everyone in three
pulls where it was 10320 without it.

## Enemy damage to players

Enemies still compute damage like players do (stat × potency), which is far too high, so it is scaled
(`server/action.rs`, `npc_damage_scale`):

* If the enemy's **timeline** records its retail auto-attack damage by level (`damage_to_players` in
  `resources/timelines/<Name>_<BNpcBase>.json`), its auto-attack hits for that, and its other actions for that ×
  their potency / 100. Other levels scale with the per-level HP table. Filled in for the Central Shroud monsters.
* Otherwise it deals 12 % (`NPC_DAMAGE_TO_PLAYERS_PERCENT`). Retail's enemy formula isn't published. In Bob's
  captures (2,438 hits on him) an enemy's damage is set per enemy kind, not by level (level 79 ones hit for 967, 987 or
  1418); at equal level an open-world auto-attack is about 4–6 % of the enemy's own max HP, dungeon trash 1.7–2.7 %
  on a healer and 0.9–1.3 % on a tank, boss auto-attacks 6–12 % of a tank's HP.
* Every hit on a player varies ±5 %, crits 5 % of the time for 1.5× (retail 6.0 %, ×1.50), is parried 5 % for 83 %
  damage (retail 5–6 % on Bob, 7–9 % on tanks, 0.83×), and misses by how far the player is above the enemy
  (`npc_miss_percent`, from the captures): 2 % at the same level or below it, 12 % 1–2 levels above, 25 % 3–10 above,
  40 % more (retail 0–3 %, 12–14 %, 21–30 %, 32–53 %). It was a flat 8 %. **In a duty with a level sync** each side
  counts at the duty's level (since 2026-11-23, `levels_for_a_miss`: the player no higher, the NPC no lower): a boss's
  helpers are level 1, and missed a level 50 player 40 % of the time, Castrum Meridianum's Thermobaric Strike 7 of 12
  (Bob's mark, "doing no damage when it should"); retail's hit 8 of 8, and helpers' attacks on players 79 levels above
  them landed 888 times in 924 (every capture at hand). Test `a_helper_hits_as_the_dutys_level`.
* **A recorded amount is what a damage dealer or healer took.** Bob's Paladin (2026-11-18, capture 6320ae56, level
  50 with Duty Support) took 1/1.75 of what his other jobs had from Castrum Meridianum's enemies' auto-attacks
  (eight kinds: 1/1.67 to 1/1.87) and about 1/1.5 from its spells and from the Porta Decumana's attacks (nine
  actions: 1/1.42 to 1/1.6); in the last quest battle of The Ultimate Weapon he took a quarter *more* than the runs
  before (192 for 145, 1024 for 832). Kawari gives every player a timeline's `players` amount whatever their job:
  a tank takes too much. Nothing scales it by the player's defence yet ([Known issues](known-issues.md)).
* **An unsynced recording** (2026-11-24, the Jade Stoa's: players 16 to 18 levels above the duty) gives amounts but
  not misses: an enemy's damage before the target's defence doesn't depend on the target, and the defence's share
  (15 × defence over the level's divisor) differs a few percent between the duty's level synced and the player's own,
  so the amounts stand; its misses (85 of 160 auto-attacks) are the level gap's, which a synced party doesn't have.
* **Recorded amounts** come first: a timeline's `recorded_amounts` (`{"<action>": {"players": avg, "npcs": avg}}`)
  says what that NPC's action did on retail to a player and to another NPC. The hit is scaled to it (then varied,
  missed, parried or critical as above), and a heal (Cure) is set to it ±5 %. Used for quest battle allies and
  enemies (Leia's Legacy, To Guard a Guardian), so they wear each other down, and heal, as fast as on retail.
  `players_by_level` (`{"<level>": avg}`) is for a kind met at several levels (2026-10-27): the tainted earth sprite
  (BNpcBase 294) hit for 7 at level 5 in Trial by Earth and 21 at level 20 in Sylphie's Trials; the NPC's own level's
  comes first, then `players`, then the nearest level's (`Timeline::recorded_amount_at`).
  `by_distance` (`[[yalms, amount], ...]`, 2026-11-06) is for an attack weaker the further from the caster it lands:
  what it did to players at those distances from the caster's middle, straight between two points and the end's
  beyond them; every hit (player or NPC) is its recorded amount times that over `players`
  (`RecordedAmount::distance_factor`). The Navel's Geocrush: 991 at 4.7 yalms, 367 at 22 (17 hits in Bob's three runs
  on a line, 1161 less 36.1 a yalm).
* **Attacks that land behind their caster** (`action_areas.json`'s `behind`, `gamedata::attack_rotation`, 2026-12-23): the
  cast faces forward and the hit goes out half a turn round (Snowcloak's hrimthurs' 3258: 0.563, then -2.578). Who's
  hit, the packet's rotation and what bots run from all go by it.
* **Party bots and party NPCs are hit as players are** (since 2026-10-23): an enemy's hit on one is scaled as a hit on
  a player (its `players` recorded amount, or `npc_damage_scale`), with a player's defences for a bot
  (`modifiers::apply_hit_on_player`) and, for a [Party NPC](party-npcs.md#taking-hits), its member's share of a
  player's damage, or its timeline's `npcs` amount where that was recorded on the Duty Support members. Before, they
  were hit like any NPC by another, unscaled: about eight times a player's damage, and Sastasha's Duty Support members
  died to two enemies (Bob, 2026-10-23).
* An NPC hitting another NPC with an action whose timeline records only a `players` amount hits it for that amount
  too (since 2026-11-10; across every timeline with both, the median `npcs`/`players` ratio is 0.98). Before, those
  hits went unscaled: quest battle 60's wyvern auto-attacked Haurchefant for 229 where it hit players for 96, and the
  second wave's archer for 240 against 85 (Bob's bundle 20261110-095652).
* Other NPCs hitting other NPCs without a recorded amount at all are not scaled.
* An NPC's **damage over time** is scaled as its hit was (`scale_npc_periodic_damage`): the action script works the
  tick out from the NPC's stats as if it were a player's, which made Victory in Peril's corsair conjurers' Aero tick
  for 26–28 where retail's were 2–7 (the hit, scaled to 7, was right). Aero's tick is 30 potency to the hit's 50, so
  the same scale gives about 4.
* An NPC action with **no hit, only a damage over time** (the Thousand Maws of Toto-Rak's poisons) has its recorded
  amount as the tick (`set_npc_periodic_damage`): retail's ActionEffect gives the tick with the status (effect kind 14:
  the status, the tick, 50), 57 on the player and 19 on a Duty Support member for the room bosses' 1014.
* **Knockbacks** are an effect of their own (`TargetEffectKind::Knockback`, kind 31, since 2026-11-04): `1F 00 00 00
  00 00` then the Knockback sheet's row as a u16. The server only names the row; the client moves the player itself and
  sends its own positions as it goes. An action script adds one with `effects:knockback(row)` after the damage; a miss
  drops it (`roll_npc_hit`), and players caught by an area attack get it as the main target does. From The Lominsan
  Way's Rive (1299) on the player: `03 00 71 00 00 00 3c 00`, `1f 00 00 00 00 00 01 00`, `1b 00 00 00 00 80 13 05`
  (Bob's Chronofoil capture 44df02fc), the player then about 8 yalms further on along the line; its miss had only the
  Miss. The last entry (kind 27, 0x80, the action's ID) isn't sent; it isn't the knockback. It goes by the action:
  257 actions had it on every hit and 125 never (all auto-attacks among them: 7, 8, 870-872, 6499), 12 now and then
  (fifteen of Bob's captures); no rule for which was found.
  Silkscreen (701) knocks back the same way (row 1 in every hit: the Thousand Maws of Toto-Rak's boss's three, Seer
  Folly's quest battle boss's seven, its targets 9-10 yalms further off; `TotoRakFinalBoss_00701`). The kind-27 entry
  (`1B`, the action's ID, 0x80) came with every action that hit in both captures.
  Every NPC action with a kind 31 in Bob's Chronofoil captures and a script here knocks back as retail's did (since
  2026-11-11, from a sweep of the captures' effects): Vulcan Burst (454, row 1), Brayflox's dragon's 564 (1), the
  Copperbell gigas' 677 (16), the quest battle gladiator's 1003 (19), Landslide (650, 37), Silkscreen (701, 1), the
  Stone Vigil's 1027 (1) and Rive (1299, 1). Action 345's two (with a kind 14, on two of its eleven uses) aren't understood,
  as 345 is also Toto-Rak's poison.
* Drains (`heal_self` effect, e.g. Blood Drain) heal the attacker by what they took; the attacker's HP is sent after.

A timeline with `timeline_always_plays` (only Sastasha's giant clams have one) runs whether or not the NPC is
fighting; its actions still need a target. Nothing read the flag before, so the clams never opened (Bob's bundle of
2026-10-23). The clams' loop is retail's: shut for 4 s, open for 11 s (474 changes of their shells' state in Bob's
capture of five runs; Kawari's whole-second timelines make it 16 s, shut 5); they never attack.

Timeline fields the fork uses: `lingers` (2026-12-27, with `from_pull`: after each timed action the clock stands still for one
of these, drawn: Beroald's 0, 2 or 2 s, [quest battle 157](quest-battles.md)) and `starts` (where on the clock a fight begins,
drawn: the hound of quest battle 161 has three, two or one of its 3245s before its first 7873; test
`a_timelines_clock_stands_still`), `from_pull` (times from the NPC's pull to the half second instead of whole seconds from
its spawn; each point fires when due, in reach or not, and may repeat every `every` seconds; an action point's
`target` is `target` (default), `other` (someone else on its enmity list at random), `itself` or `nobody`, and one on
`itself` goes the way of `facing`: `target` (default, the one it's fighting), `player` (the nearest player, whoever
it's fighting: The Lominsan Way's Rive), `any_foe` (one on its enmity list at random: the Praetorium's Grand Sword,
28473, aimed at a member, the tank or not, nine of nine within a hundredth of a radian) or `as_it_stands` (unturned, a
director having turned it: the Praetorium's Augmented Uprising, 28478, at the middle from its edge, ten of ten;
2026-11-24); an action point with `reach` (yalms, centre to centre) is used only within
that of whom it's for: further away, the NPC walks to them first (`npc_behavior::PendingAction`: no auto-attacks and
nothing else from its timeline meanwhile, which comes after as after a cast; given up after 10 s or if they're gone),
as retail's Notorious Biggs boss left the fighter for whoever its 1068 was for and cast it from 9.1-10.5 yalms (four
runs, since 2026-11-12; before, every point fired wherever its target was); a point of type `pose` (2026-12-19) has the NPC say one of its `lines` at random (`{yell, timeline}`: the NpcYell row, and the ActionTimeline row sent with it as ActorControl 407) and do nothing else of its own for `holds` seconds, once a fight however many pose points its timeline has, whichever comes due first (FATE 555's enemies, [FATEs](fates.md)); a point with `hp_below` comes once as its health falls to that percentage instead of at a time, one with `struck_for` (2026-12-19) once it has been that many seconds since a foe first hurt it this fight (FATE 555's pose: ten seconds after the first hit, not into the fight), one with `restarts` starts the
clock again as it's used, and one `after` an action counts from that action's last use and comes only while it's the
last to restart the clock: Kottos and the Copperbell Mines' other two bosses; the director can start a phase itself,
`restart_timeline`, as Ifrit's),
`hitbox_radius` (reach includes it), `autoattack_action_id` (870/871/872 per kind), `autoattacks_with` (2026-12-24: another
auto-attack while it has a status, by status ID: Shiva's with her staff and with her sword), `fights_from` ([x, y, z]: once
pulled it walks there and stays, turning to whom it fights and acting on them from there, its timeline's actions too,
never chasing nor walking into reach: `npc_behavior::holds_spot`; retail's Magitek Vanguard F-1 held its arena's
middle, Bob's marks of 2026-11-22; `questkit chronofoil --spots` finds those that did),
`attack_range` (default 5 yalms; Papalymo 10: centre to centre, to a player-sized target; since 2026-11-12 a target
with a bigger hitbox is reached that much further off, from its edge, `npc_behavior::reach_for_size`, and a big enemy whose
timeline has no `attack_range` swings from 2.5 yalms past its own, `reach_from_edge`, since 2027-01-01: retail's furthest
swings standing were 2.5 to 4.1 past the edges of fourteen enemies of 1.5 to 5.25; as retail's
Notorious Biggs allies stood 3.0-3.7 yalms from the small enemies and 5.4-6.2 from the big ones), `notices_at` (how far off, in yalms, it notices another NPC it's at war with, for guards who see further than enemies), `run_speed` (yalms a
second, 6 unless said: retail's ActorMove speed byte in tenths, which its steps bear out; since 2026-12-25, written by
`npc-audit --write` from every base's moves: Shiva 12, Snowcloak's second and last bosses, Haukke Manor's last and nearly all of
Castrum Meridianum's 9, Titan 8. One with it stops just inside its `attack_range` of whom it's after,
`npc_behavior::step_to_reach`, as half a second of it could carry it onto them; the others still take whole steps and
stop up to 3 yalms further in), `damage_to_players` (`{"level": damage}`), `recorded_amounts` (above),
and `timepoints` (the
skills an enemy uses in turn). An action timepoint can carry `lockon` (a Lockon row): the marker goes over the target as
the cast begins (ActorControl 34 from the target, `ShowLockonVfx`), as retail marked the Copperbell bosses' tank-busters
(218 on 28545, 28461 and 28764, every cast in Bob's three runs). An NPC that dies mid-cast has its cast cut off for
everyone (ActorControl 15 with 540, 1, the action, 1; `actor::kill_actor`), as retail. A trailing no-op timepoint keeps the real ones evenly spaced because the loop hits its
last point half as often. Sprites, roselets and floating eyes cast their spell instead of auto-attacking.

### Reading NPC-on-NPC damage from a recording

The Recorder's Monsters tab only keeps hits on the player, but its duty capture (`content_packets.json`) keeps every
ActionEffect1 (189) inside a duty, so who hit whom for how much can be read from it. Two fields are obfuscated per
session: the **action ID** has a key added (25 and 183 in the two 2026-10-16 runs: find it as the offset that turns
the most actions into enemy auto-attacks, 870–873), and each effect's **amount** (u16 at byte 6 of the 8-byte effect)
is **XORed** with a key, which is what the empty effect slots hold (`0xF8C5`, `0x843B`). Checked against the
Recorder's own damage-to-player numbers. The layout from the IPC data: animation target (8), action ID (8), global
sequence (12), …, effects from byte 42 (8 × 8: kind, then the amount at +6), target ID at byte 112. Targets are
told apart by their maximum HP (EffectResultBasic, 549: target at byte 8, HP at 12); attackers by which action they
use (e.g. 873 on Kuplu Kopo can only be the hedge knights), and one action two NPCs share splits into two clear
clusters (Galfrid's auto-attack on Quzal ~76, the bow's ~12).

## Enemy health

Enemies without a set HP use Sapphire's per-level **BnpcBaseHp** table (`BNPC_BASE_HP` in `server/actor.rs`, 44 at
level 1 to 2589 at level 50); it matched retail at every level recorded except 43 (retail 1891). A drop-in's `hp`
overrides it (Halitostroper 7983, Wood Wailer Sentries 6100, quest enemies).

Bob's Chronofoil captures (24,644 enemy spawns) show retail's open-world HP is one value per level **per expansion**
(7,540 of 8,026 ordinary spawns; no (zone, kind, level) with two values), so drop-in enemies without an `hp` get their
zone's (`field_enemy_base_hp`, by TerritoryType's ExVersion):

* A Realm Reborn: the table above, exact at every level seen (1–50; 42 showed 1341 on three spawns only).
* Heavensward, from 50: 6679, 7320, 7939, 8525, 9084, 9647, 9980, 10394, 10800, 11072, 11068 (60).
* Shadowbringers, 70–80: 30677, 34907, 35942, 36868, (74 interpolated 37673), 38478, 39129, 40048, 40901, 41915,
  42687 (also level 80 dungeons' plain trash).
* No Stormblood or Endwalker-and-later field zones were captured. Elites and city guards are exactly ×5 (guards at 35
  = 6100), a few ×2; FATE enemies are 3–0 levels below the FATE, mostly ×1 with ×0.62–×2 variants, bosses ×10–×36.
* In duties HP is set per enemy (491 kinds, one value each): trash 1.7–6× the field table at its level, bosses
  10–200×, levels the duty's sync or 2–3 below. The captures' values (by duty, BNpcBase and name) are in the scan's
  `duty_enemy_hp.csv` (not in git; numbers only) for drop-ins.

## Open-world spawns

Kawari only spawns battle NPCs that a zone's drop-in lists (`resources/dropins/`, matched to the zone by `appends`,
the LGB they add to): retail's LGBs don't have them.

**A drop-in's layer is its territory's** (2026-11-14). A level's LGB belongs to every territory made from the level:
Mor Dhona's (`lak_l1/fld/l1f1`) is the open world's (156) and its story and quest battle copies' (299, 300, 305,
308, 309, 315, 335...). A layer recorded in one territory names it, `"territories": [156]`
(`DropInLayer::territories`; none named means every territory with the LGB, as the quest battles' `QB_` layers, which
only come out when a script asks), and `zone.rs` keeps a drop-in's layers that are the territory's
(`DropInLayer::is_for`). Until then they came out in all of them: Castrum Centri as Escape from Castrum Centri has it
(335) held 18 hostile level 46-47 imperials of Mor Dhona's and its gathering points, where retail's holds **no
battle NPC at all** (Bob's mark of 2026-11-14, "there was no hostile NPCs at this point"; three captures, five
visits: only the player, three event objects, and the soldiers one salutes, which the client makes from the level).
The 39 layers recorded from Bob's and Connor's captures name theirs (each layer's layout IDs were seen in exactly
one territory, `cc/layer_territories.py` in the session's scratchpad); ten gathering layers that came with upstream
(`a2f2`, `d2f1-3`, `n4f1-4`, `n4f6`, `r2f1`) name none yet (`questkit lint` notes them, and fails on a `_RETAIL`
layer of battle NPCs that names none). `questkit chronofoil --dropin` writes the territory it was given.

**A FATE is its territory's** too: an event range gives its FATE only from a layer of the territory's own layer set
(`zone.rs` `fate_layer`). The zone's ranges are read from every layer (pop ranges need that), so Mor Dhona's FATEs
(layers `FATE_...`, territory 156's set) began in 335 as well, five of them as Bob went in.

| Zone | Drop-in | Where it came from |
|---|---|---|
| Central Shroud (148) | `fst_f1_planmap.json`, layer `LVD_kakashi` (834) | upstream, HP from the per-level table |
| Central Thanalan (141) | `wil_w1_planmap.json`, layer `BNPCS_RETAIL` (632) | Bob's Chronofoil sessions of 2026-10-17 (flying around the zone): `questkit chronofoil --dropin 141` |
| Western Thanalan (140) | `wil_w1f1_planmap.json`, layer `BNPCS_RETAIL` (397) | Bob's Chronofoil capture of 2026-10-18 (walking the zone) with the older captures: `questkit chronofoil --dropin 140 --appends bg/ffxiv/wil_w1/fld/w1f1/level/planmap.lgb`; 16 more from his capture of 2026-10-19 |
| Eastern Thanalan (145) | `wil_w1f3_planmap.json`, layer `BNPCS_RETAIL` (370), Unsolved Mystery's `QB_SubWil110_001` and For the Children's `QB_SubWil113_001` (2 each, `nonpop`, display flags 0x40003; from Bob's Chronofoil capture b8432613), Bait and Switch's `QB_GaiUse502_001` (4, the same flags; his 837181a7, fd5c5ef8 and e3667b09), and quest battle 45's `QB_ManFst209_001` (territory 275, a copy: 26 BNpcs and the scout, an event NPC, all `nonpop`; the same capture) | Bob's Chronofoil capture of 2026-10-19 with all the older ones: `--dropin 145 --appends bg/ffxiv/wil_w1/fld/w1f3/level/planmap.lgb` |
| Southern Thanalan (146) | `wil_w1f4_planmap.json`, layer `BNPCS_RETAIL` (448) | the same: `--dropin 146 --appends bg/ffxiv/wil_w1/fld/w1f4/level/planmap.lgb` |
| Northern Thanalan (147) | `wil_w1f5_planmap.json`, layer `BNPCS_RETAIL` (99) | the same: `--dropin 147 --appends bg/ffxiv/wil_w1/fld/w1f5/level/planmap.lgb` (a short visit: 21 kinds) |
| Mor Dhona (156) | `lak_l1f1_planmap.json`, layer `BNPCS_RETAIL` (173) | Bob's Chronofoil capture of 2026-10-25 (flying around Mor Dhona and the Shrouds) with all the older ones: `--dropin 156 --appends bg/ffxiv/lak_l1/fld/l1f1/level/planmap.lgb --exclude-base 3208` (the S rank), plus six spots only the older captures had. Until then Mor Dhona's spawns were in `roc_r1f1_planmap.json`, appended to Coerthas Central Highlands' LGB (`roc_r1/fld/r1f1` is territory 155; Mor Dhona's Bg is `lak_l1/fld/l1f1`): Mor Dhona had none and Coerthas had Mor Dhona's |
| Coerthas Central Highlands (155) | `roc_r1f1_planmap.json`, layer `BNPCS_RETAIL` (378) | Bob's Chronofoil capture of 2026-10-25 (half an hour flying around it) with all the older ones: `--dropin 155 --appends bg/ffxiv/roc_r1/fld/r1f1/level/planmap.lgb` |
| East Shroud (152) | `fst_f1f2_planmap.json` (450) | the same capture with the older ones: `--dropin 152 --appends bg/ffxiv/fst_f1/fld/f1f2/level/planmap.lgb` |
| South Shroud (153) | `fst_f1f3_planmap.json` (397) | the same, `f1f3` |
| North Shroud (154) | `fst_f1f4_planmap.json` (445), and Trial by Earth's `QB_ClsCnj001_001` (1, `nonpop`, display flags 0x40003) | the same, `f1f4`; the quest's from Bob's Chronofoil capture b23b91ef |

Every zone's drop-in was checked against all 64 of Bob's captures (2026-10-25): its `appends` is the territory's own
`Bg`, and every spawn point in its retail layer was seen in that territory; the only spots no capture shows are the
quest battles' `QB_*` layers (spawned by their quests) and upstream's Central Shroud layer, `LVD_kakashi`.
| Middle La Noscea (134) | `sea_s1f1_planmap.json`, layer `BNPCS_RETAIL` (376), and quest battle 35's `QB_ManSea005_001` (8, `nonpop`) | Bob's Chronofoil capture of 2026-10-21 (flying through every La Noscea zone, an hour) with all the older ones: `--dropin 134 --appends bg/ffxiv/sea_s1/fld/s1f1/level/planmap.lgb` (with upstream's gathering points, `s1f1_planlive.json`) |
| Lower La Noscea (135) | `sea_s1f2_planmap.json` (400) | the same, `s1f2` |
| Eastern La Noscea (137) | `sea_s1f3_planmap.json` (241) | the same, `s1f3` |
| Western La Noscea (138) | `sea_s1f4_planmap.json` (294) | the same, `s1f4` |
| Upper La Noscea (139) | `sea_s1f5_planmap.json` (137) | the same, `s1f5` |
| Outer La Noscea (180) | `sea_s1f6_planmap.json` (167) | the same, `s1f6` |

Central Thanalan's spawn points carry retail's level and HP for each (levels 1–17, plus four level 35 Ul'dah guards at
their posts and one level 50 hunt mark, Ovjang, kept to one of its spots), whether it's aggressive (97 of 632) and its
links. The 21 FATE monsters seen were left out; their FATEs spawn them. Timelines (hitbox, auto-attack, damage to
players) were added for the 17 kinds that had none, from the Recorder export of the same day: every hitbox is
retail's; the auto-attack is the one seen in the captures for the Sun Bat, Antling Soldier, Snapping Shrew, Star
Marmot, Huge Hornet and Giant Tortoise (the rest keep the default 870); damage to players for the Snapping Shrew,
Star Marmot, Huge Hornet and Giant Tortoise; the Star Marmot also uses Somersault Slash.

Bob's Chronofoil capture and Recorder export of 2026-10-18 (a gladiator, levels 6–12, through Central and Western
Thanalan) added: the auto-attack of the Toxic Toad (872), Syrphid Cloud (872), Quiveron Guard (872), Quiveron
Attendant (873) and Hammer Beak (871), which had the default 870; damage to players for the Toxic Toad, Syrphid
Cloud, Orobon, Quiveron Guard, Quiveron Attendant, Hammer Beak and Antling Soldier (the medians of the hits on Bob,
a tank, so probably low for other roles; the kinds that already had numbers kept them); the Orobon's Gnaw (541),
once early in each fight; and drops for the Star Marmot (13 of 23 kills: Garland's 5291, two at a time, or 4758) and
the Huge Hornet (2 of 13: 4850) in `battle/Drops.lua`, whose entries can now say how many. Skills seen but not
scripted: the Toxic Toad's Sticky Tongue (347) and Labored Leap (1006), the Hammer Beak's Poison Breath (507), the
Qiqirn Scrambler's Faze (495), the Black Eft's Stagnant Spray (448), and the Quiveron Attendants' archer kit
(Hawk's Eye 99 first, then Raging Strikes, Heavy Shot, Venomous Bite) and the Guards' Featherfoot, Footwork and
Triple Threat (55, 476, 475).

Western Thanalan's 381 spawn points (42 kinds, levels 1–24, plus the level 35 Flame and Brass Blade guards and the
level 48–49 4th Cohort near its edge, as retail had them; 74 aggressive) were made the same way, leaving out 12 FATE
monsters and 5 that belonged to someone. Its quest battle copy (273) loads the same drop-in, but quest battle
instances drop the open-world NPCs. Timelines for the 31 kinds that had none (and Central Thanalan's Stone Torch)
(The 4th Cohort's four kinds do more than auto-attack, each seen once or twice as Bob rode past them on
2026-11-18, his Chronofoil capture 178b0de0 visit 0.3 and Kawari Witness: base 62 casts 403 on itself (2.2 s,
status 61 with param 50, gone 14.8 s later) 0.3 and 2.1 s after it took the fight up, and 866 on its target 5.1 s
in; base 64 casts 308 (3.7 s) on its target 0.1 s in; base 55 uses 10 on itself as it pulls (status 71, param 246)
and casts 404 on itself 8.1 s in (2.2 s; status 8, param 226); base 201 casts 526 (2.2 s) on its target 7.9 s in.
Their timelines have none of these: one sighting each doesn't say how often they come.)
come from the Recorder export: hitboxes, the auto-attack used most (the Sun Midge Swarm's 872, the 4th Cohort
Eques' 871, the rest 870) and the damage to players recorded for the Yarzon Scavenger, Sun Midge Swarm, Desert
Peiste, Rusty/Copper Coblyns (base 187) and the Eques. Their skills (Foul Bite, Sanguine Bite, Body Slam, Cold
Gaze, Shatter, the gigantoad's Sticky Tongue and Labored Leap, the guards' Rampart, Fight or Flight and Fast Blade)
aren't scripted. The Sun Midge Swarm drops 5492 (2 of 4 kills).

Eastern, Southern and Northern Thanalan and Mor Dhona came from Bob's Chronofoil capture of 2026-10-19 (flying
through each zone) with every older capture: retail's levels (Eastern 5–44, Southern 25–49, Northern 49–50, Mor Dhona
44–50), HP, aggression, links, positions and facings. Left out, as before: FATE monsters (53) and NPCs that belonged to
someone; S-rank hunt marks (Eastern Thanalan's, base 3198, and Central's 3197), whose spawns are conditional; and every
spot but one of each A/B-rank mark (bases 3179–3196), as Central Thanalan's Ovjang. The level 35 Brass Blades and
Flames and Northern Thanalan's level 50 guards are where retail had them. None of their kinds has a timeline yet
(no Recorder export of these zones), so they fight with the defaults (auto-attack 870, a default hitbox and damage).
Central Thanalan's capture had nothing its drop-in lacked.

The six La Noscea zones came from Bob's Chronofoil capture of 2026-10-21 (2026.10.16, an hour flying through them)
with every older capture, written whole by `questkit chronofoil --dropin` (guards, Behavior and `stationary`
included): 1615 spawn points, 121 kinds, levels 1–50 (Middle and Lower 1–50 with their marks, Western 10–50, Upper
20–50, Eastern and Outer 30–50), 584 aggressive, 122 stationary, and Limsa Lominsa's Yellowjackets (bases 783–790,
Behavior 30051–30055, character data flags 0x4) where retail had them. Left out: 102 FATE monsters, 11 that belonged
to someone, Upper La Noscea's S-rank mark (base 3205, 249,139 HP) and all but one spot of each A/B-rank mark (bases
3184–3189, about 20,000 HP). No timelines yet (no Recorder export of these zones): they fight with the defaults. The
`Bg` folders (`sea_s1/fld/s1f1`–`s1f6` for 134, 135, 137, 138, 139, 180) are TerritoryType's, not read from the game
here: a drop-in whose LGB isn't the zone's doesn't load (no "Loaded dropin" line for it in the log).

**Several drop-ins per zone**: the zone loader took the first drop-in matching the zone and stopped, so Middle La
Noscea would have had either upstream's gathering points or its battle NPCs. It now loads every matching drop-in in the
first folder that has any (sorted by name), so an extra resource path still overrides the built-in ones.

SpawnNpc's character data flags (byte 8) aren't only "hostile": retail sends 0x1 for passive monsters, 0x2 for
aggressive ones and 0x4 for guards (Ul'dah's Brass Blades and Flames, bases 791–798 and 1342; Gridania's Wood Wailers,
580–583; Mor Dhona's 1776–1778; 22 kinds in all, Bob's Chronofoil captures). Guards also have their own Behavior row
each (30051–30055; ordinary monsters 30246). A drop-in battle NPC can set both (`character_data_flags`, `behavior`), and a mount it comes out riding (`mount`,
CommonSpawn's current_mount; `director:dismount_bnpc` gets it off, [Quest battles](quest-battles.md)).
With 0x4 the client treats the NPC as a friendly one with a talk: clicking it asks the server for its DefaultTalk.

**Guards** (all 36 in the Thanalan, Mor Dhona and Central Shroud drop-ins) are as on retail: display flags 0,
character data flags 0x4 (`CharacterDataFlag::GUARD`), their Behavior row. Bob's Chronofoil capture of 2026-10-21
(2026.10.16) has both Horizon guards, server spawns with the same flags (layout 4057563, base 795, the Lalafell by
the west gate; layout 4057553, base 798, by the east one), battalion 0 (monsters 4):

* **They defend their post.** A guard notices monsters the way aggressive monsters notice players (`can_notice`: 15
  yalms in front, 11 all round, battalions that are enemies), never players, and fights them. The Lalafell left his
  post for a monster 14.5 yalms off, drew his weapon (ActorControl 0, 1), went into combat (ActorControl 4, 1) and
  targeted it, fought it with auto-attacks (870) and weaponskills (717, 718; the game credited him as first attacker),
  took on a second one, then sheathed (ActorControl 0, 0), left combat and **walked** back, turning on the spot to his
  spawn rotation (−1.462) at the end. Kawari: an NPC at a post (a guard, or a `stationary` spot) that loses its
  target walks back home still watching (it can pick up another monster on the way; leashed enemies run home ignoring
  everyone instead), and on arrival turns to the rotation it spawned with (`home_rotation`), one ActorMove. Out in
  the world only. Someone it can't get to (no navmesh path, or a path whose end is no nearer than where it stands) it
  leaves alone for a minute (`UNREACHABLE_FOR`, `Instance::unreachable`), dropped from its enmity and not noticed
  again: the Brass Blade at Scorpion Crossing (layout 4057530, its post 0.63 yalms off the navmesh) noticed a monster
  it couldn't reach, gave up, walked home, noticed it again and stepped between its post and the mesh's edge every
  half second for five minutes (Bob's bundle of 2026-10-25). Arriving is judged from where the movement pass put it
  this tick (`npc_behavior`'s mut pass applies the const pass's ActorMoves first): judged from where it stood a tick
  before, the same guard back at his post still looked 0.63 yalms off it, planned the last step again from the mesh's
  edge and walked edge, post, edge every half second, facing −1.07 throughout (Bob's second bundle of 2026-10-25). The nameplate shows while it's fighting, so the one that saw no monster showed none.
* **Clicking one plays its line.** Retail answers the client's StartTalkEvent (DefaultTalk 1838 for base 798, 1839 for
  the Lalafell) with EventStart (Talk), then scene 0 with flags 0x2001 (HIDE_HOTBAR | NO_DEFAULT_CAMERA) and no
  parameters; the client shows the line and returns the scene (EventReturnHandler2), and the event finishes.
  Kawari's DefaultTalk handler (`DefaultTalkEventHandler`) does that; before, it sent EventStart and nothing else, and
  the client waited for the scene forever (Bob's soft lock, 2026-10-20). A DefaultTalk nested in a SwitchTalk keeps
  its own script's scene (`on_talk` only runs for the client's own talk). When the guard was busy fighting, retail
  ended the event 0.4 s in without a scene (EventFinish with 0x1D); Kawari always plays it.

(From 2026-10-20 until this, the guards were decorative on Kawari, display flags 0x208, from a misremembered retail.)

Kill EXP checked on the 105 solo kills of that export: Kawari's formula (the level's ScaledQuestXP, full down to two
levels below, then 10 % less a level) gives the recorded EXP for all but level-ups during the fight, chains and kills
that gave nothing.

## Enemy behaviour (`server/npc_behavior.rs`)

| Mechanic | How it works |
|---|---|
| **Enmity** | Each NPC keeps an enmity table. Damage adds to it (×10 in a tank stance: Iron Will, Defiance, Grit, Royal Guard; no tank bonus without one), damage over time ticks count for whoever applied them, and healing adds half of what it actually restored (overheal doesn't count) to every enemy that has the healer on its list, shared between them; the NPC attacks whoever it hates most. Directors add enmity with `set_hate`. Fitted from Bob's captures (39,248 enmity lists in 22 duties): damage ×1, stance ×10.05–10.8, healing 0.43–0.57. Retail's Provoke puts the provoker at the top plus a fixed amount (effect kind 24, 18,404–63,118 by player, not max HP or level; Kawari: top + 1); everyone in the party goes on an enemy's list at 0 when one of them engages it (not done). Hits on an NPC that can't be hurt (`currently_invulnerable`) add none either, aimed at it or caught in an area attack (which shows it effect 7 and takes nothing from it, as its target does) (since 2026-11-10: quest battle 60's wyvern turned on Haurchefant, who kept hitting it, where retail's stayed on the player in every run). A heal on the target, or an action on oneself, adds no enmity to the target (healed enemies used to put their healer on their list and turn on it once their own target fell, QB 38). |
| **Enmity UI** | The HaterList (every enemy with the player on its list, the player's enmity as a percentage of that enemy's top, floor) and the EnmityList (the player's target's list, highest first, the top at 100, at most 8; only the player's party on it, players, party bots and Duty Support's members, the top among them at 100: since 2026-11-10, retail's quest battle 61 listed the player alone at 100 while the boss was on the gladiator ally, five runs, and Kawari listed the allies too) are sent only when they change, and an empty HaterList once as the fight ends, as retail. They went out every half second to everyone, even out of combat, with everything at 100. (The lists' entries start right after the count, as Kawari's structs already had them.) "Every enemy with the player on its list" means its enmity list, not whom it's going for: the haters were counted from each enemy's target, so an enemy left the player's HaterList (count 0) the moment the tank took it and showed 100 % while it was there; retail kept it at the player's 0-1 % while the tank held it (Bob's Copperbell Mines capture with Duty Support, `bd298651`, and bundle of 2026-10-25). The list keeps the order it was last sent in, newcomers after, as retail's did. |
| **Auto-attacks** | Every 3 s (retail 3.03 s over 8,200; a few kinds 4 or 5 s), timed per NPC from when it picked up its target. With a cast time they show a cast bar. |
| **Cast bars** | An NPC's ActorCast shows the action's cast time minus 0.3 s, and the action still lands at the full time: retail's for 99 % of 8,392 enemy casts (`npc_cast_bar_time`). |
| **Speed** | Running (chasing, going home, following) 6 yalms a second, walking about while idle and on a patrol path 2 (retail's ActorMove speed byte, tenths of a yalm a second: 60 and 20; a few kinds chase at 3.) It was 4 for everything, always with the running animation. Players walk at 24 and run at 60 (Sprint 78, Peloton 72, ground mounts 90–150). |
| **Moving** | An NPC is only sent an ActorMove when it moved or turned. Sending one every half second to where it already stood (as reaching its goal and facing its target did) made the client play a step each time: idle NPCs flickered between walking and standing, and out in the world each sent about 1400 a session for a handful of real moves. In content an NPC with no path at all to its target (e.g. starting off the navmesh) walks straight at it instead of dropping it; dropping it sent To Guard a Guardian's second wave wandering back around the tree. |
| **Stance** | NPCs draw their weapon when they pick up a target, once, and sheathe 2 s after losing their target, as retail (94 ToggleWeapon in the Copperbell Mines' first stretch, about one per pull). Until 2026-10-25 they drew it again 0.5 s after every action (523 in the same stretch), as NPCs had seemed to drop out of their stance after acting (2026-10-13); their ActionEffects then carried a player's lock (0.6) and swing 0, retail's NPC lock and swing now (below), which is the likeliest cause. If NPCs are seen sheathing between attacks again, that's where to look. Taking the fight up they draw, go into battle and then show their target, in that order in one tick (ActorControl 0 `[1, 1]`, 4 `[1]`, SetTarget: 34 of 34 in Bob's Recorder exports of the Praetorium, the Porta Decumana and The Ultimate Weapon's last battle); turning to someone else mid-fight they send SetTarget alone (15 of 15: the Porta Decumana's second boss turning to the Duty Support tank 1.03 s after the player pulled him). Until 2026-11-28 Kawari sent SetTarget first and all three at every change of target (`show_target_taken`; test `an_enemy_draws_before_it_shows_its_target_and_only_turns_after`). |
| **NPC ActionEffect** | Auto-attacks (the timeline's `autoattack_action_id`, 870, 872…) lock for 0.1 s (unless its `animation_locks` gives another: Leviathan's 1853 and 1857 carried 2.1, 233 of 233) and swing one of three ways at random (0, 1, 2), as retail's 547 in the Copperbell Mines; their other actions carry the lock retail sent for them, the same every use (`Timeline::animation_locks`: 2.1 for most bosses' attacks, 2.3–2.4 for some trash abilities, 1.1 for helpers' markers, 0.1 for the gigas casters' 968), else a player's (0.6, or 0.1 after a cast). 870 is slashing (0x71: every 870 hit there, six kinds of enemy), 872 blunt; 870 was a link to 872's script. |
| **NPC shouts** | An NPC shouts a line with some of its actions, as retail's did: ActorControl 73 `[line]` from it to everyone in range, in the same instant as the action's ActionEffect (`Timeline::shouts`, `action::npc_shout`). Retail's went through a list in order, one line per use, then said nothing (Into a Copper Hell's pugilist, BNpcBase 960: 1351 with its first Snap Punch, 1352 with its second, in all seven runs); Sastasha's captain (416) said 1350 with every use of 1000 (`repeat_last`). 26 actions of 22 BNpcBases are in their timelines, from Bob's Chronofoil captures (a capture's ActorControl 73s and the ActionEffects within 0.2 s of them, by the NPC's BNpcBase). The line is an index; the client has its text. The client queues ActorControl as opcode 0x2DF (`0x84a030` on 2026.11.03). |
| **A player's area heals and buffs** | Medica, Medica II, Succor and the like land on the caster and their party in range: players, and party bots and Duty Support's members (since 2026-11-10; only players counted, so Bob's Medica in the Stone Vigil healed him alone with his three party NPCs 1-13 yalms off, bundle 20261110-134029). |
| **Area results** | Everyone an area action lands on is shown in one packet with what it did to each: AoeEffect8 (636 bytes: ActionEffect's header, 64 bytes of effects per target slot at 42, the targets at 560, the packed aimed-at point at 624), as retail sends area actions that caught no one, several, or were aimed at the ground or at no one (animation target 0xE0000000 and the point then); one aimed at someone that caught one goes as ActionEffect1 (Copperbell Mines: 838 ActionEffect1 with one target, 172 AoeEffect8, 164 with none). Players' area actions (Medica on four) and NPCs' area attacks alike; each target shown gets its EffectResultBasic as the hit lands. Kawari used to show one target and send everyone else flying text (ActorControl 1541, which retail uses for damage over time ticks); only those past the eighth still get it. An NPC's area attack cast on itself shows the caster as the animation target. |
| **Health updates** | UpdateHpMpTp only when the numbers changed since the last one sent (`Instance::last_hp_mp`), and never for an enemy: retail's enemies' health reaches clients with the hits that change it (EffectResultBasic) and their StatusEffectList otherwise (a damage over time tick: ActorControl 1541, then the list carrying the HP). In the Copperbell Mines' first stretch retail sent 562 UpdateHpMpTp (the player's and the party NPCs'), Kawari 2,295, most repeating the last (the tank bot every half second). |
| **NPC statuses** | An NPC that gains a status from an action (its target, or the caster on itself) has its StatusEffectList sent as well as the EffectResult, as retail does on every gain and loss for party NPCs and enemies (618 lists from NPCs in the Duty Support run, 15 in Kawari's); losses already sent it. Without it a damage over time on an enemy or a party NPC's buff didn't show on its nameplate or in the party list. |
| **Casts and auto-attacks** | An NPC doesn't auto-attack in the tick it begins a cast (the auto-attack's own cast record replaced the cast's, so it went on walking, turning and swinging through the cast bar and its area landed facing wherever it had turned, not where the client drew it: Kottos, Bob's bundle of 2026-10-26). |
| **Placement** (`server/placement.rs`) | An NPC given `keep_near` (anchors and a distance, by the director, or a party bot's own: a ranged bot within 20 of the one it follows, the tank within 15 of the player) heads back towards the middle of its anchors whenever it's further than that from any of them, whatever it's fighting, until it's 3 yalms inside the distance (`RETURN_MARGIN`), and attacks again from there; and a chase after its target stops 3 yalms inside it too (`Placement::chase_goal`). A tank's spot across its target from the party (`opposite`) is taken only when it's that far inside its anchors' distance too: otherwise it went round, strayed, came back, and went round again every second, through its target (Kottos, 2026-10-26). Sent back to the middle and let chase as far as it liked, a ranged party NPC ran up, attacked, walked back two steps and ran up again, back and forth (Bob's Copperbell Mines bundles, 2026-10-25). One given `stand_behind` (a tank and a distance) goes to the spot that far beyond the enemy the tank is fighting, on the far side from the tank (out of the enemy's frontal cones), when that spot keeps it near its anchors and its own target is in reach from there; within 2.5 yalms counts as there. |
| **Pathing** | A new path starts from where the NPC actually is, and changing target drops the old path (no more 14–16 yalm jumps). When the navmesh doesn't reach the target, Detour returns a *partial* path (status `0x40000040`, success + partial, which used to be logged as an "Error in dtNavMeshQuery_findPath"): the NPC walks it and then straight on to the target, if that last stretch is at most 15 yalms (`MAX_OFF_MESH_GAP`), and in content however far. Before, it stopped at the edge for good, out of range (To Guard a Guardian's allies stuck 9 yalms from two Ixali, so the battle never ended, 2026-10-16 bundle). |
| **Walking on the collision** | Every step an NPC takes (enemies, bots, pets, Party NPCs, wandering and chasing alike) goes over the zone's collision as a player's would (`collision.rs`, `Collision::walk`): the floor under it (not the straight line between two corners of its path, which went through hills and over dips), up steps no higher than RecastNavimesh's AgentMaxClimb, stopped by a wall (rays at a body's height over the step, its AgentRadius ahead) and sliding along it, and down off a ledge onto the floor below. Open-world enemies step down at most 3 yalms (`OPEN_WORLD_MAX_DROP`, a guess: retail's keep to their navmesh and don't throw themselves off cliffs after you); bots, pets and everyone in duties step down as far as their path goes down and 3 yalms more (`path_max_drop`, `PATH_DROP_MARGIN`; since 2026-11-02: before, as far as a player can, so in Haukke Manor the tank bot and three enemies cutting a corner of their path stepped into a sunken space with no railing in Kawari's collision and on down to the cellar, 18.8 yalms under the player, where no one went in four retail runs). A step cut short leaves the NPC where it stopped, and its path goes on from there; one held up by a wall (or a drop) for 2 s (`NPC_WALL_PATIENCE_TICKS`, as party bots' `WALL_PATIENCE`) walks on along its path, and the server logs where; never through a gimmick the director put up (a sealed room's wall, a door it shows as locked: `Walk::sealed`, since 2026-11-02, as for bots), and since Bob's Haukke Manor bundle 20261103-051833 not past one either (held up by the wall beside a shut door, it went on through the door: `Collision::crosses_sealed`), and only onto a floor no deeper than it would step down (`past_a_wall`: put on its path's height over a hole, it sank to the floor below the next tick, and bots and enemies walked on past a shelf by Haukke Manor's sunken space and on down to the cellar). Since 2026-11-01 that's every NPC, open-world enemies too: retail's server walks them on its navmesh alone, and a Ziz in the North Shroud stood 8.5 yalms short of the player it was after, never attacking, for as long as he watched (Bob's bundle 20261101-215226); out there a path keeps to the navmesh but for at most its last 15 yalms (`MAX_OFF_MESH_GAP`) (Yda stood 16 yalms from Brotherly Love's beast for the rest of the fight: her path ended where the navmesh did, the rest went straight, and a wall stopped every step; with the path never used up she never planned another. Bob's bundles 20261030-110117 and -110334). The collision is every mesh the navmesh is built from, kept as triangles in a 2-yalm grid, and since 2026-11-02 (collision version 4) the simple shapes too, and (version 5) a door standing open without its closed door (a door's shared group placed `Open` leaves out its collision boxes: Haukke Manor's open doors were shut in Kawari's collision and navmesh, a box 4.6 yalms across and 10.5 high in each doorway, so bots stopped at them and paths through them went nowhere): a BgPart whose collision is an analytic collider (a box, cylinder, sphere or plane: its bounds give its size and middle, then its own transform, then the BgPart's, as vnavmesh places them; 569 of Haukke Manor's 1199 BgParts with collision, among them the invisible walls by its sunken space) and a collision box of those shapes (before, boxes only; every zone's navmesh and collision are made again the first time it's entered): `kawari-navimesh` writes it beside the navmesh (`<navmesh>.col`), and an instance whose navmesh has none has both made again in the background (one generator per zone, however many instances), keeping to the navmesh's floor until then. Since 2026-11-10 the navmesh uses Detour's 64-bit polygon references (recastnavigation-sys' `detour_large_nav_meshes`; the file starts with `KNV64`, collision version 6): with 32-bit ones a navmesh holds at most 2^22 tiles times the most polygons in a tile (each rounded up to a power of two), and Coerthas Central Highlands' went over it (most likely since it was made again with the simple shapes, 2026-11-02), so Detour wouldn't take it and the world server panicked as Bob logged in there (his log of 2026-11-10). A navmesh Detour won't take is now left out with a warning saying why (no paths there) instead of a panic, and `kawari-navimesh` logs an error when the one it made won't be taken. Older navmesh files aren't read, so every zone's navmesh and collision are made again on its first entry (until then NPCs there have no navmesh paths). From Bob's Copperbell Mines bundle of 2026-10-26 (bots through the air off a ledge, and up its cliff). The shared groups an event object controls (barriers, doors, boss-room walls) are gimmicks in it: left out of the navmesh, and gone from an instance's collision while their object is hidden there ([Party bots: gimmicks](party-bots.md)). |
| **Hurt, an enemy fights back; cut off, it goes round by its player's way** (2026-12-10) | Bob's marks in Western La Noscea during The Gift of Eternity (1359, server capture zone-1796928844): "enemies not aggrosing when attacked a complete regression of basic enemy havior", "enemy didn't attack just stayed in place as I killed them", "another enemy behavior breaking when fighting enemy spawns". Two things. An open-world enemy that couldn't get to someone left them alone for `UNREACHABLE_FOR` (60 s) even while they hit it: 3957875862 lost him while he flew and took his Aero 30 s later without a move. Now one hurt since it gave up fights again (`still_left_alone`: its HP under what it had then). And chasers in that corner of the zone stopped "as near as the navmesh goes", 4-6 yalms short of him with a wall in the collision between (the server's log: the ambush's guard 1974890513, the second ambush's two, all three of the third's), and stood there being killed. A bot already went round by the way its leader walked (`by_the_footsteps`); now every player's footsteps are kept (`party_bot::record_footstep`, called for each player every tick) and an enemy chasing a player goes round by theirs: the ground the client let them cross. Test `an_enemy_hurt_by_whom_it_left_alone_fights_back`. Whether the footsteps get those three past their wall isn't known here (the zone's collision isn't in the test environment). |
| **A duty without a navmesh** (2026-12-10) | `npc_behavior` did nothing in an instance with no navmesh, so a duty entered before its navmesh was made, or one `kawari-navimesh` couldn't make, stood still: Bob's first run of The Whorleater (Hard) (server capture zone-1796928844, his mark "this fight is well and thuroughly broken like nothing before"). The barge's level (o1fa) has no `collision/list.pcb`, `kawari-navimesh` panicked on it (`FileNotFound`), and from the pull Leviathan cast nothing and the seven bots stood where they'd walked, for the 50 s until he left. Now a duty's NPCs act without a navmesh (`runs_without_navmesh`: any ContentFinderCondition), their paths straight there (`Navmesh::find_path`, `find_wander_position` and `nearest_point` are safe without one); the open world's stand still as before. `kawari-navimesh` builds a level with no list.pcb from its layers alone (warning "No terrain collision list"), and gives up with an error only when there's no collision at all. Tests `without_a_navmesh_a_path_goes_straight_there`, `a_duty_fights_on_without_a_navmesh`. Whether the barge's navmesh comes out whole isn't known here (the game's files aren't in the test environment): the world server logs it as it's made on the next entry. |
| **A territory's own navmesh and collision** (2026-11-14) | `kawari-navimesh` builds from the layers of the territory's own layer set only (the ones its client shows and the server spawns from), and a territory whose level other territories share keeps its own file (`l1f1.t309.nvm` beside its `.col`; `zone.rs` `territory_navmesh_path`). Before, a level had one file built from **every** layer of it, so each territory had the walls of the others' set pieces: Mor Dhona's level (`l1f1`) serves 156 and the quest battles' copies 299, 300, 305, 308, 309 and 315. In Every Little Thing She Does Is Magitek (309) the lancer sent after the reaper took a path west, then 17 yalms south, and stopped at a wall; the boss was "held up by a wall" twice crossing ground Bob walked over (his marks of 2026-11-14, read through the harness); retail's lancer ran the 35 yalms straight in three runs. On Bob's server the same day (`aadc9e3`, read through the harness): 156's own is 680,274 collision triangles and 309's 664,459, where the level's old file had 684,306, with "20 layers outside the territory's layer set left out" of each; each took about 30 s to make. So the territories do differ, by 15,815 triangles between those two; which of them stood in the lancer's way isn't known (the game's files aren't in the test environment). That run began on the old file: 309's own was loaded 32 s into the battle, and the lancer then came 12 yalms back towards the reaper and stopped at the foot of the bank it stands on (the next row). Until a territory's own file is made (the first time it's entered, in the background) the level's old file stands in (`shared_navimesh_path`); the old files are then unused. A territory alone on its level keeps its file as it is, and is built the new way only when it's made again. |
| **Up a bank the navmesh has ground on** (2026-11-14) | A walker held up at a wall for `NPC_WALL_PATIENCE_TICKS` went on only where the collision had a floor to step onto (`past_a_wall`). The collision has no floor on a bank steeper than the zone's slope limit (and takes it for a wall); Recast makes ground of one where each cell is no more than a step over the last, so the navmesh (retail's and Kawari's) leads up it. Now, with no such floor, it goes on to the navmesh's ground at its path's next point (`Navmesh::ground_under`), unless a gimmick the director put up is between, it's more than 4 yalms up (`NAVMESH_RISE`) or deeper than its drop (`up_the_navmesh`). In Every Little Thing She Does Is Magitek the reaper stands on a rise (y 3.3; the enemies start at -0.3): retail's lancer ran up its bank in three runs ((-88.0, 1.1, -628.4) to (-86.8, 2.5, -628.7) in one move), Kawari's stood at the foot of it at (-80.7, 1.7, -638.1), "no floor it would step onto", and was the only one of the six with a reason to go up (Bob: "he is the only one doing it"). It still waits the 2 s of patience at the foot first, where retail's didn't stop. Test: `a_walker_goes_up_a_bank_only_the_navmesh_has_ground_on`. |
| **Link families are pulled together** (2026-11-23) | An enemy of a link family (SpawnNpc's `link_family`, from the zone's data; the client draws lines between them) joins the nearest of its family fighting within the family's `link_range`, on its target, while fewer than the first and `max_links` others are fighting (`npc_behavior::link_target`, beside a room's pull-together). Retail's two families by Castrum Meridianum's first boss each went for the party at one moment (capture 281f92fb); Kawari's had to be pulled one by one (Bob's marks of 2026-11-23). |
| **No walking through a wall the navmesh goes round** (2026-11-22) | A walker held up by a wall (`NPC_WALL_PATIENCE_TICKS`, a bot's `WALL_PATIENCE`) goes on past it only where the navmesh joins the two sides directly: its path from here to there ends there and is no longer than twice the distance and 2 yalms (`npc_behavior::navmesh_lets_past`, `joins_directly`), a wall in the collision the navmesh doesn't have. One the navmesh goes round (an arena's side) or keeps apart stops it for good. Where the navmesh doesn't reach (a path's tail past its end, Yda's in Brotherly Love) it goes on as before. Bob's run of Castrum Meridianum, 2026-11-22: three bots dodging out of the Magitek Vanguard F-1's ring walked through its arena's east side, and it followed them out. |
| **Round the end of a wall** (2026-11-24) | A walker stopped head-on by a wall it doesn't get past (an enemy after `NPC_WALL_PATIENCE_TICKS`, a bot at once where the navmesh goes round it or there's no ground to go on to) stood there for good. It now steps round the wall's end as a player does: sideways steps of up to 1.5 yalms at 35°, 70°, 105° and 140° either side of its way, each over the collision, the first angle with one that gets at least half its length taking the step that ends nearest where it was going, and never past a gimmick the director put up (`Collision::round_the_corner`; `npc_behavior.rs`, `walk_like_a_player`). Bob's marks of 2026-11-24 in the Praetorium: bots and enemies stood at its walls ("ally player bots are completely borked in this area"). Test `a_walker_stopped_head_on_steps_round_the_end_of_a_wall`. |
| **Over a bump** (2026-11-26) | A party bot stopped only low (`Walk::low`: in the way at the climb's 0.1 over its feet, not at 1.4) by something that isn't a gimmick, where the navmesh's path goes straight on (`navmesh_lets_past`), goes on at once instead of after `WALL_PATIENCE`: a player steps over it. The Praetorium's rubble outside its blasted wall held the bots 2-3 s at each piece, about 10 s in all (Bob's mark and screenshot; the log's holds at (244.5, 156.1, -37.3)). Enemies still wait their `NPC_WALL_PATIENCE_TICKS`. Test `a_bump_stops_a_walk_as_low`. |
| **Not straight on through a wall** (2026-11-24) | In a duty, a path the navmesh can't finish (Detour's partial path: no way there on it) went straight on from where it stopped, however far (`MAX_OFF_MESH_GAP` is endless in content, for the arenas' holes): through a wall, forever. Bob's mark in the Praetorium, "Orra Fenra never cleared the exit of the walkway and is now broken": the tank bot and an enemy, 7 yalms apart with a wall between, walked at each other for two minutes. Now the straight stretch is taken only where the collision lets a walker walk it to within 2 yalms (`straight_on`); otherwise it goes as near as the navmesh goes and stands there, and a party bot goes round the way its player walked ([Party bots](party-bots.md), `by_the_footsteps`). `Navmesh::find_path` says whether the navmesh's path falls short. Test `a_bot_cut_off_from_its_foe_goes_round_the_way_its_player_walked`. |
| **A dodge stays in the room** (2026-11-25) | A party bot's way out of an area attack was checked with a path that goes straight on from where the navmesh stops, so a spot beyond a boss room's walls passed for reachable, and the bots ran out through the Praetorium's first boss's walls from his attack on everyone (Bob's mark, "the bots just walked outside the arena to avoid an unavoidable attack"). Now only a way along the navmesh all the way, through no gimmick the director has up (`party_bot::dodge_way`); the Praetorium's bosses have floors from retail's runs ([Party bots](party-bots.md)). |
| **A circle round someone follows them** (2026-11-25) | An NPC's circle (or ring) cast naming one of the party, not placed on the ground or round the caster, is centred where they are when it goes off, as the client draws it following them; it was where they stood as it began. The bots' dangers follow it too (`dodge::Danger::follows`). Retail's Prototype Laser Beta (the Praetorium's 28472, on each of the party) and Bob's mark of 2026-11-25 ("follows the players making it unavoidable"). `npc_behavior::area_centre`, `cast_follows`; `NpcCast::target`. Test `a_circle_round_someone_follows_them`. |
| **A timeline's action needs its target in range** (2026-11-14) | A pull-relative timeline (`from_pull`) used every action on its second "whether in reach or not". An action on someone else now needs them within the action's own range (the Action sheet's, edge to edge of the two hitboxes, plus a yalm; -1 is a weapon's 3 yalms; 0, centred on its user, has none) and in sight; otherwise it's left out (`out_of_action_range`). Not for one with its own `reach` (the NPC walks there first) or one it walked into reach for. The same lancer, kept 33 yalms from the reaper, used its range-3 weaponskills on it from there, facing the wall ("Eques is attacking something but he's facing the wall?"); retail's used all of them from 4.5 yalms. Test: `a_timeline_action_needs_whom_it_s_for_in_its_range_and_sight`. |
| **Joining the enemy list** | As an enemy puts a player on its enmity list, the player is sent ActorControl 503 from themselves: `[n, the enemy]`, n counting from 0 as the player arrives in a zone and going round after 25 (`ActorControlCategory::EnemyListJoin`, upstream's `Unk503`; `enemy_list_joins` in `server/mod.rs`, from the HaterList's newcomers, sent before it). Retail's 5,384 in Bob's and Connor's Chronofoil captures: 1.15 s after the player's first hit on an enemy (as the hit's result lands), or as an enemy turns on them, always before the HaterList that has it; the count restarts with every ZoneInit and went 25 to 0 82 times. What the client does with it isn't known. Found going over Escape from Castrum Centri's battle, 2026-11-14. Test `each_enemy_that_joins_the_list_is_numbered`. |
| **A thaumaturge NPC's Thunderhead** | NPCs of ClassJob 7 (Papalymo, imperial signifers, the open world's thaumaturges) gain status 3870 as a spell puts them into Astral Fire or Umbral Ice and lose it to a Thunder, as a Black Mage does; they have no job gauge, so their element is kept by the instance (`server/thunderhead.rs`, called as an action goes off; party bots keep their gauge's). Fire (141) and Fire II (147) start Astral Fire from nothing and keep it, and under Umbral Ice only end it; Blizzard (142) and Blizzard II (146) the other way round; Fire III (152) and Blizzard III (154) go to their element from anything; Transpose (149) swaps. Entering an element gives Thunderhead (GainEffect 3870, no parameter, no time limit, sent again when it's already there); Thunder (144), Thunder III (153) and Thunder II (7447) take it away. From 8,637 of their spells in the captures, 8,589 of which this gets right (the rest mostly an element that had run out, which isn't kept). Tests in `thunderhead.rs`. |
| **A pet comes into view** | A summoned pet spawns unseen (display flags 0x40028) and is brought into view 0.8 s later: Appear with timeline 142 and SetTargetable, its display flags cleared for whoever sees it spawn after (`PET_APPEARS_AFTER`, `PET_APPEAR_TIMELINE`; `PendingAppearance` takes an actor for one with no layout ID). Retail's 338 summonings of the five pets (BNpcBases 13498 to 13502): 0.58 to 0.98 s, median 0.8; a pet already out when someone arrives spawned with no flags. Test `a_summoned_pet_comes_into_view`. |
| **Line of sight** | An NPC (enemy, bot, pet) acts on whom it's after only where it sees them, on the zone's collision (`Collision::sees`, `npc_behavior::in_sight`): a straight line between the two at 1.5 yalms over their feet (`LINE_OF_SIGHT_HEIGHT`, a guess) that no wall, floor or ceiling of the collision crosses, nor a gimmick the director put up (one it hasn't touched doesn't count: some aren't solid for players). Out of sight it isn't in reach: it walks on towards them along its path until it sees them (a caster comes round the corner after a player who broke its line, as retail's do), and doesn't auto-attack, cast or use its timeline's actions on them. Party bots' own choices too: a heal on someone it can't see, the tank's ranged pull, a Party NPC's kit (provoke, attacks) wait until it does. Areas need no sight (they reach 5 yalms up and down, `AREA_HALF_HEIGHT`). Without a collision (not made yet) everyone sees everyone. From Bob's Haukke Manor bundles 20261103-051638 and -051833 (bots and enemies attacking through walls). |
| **Facing** | An NPC's attack around or in front of itself (a timeline's `itself`) faces its target as it begins, and every NPC hit goes out facing the way its cast was aimed (`NpcCast::rotation`): it doesn't turn for 0.6 s after a cast ends (`KEEP_CAST_FACING`; an auto-attack's swing doesn't hold it), and the ActionEffect or AoeEffect carries the cast's facing. From Kottos' Colossal Slam and Catapult (Bob's bundle of 2026-10-26, [Dungeons](dungeons.md#the-copperbell-mines)). An NPC's cast keeps its facing to the end even if another action begins the tick it goes off (a timeline point due then; its record replaced the cast's, and the hit went the new action's way while the omen had shown the other: The Lominsan Way's Rive, Bob's bundle 20261104-190047): the hit takes the cast's request's facing then (`own_cast` in `action.rs`). |
| **Leaps** | An NPC action in `NPC_LEAPS` lands its user beside its target when retail's did (`SnapNextMove`, then an ActorMove): the Duty Support Marauder's 29291, 0.58 s after the hit ([Party NPCs](party-npcs.md)). Since 2026-12-27 X'rhun's 7877 too (0.45 s, a yalm short: nine of nine); each has its own time and distance. |
| **Path ends off the navmesh** | Someone by a wall or at a cliff's edge is off the navmesh (it's kept an NPC's width from both), and a path from or to them failed outright when no navmesh was within 2 yalms ("start poly: 0" / "end poly: 0", 40 in a minute of that bundle), so the walker went straight there. A path's ends now look for the navmesh within 2, then 6, then 15 yalms (`PATH_END_SEARCH`). |
| **Wandering** | Idle open-world NPCs walk to a random navmesh spot within 6 yalms of home (5 before 2026-12-31: every spot one stood at in any capture lies in a circle of 6) after a pause of 20–30 s (`MOB_WANDER_TIME` + up to `MOB_WANDER_JITTER`; before, every 10 s). Measured on retail (Western, Central, Eastern, Southern and Northern Thanalan and Mor Dhona, Bob's Chronofoil captures of 2026-10-18 and 19 with the older ones): of 1862 monsters seen idle for a minute or more, 1336 wandered, pausing a median 24 s (10–90 %: 15–29 s) and straying a median 6 yalms (90 % within 9) from where they were first seen, hostile or not; the rest stood still. Some kinds never move (the Brass Blade and Flame guards, bases 791–798; Mor Dhona's 1776–1778; a dozen others), others stand at some spots and wander at others, so a drop-in battle NPC can say `"stationary": true` (`Zone::stationary_npcs`; every open-world drop-in recounted from all 88 captures on 2026-12-29, `questkit chronofoil --stationary`: 212 more spots stand, 39 wander that stood). **A guard (character data flag 0x4) always stands**, whatever its drop-in says (`npc_behavior::stands_at_post`): of 871 sightings none set off from its post but to fight, one of the Central Shroud's Wood Wailers (layout 3869509) for 942 s, whose drop-in had no `stationary` at all (Bob's marks of 2026-12-29, "he was standing guard but seems he is set to wonder aimlessly"). The first count had 257 spots in the six zones' drop-ins, the ones seen idle a minute or more without moving, and the unseen spots of kinds that never moved in two or more sightings. Sightings where it fought don't count (guards attack monsters that stray near them: the Brass Blade by Horizon's gate, layout 4057563, only ever moved fighting). Spots seen wandering, or never seen, wander. Arriving ends the walk: within half a yalm of the spot (`ARRIVE_DISTANCE`), or once the path there is only where it stands. A spot off the navmesh (spawn points by a wall, where the mesh is eroded) gives a path that starts at the nearest navmesh point and comes back, so a walk that only ended on an empty path went out and back every half second forever (56 of 69 moving NPCs in Bob's 2026-10-20 bundle, after a minute or two of wandering); spots `find_wander_position` cuts short are put on the nearest navmesh point. Checked with Kawari's own NPC behaviour on a Recast test mesh for ten simulated minutes: three NPCs (one with its home just off the mesh) walk 65–101 ticks of 1200, no back-and-forth, within 5 yalms of home; the build before looped on 993–1156 ticks. (Before that, the walk only ended Detour's path to where an NPC already is is that one point, so before 2026-10-19 the spot was kept, re-planned forever, and every NPC wandered once and then stood still, walking on the spot after a chase). Detour can give a point anywhere on a polygon touching the circle (open ground has big ones: 17 yalms on a flat test mesh), so `find_wander_position` tries four times for one within 5 yalms and otherwise cuts the way to the last short. A step that goes nowhere keeps the NPC's facing (it used to turn north at the start and end of every walk), and nothing is sent until it has moved: a walk's first ActorMove is a step, as retail's is (one that only turned it where it stood, and one at the end on the spot it had reached, made the client play a step on the spot: the looping walk of Bob's 2026-10-20 bundle), and an NPC standing in range of who it's after drops its path, so it sets off from where it stands instead of jumping back and forth along the old one. A walk to a spot also ends when the new path's end is no nearer the spot (0.1 yalms) than where the NPC stands, which is as near as the navmesh goes: by a spot off the mesh each of two points' paths ended at the other one, and a level 6 pugil in Middle La Noscea (layout 3929730) stepped between them, 0.75 yalms apart, every half second for 16 minutes (Bob's 2026-10-21 bundle). An NPC whose home isn't on the navmesh, or that can't path to its spot, stands still; the world server logs the first five of those per zone (`NPC <layout> can't wander from ...`). Without a navmesh for the zone no NPC moves or fights at all (`Navimesh path is not set` / `Failed to read ...nvm` at load). Duties' NPCs never wander. |
| **Wandering and paths in a duty** | (2026-12-31) A dungeon's enemies walk about too, or go round a path (a drop-in's `wanders` and `patrol`, [Dungeons](dungeons.md#how-a-dungeons-enemies-walk-about-2026-12-31)). The same count puts the open world's spawns at their homes: 2883 in seventeen zones were where a capture first saw them, up to 6 yalms off, and are now in the middle of every spot they stood at (twenty at the least; the rest keep their place), and three of the Central Shroud's go round a path (`questkit idle-walks --open-world`). |
| **Aggro** | Aggressive enemies notice players within 11 yalms all round (`AGGRO_PROXIMITY`) or within 15 yalms in a ±45° cone in front of them (`AGGRO_RANGE`), while idle *or* wandering, and ignore players 9+ levels above them (`AGGRO_LEVEL_GAP`). From Bob's captures: 98 enemies came at him on their own from 2–18 yalms (median 9); the far ones (12–18) all faced him, every one from behind was within about 11; they still did at 7–8 levels below him (8 of 41 close passes), never at 9+ (0 of 154). Only whom they can see (`npc_behavior::in_sight`, the instance's collision at eye height): not through a wall, a floor, or a door the director keeps shut (since 2026-11-07: the Stone Vigil's 1466 behind the shut way on from its second boss's room noticed Bob at the door, 11 yalms off, and the bots spent the boss fight trying to reach it, his bundle 20261107-221820). Never anyone who can't be targeted (`npc_behavior::unnoticed`: DisplayFlag 0x8 in their spawn, or made so by a director's `set_targetable`; since 2026-11-11: the Howling Eye's Garuda went for a monolith, display flags 0x40208, as soon as she was out, Bob's bundle 20261111-125206; retail's chose a player or a Duty Support member every time in three runs). Such an NPC is still hit by area attacks, and a director's `set_hate` still sets an enemy on it (the razor plumes go for the monoliths, as retail's did.) (Retail's assist, idle enemies of the same kind within about 4–14 yalms joining when one is hit, isn't done.) |
| **Leashing** | Chased more than 40 yalms from spawn (`LEASH_DISTANCE`; retail gave up at 34–45, median 39, after 7–20 s, home 7–9 s later at a run), or once the one it's after is that far from its spawn and it hasn't reached them for 7 s (`GIVE_UP_UNREACHED_TICKS`: out of reach, no attack; retail's shortest chase before giving up), an enemy drops all enmity, regenerates on the way (10 % a tick; it used to heal to full at once) and walks home ignoring everyone until within 3 yalms. Enemies wander around their spawn, **only out in the world**: in content NPCs stand where they're put until something starts them (To Guard a Guardian's masked mage walked off while waiting to be hit). (The second rule is for enemies with no navmesh path to the player: they never moved, so never leashed, and kept the player in combat anywhere in the zone, 2026-10-16 bundle. Until 2026-10-22 it applied at once: a Qiqirn Eggdigger hit by Kuina from 10 yalms, 41 from its home, gave up every time it was hit and stood still, Bob's 2026-10-22 bundle.) **Only out in the world**: enemies in content (a quest battle, a duty) never leash. In To Guard a Guardian the second wave's lostwings, sent the long way round after Miraudont, leashed at full health, and back home picked up a background guard instead, which they could never kill. |
| **Claim** (`server/first_attack.rs`) | The first to attack an actor claims it: FirstAttack (374 on 7.57, 16 bytes: kind u32, 0, the claimer's ID u32, 0) goes to everyone nearby with the attacked actor as its source, just before the action's EffectResult, when it first takes damage or a miss: an enemy from a player or an allied NPC, a player from an enemy. It stays with the first attacker until they're gone (dead or left). Cleared (kind 0, no ID) for an enemy that gives up a chase and for a player whose fight is over (as InCombat goes; on retail 0 to 3 s after their enemy list empties). The claimer is also CommonSpawn's `combat_tagger_id`, so others see it when the actor spawns for them. From Bob's Chronofoil captures (2026-10-14 to 17): about 1,100 of them in the Central Shroud and Thanalan, every set one right before the target's EffectResult. Kawari never sent it before. |
| **In combat** | While any enemy has a player on its enmity list (the HaterList; since 2026-10-25 really its list, so a healer or damage dealer stays in combat while the tank holds the enemy, as on retail, where before they left combat and regenerated at the resting rate), the server sets the player's **InCombat** condition (wire bit 1, client condition 26), as retail does, and clears it when none do. The client then refuses Teleport, Return, mounting and talking to NPCs itself. Natural HP/MP regeneration waits for it to clear. Before this the server never set it, so the client let players teleport with enemies still after them. Zoning clears it (and Casting): no one arrives anywhere fighting, and the new zone's enemies set it again if any are after them. Until 2026-11-10 it came out of a lost quest battle still set, as the server's copy of a player's conditions started empty in each zone (so the tick there never saw anything to clear): out in Coerthas the client refused to change gear (or teleport, or mount), with no enemy about (Bob's bundle 20261110-095652). The server's copy now keeps what the connection told it as they zoned in. |
| **Area shapes** | One shape per area action, from the Action sheet as the client draws its marker (`ActionInfo::area_shape`), used for hitting and for the bots' dodging alike (`in_area`): CastType 2 a circle (on its target with a range, else around the caster), 5 around the caster, 7 on the ground where it was aimed, 3 and 13 cones (the angle from the omen, `gl_fan090` = 90°), 4, 8 and 12 lines (`XAxisModifier` wide), **10 donuts** (the hole from the omen, `gl_sircle_4010bf` = 10 of 40, a quarter; half when the omen doesn't say, logged). Where the omen says nothing, a cone's angle and a ring's hole are what was recorded on retail (`resources/data/action_areas.json`), then Boss Mod's (`resources/data/public_action_areas.json`, since 2026-11-10: 838 cones and 231 rings from its modules, its guesses left out, made by `questkit sources --server-data`; `GameData::public_cone_angle`, `public_donut_hole`), then 90 degrees and half. Boss Mod's cones against Bob's captures (`questkit chronofoil --areas`, 2026-11-10): 29 of them were used by enemies there, and of 233 hits one stood outside half the angle by more than 10 degrees (a 120-degree 657, one hit 98 degrees off: the others within 7), the furthest of each otherwise inside (60-degree cones 16-30 degrees off, 90s up to 45.5, 120s up to 57), **11 crosses** (two lines through the caster, its way and across). **Which shapes start at the caster's hitbox** (since 2026-11-18, `ActionInfo::reaches_from_hitbox`, `area_hitbox`): a cone (CastType 3), a line (4), a circle round its user (5) and a charge (8) reach from the edge of its hitbox; a circle (2), a donut (10), a cross (11), the other line (12) and the other cone (13) from its middle, as Boss Mod reads the sheet (`range N+R` against `range N`). Until then everything round the caster had its hitbox added, so Cape Westwind's boss's 7-yalm circle (28871, CastType 2, hitbox 1.5) reached 8.5 and with the half yalm below, 9: retail's missed players standing 7.1 off, and its 14-yalm one (28877) at 14.1 (test `an_area_is_its_markers_size`). A cone's width is taken from the caster's middle all the way in: standing against a big enemy's side or back, inside its hitbox, is out of its cone (since 2026-11-10: Kawari caught everyone inside the hitbox, so the Stone Vigil's 1463 hit the player with 518 at 115-167 degrees off and Chudo-Yudo's Swinge killed them 75 degrees off at 2.7 yalms, Bob's bundle 20261110-134659; on retail nobody that far off either's facing was hit at 3.3-5.7 yalms, eleven times in Chronofoil captures 1cefedf4 and 341808b0). the hitbox is retail's where Kawari Recorder measured it (`hitbox_radius`), else **its model's** (`GameData::npc_hitbox_radius`): at startup the server tries four ways of reading it (ModelChara or ModelSkeleton's Radius, by BNpcBase's Scale or not) against the hitboxes Recorder measured, uses the one that matches most of them, and logs how many each matched; none matching most, none. Before (Bob's Copperbell Mines bundle of 2026-10-26) donuts and crosses had no shape (they hit nobody and nobody dodged them: the Thaumaturge stood in a donut unharmed), and the Copperbell bosses had no hitbox, so their circles and cones were a giant's hitbox smaller than drawn and bots stepped out to spots still inside what the player saw. |
| **Area attacks** | Cones, circles and lines from the Action sheet (`CastType`, `EffectRange`, `XAxisModifier`; cone angle from the omen, e.g. `gl_fan090` = 90°; see Area shapes). Aimed where the target was and the way the enemy faced when the cast started; the enemy stands still while casting; ground-targeted omens show where the target stood. They land only on players still inside when the cast ends, **to the marker's edge and no further** (`AREA_EDGE_REACH`, 0, since 2026-11-18). It was half a yalm past it (taken to be the player's hitbox; a whole yalm before that), which retail doesn't give: of 234 circles round their caster that missed Bob or Connor standing still (every such cast in the 31 Chronofoil captures at hand, shapes by Boss Mod's reading of the sheet; `/tmp` scan `margin.py`) the nearest were 0.10, 0.10, 0.11 and 0.13 yalms outside, and of 184 lines 0.05, 0.05 and 0.07 from the side, while no hit on someone standing still was outside at all. At Cape Westwind Bob was hit by a 7-yalm circle at 7.2 and 7.4 yalms and by a line 5 wide at 2.7, 2.8 and 3.0 from its middle, where retail's players step 2.7 aside or 7.1 out and are missed every time (2026-11-18: "the combat mechanics is just wrong"). Party bots still keep half a yalm and their margin beyond a marker when they dodge (`dodge.rs`). And no more than 5 yalms above or below its middle (`AREA_HALF_HEIGHT`, since 2026-11-02: the shapes were flat, and a 276's 29776 in Haukke Manor's cellar caught the player on the floor above, 18.8 yalms up; retail's area attacks never hit anyone more than 1.71 yalms above or below in 674 hits of Bob's captures with fresh positions, and 5 is a guess above that), each getting their own roll (damage, variance, miss/parry/crit, statuses). The ActionEffect packet still shows only the main target (only the one-target opcode is known). An NPC's area attack lands on everyone inside it its battalion is at war with, whichever side they're on (since 2026-11-10; it was its target's side: players and NPCs that aren't hostile, or the other way round. In the Eyes of Gods and Men's wyvern, battalion 5, at war with both sides, caught the boss and its adds as well as the player and the allies on retail, 1308-2642 off the boss in each of three runs; Kawari's only the player's side, Bob's bundle 20261110-102239), NPCs only when the caster's timeline has an `npcs` recorded amount for it; each one caught is rolled as its own kind of target (its recorded amount, or for a player without one the NPC's usual scale) and NPCs caught gain enmity on the attacker (the blanga's Terror Eye hit the allies by you on retail, QB 38). Before 2026-10-20 they only hit players, and only when aimed at one. **An NPC's area heal** aimed at one of its own side heals everyone of that side inside it the same way (since 2026-11-08: History Repeating's quest battle 86, whose 1070 healed three of its side at once in Bob's Chronofoil capture 195176f8; it had healed only its target): each healed for the timeline's `npcs` amount ±5 % (`is_heal_on_target`, `hit_area_bystander`). Its Regen (a heal over time) ticks only on the one it was aimed at; the others get the status alone. **Nothing lands on the dead** but a raise's offer (148): someone already at 0 HP as an action lands (who fell during its cast) takes no heal, damage or status from it (`action::keep_for_the_dead`, since 2026-11-11: quest battle 86's 1070 healed a corpse in Bob's bundle 20261111-072219; retail's never healed one in captures d7993cf0, 195176f8 and 0d10bf45). Test `nothing_but_a_raise_lands_on_the_dead`. **Shelter**: an area attack listed in `action_areas.json`'s `sheltered_by` spares whoever a living NPC of the given BNpcBase stands in front of, within its `radius` of the line from the caster to them (since 2026-11-08: the Howling Eye's Mistral Shriek and its monoliths, see [Dungeons](dungeons.md#the-howling-eye)). |
| **Where a cast is aimed** | An NPC's ActorCast says where its attack is aimed, and the client draws the marker there: the spot its target stands on for one aimed at someone, its own for one on itself, and for one placed on the ground (CastType 7) the spot with no target (0xE0000000) (`npc_behavior::cast_aim`, both the timeline's casts and the director's `use_action`). 1,362 retail casts in Bob's Stone Vigil runs: the target's spot in 1,164 of 1,169 aimed at someone, 127 on the caster, 66 placed with no target. Before 2026-11-10 a placed cast named its target and the caster's own spot, so the last boss's markers showed in the middle of its room (Bob's bundle 20261110-182408). Test `a_cast_is_aimed_where_its_target_stands`. **Which of the three** is retail's for each action (since 2026-11-11, `npc_behavior::retail_cast_aim`, `resources/data/cast_aims.json`): every NPC cast of Bob's 124 Chronofoil captures counted by what its ActorCast named, 805 actions: 609 always on the caster, 97 always at no one, 99 always at someone, and only 120, 129 and 135 both ways (left out: they go at their target). An action not seen goes by its CastType as before. Kawari had aimed every cast at its target but the CastType 7 ones, so quest battle 86's lancers put Heartstopper (866) where the player stood, where retail's 437 casts of it named the lancer (Bob's bundle 20261111-072219). Test `an_npc_cast_is_aimed_as_retails_was`. **Since 2026-11-18** the table has the 31 captures at hand then as well (Bob's of 2026-11-16 and 17, Connor's thirteen: 199 more actions on the caster, 36 more at no one; `/tmp` counter `aims.py`, numbers only), and two more things from them. **The omen delay**: ActorCast's byte after the action's type was the same every time for an action and not 0 for eleven (`cast_aims.json`'s `omen_delay`, `npc_behavior::retail_omen_delay`): tenths of a second into the cast before the client draws the marker (55 for Cape Westwind's helpers' 28869, a 7.7 s cast; 20 for 28470, 28487, 28488 and 28787; 70 for 28658); Kawari sent 0, so those markers showed from the cast's start. **The landing**: an action retail cast at no one lands on no one too (AoeEffect8's animation target 0xE0000000), where a director's `actor_use_action` had given the helper itself and the server named it, an actor the client doesn't draw (Bob at Cape Westwind, 2026-11-18: "some of his AOE don't have effects"; `action::aimed_at_someone`). Both in the test `an_npc_cast_is_aimed_as_retails_was`. **Since 2026-11-21, where on the ground**: of the actions at no one, retail put 35 on the caster's own spot every time (`cast_aims.json`'s `ground_at_caster`, `npc_behavior::retail_ground_at_caster` and `cast_spot`: every cast of them in the 71 captures of the diagnostics' release, ActorCast's position within 0.5 yalms of the caster; scratch counter `/tmp/claude-0/gen/groundaim.py`, numbers only), the rest where someone stood (Cape Westwind's helpers' 28865, Castrum Meridianum's 29182 and 29184) or by a director (`aim_action`). Kawari aimed all of them at the caster's target, so Castrum Meridianum's 29174 (BNpcBase 14573, on itself in all five retail runs) was drawn 3 to 4 yalms off the caster (Bob's run of 2026-11-21: "not even attached to the enemy"). Every NPC cast goes through it (the timeline's, the rotation's, the director's `use_action`). Test `an_area_retail_put_on_its_caster_is_cast_there`. |
| **Attacks that take both sides** | (2026-12-31, `EffectsBuilder::on_both_sides`, `action::takes_this_side`.) An action whose script says `effects:on_both_sides()` lands on everyone who fights in its area, its user's own side too: the bombs of the Keeper of the Lake's gunship took 485 to 1199 off the party and 1458 to 1600 off eighteen of the enemies under them. The timeline's `recorded_amounts` give each side its own (`players`, `npcs`.) |
| **An attack evaded with a status** | (2026-12-06, `EffectsBuilder::evaded_with`, `action::evaded_effects`.) An action's script names a status (`effects:evaded_with(3709)`), and whoever has it when the action lands gets the action's own effect alone: no damage, no status, and they aren't counted among those it landed on. Their director hears half a second on (`onActionEvaded`), from the evader. Retail's Path Infernal duty: 51 of the helpers' attacks on a player with status 3709 (their duty action 33997's, 2.0 s), every result `[27]` alone, then ActorControl 1543 `[0]` from the player 0.9 s after (Bob's Chronofoil capture d9454551.) Unlike `action_spared_while` (the area passes them by) they stay in the result. `effects:heard()` has the director hear of an action it otherwise wouldn't: a helper's with no layout ID as it lands on players (`onActionLanded`, with the caster as its fifth argument), or a player's own (`onPlayerAction`.) Tests `a_dodged_attack_leaves_only_itself`, `a_script_hears_the_client_through_a_quick_time_event`. |
| **A charge's lane** | (2026-12-06, `ActionInfo::lane_to`.) An action of CastType 8 with no EffectRange (a charge) has no area of the sheet's own: cast by an NPC on itself with an aim (`director:aim_action`), it lands on everyone in the lane from the caster to there, XAxisModifier wide, and its ActorCast names the far end with no target, as retail's did (the Path Infernal's duty's helpers' 35038 and 35060, 20 wide: cast at the far wall, their results from the near one.) Since 2026-12-27 a charge at someone is the lane to them too, and hits those in its way (X'rhun's 7877, 4 wide, one of nine times on another, 1.6 yalms along it and 1.7 off.) A cast the director starts is placed where it's aimed for any action (`npc_use_action`): a leap's landing (35053 and its helpers'.) `cast_aims.json` has the duty's 69 casts (40 on the caster, 29 at no one, with five that have no bar) and the nine markers that show late (`omen_delay`: 2.1 to 12.1 s in.) Test `a_charge_s_lane_reaches_where_it_s_aimed`. |
| **An enemy takes Stun for less each time** | (2026-11-18, `server/resistance.rs`, `resources/data/status_resistance.json`.) Retail's answer to a player's status on an enemy, from every player action on an NPC in 26 of Bob's and Connor's Chronofoil captures: only Stun (2) was ever refused, 1,336 times (White Mage's Holy 1,323 of them), shown as **effect 55** with the status's ID where effect 14 would give it (`37 00 00 00 00 00 02 00`; `TargetEffectKind::StatusNoEffect`). **Fourteen kinds of enemy refuse it outright**, the first time included (`immune`: Cape Westwind's four, 59 of 59; Castrum Meridianum's bosses 14538 to 14540, 150 of 150; 14668 and others). **Every other takes it for the full time, half, a quarter, then not at all** (4, 2, 1 s, refused: 183 runs of Holy on 43 kinds). A use counts towards the next once it's 2.5 s old, so two Holys a recast apart often get the same time (1,090 of 1,138 uses fit; the 48 that don't were refused 2.4 to 2.5 s after a quarter). How long the refusing lasts wasn't seen to end (48.6 s after the last that took hold at the longest): forgotten after 60 s here, a guess. Kawari gave it in full every time, so Holy every 2.5 s held a pack still for as long as it was cast (Bob at Cape Westwind: the four stunned from 273 s to 307 s). The single-target path and players' area actions both go through `action::status_as_taken`; party members are never touched. Tests `stun_is_taken_for_less_each_time_and_then_not_at_all`, `some_enemies_refuse_stun_outright`, `an_enemy_takes_a_stun_as_retails_did`. Other statuses that hold an enemy (Sleep, Bind, Heavy) surely do the same on retail; none was used in the captures, so only Stun is in the table. **2026-11-19**: sixteen kinds refuse outright, with Castrum Meridianum's last boss (14542) and the Praetorium's last boss's four (14455), each of which refused its first and only one (Kawari Witness's `refuses:2` from Bob's captures deea324c and 6320ae56); deea324c's other 172 Holys on enemies went as the table says but three (refused 2.4 s after a quarter), and the longest refusing there was 39.5 s after the last that took hold (`stun-forget`), inside the 60 s. A refused one still does its damage: retail's packet for a Holy whose Stun was refused carries the damage (3), then 55 in the Stun's place, then 27 (Bob's capture 075f502a), and Kawari's the same, the damage taken before the status is looked at (Bob's mark of 2026-11-23, "is holy doing damage after it's stun is fully resisted": it is). **Heavy** (14) does nothing to X'rhun (6798): the hound's 7873 showed him "no effect" (55) all four times and gave both players theirs (captures 5f05f877 and df31880a); an area's others are asked too since 2026-12-27. |
| **A director's helper is beyond players' area actions** | (2026-11-18.) A held NPC (`hold_bnpc`) spawned without the HOSTILE character flag (retail's base 9020 and its like: battalion 4 as their boss, 44 HP, flags 1 where his are 3), and any NPC a director made untargetable, is left out of a player's area action (`action::beyond_area_actions`). Bob's Holy at Cape Westwind killed five of the boss's twelve helpers. Test `a_players_area_action_leaves_a_directors_helper_alone`. |
| **An NPC begins no cast before its last action is over** | (2026-12-29, `npc_behavior::own_action_over`, `Instance::npc_locks`, `QueuedTaskData::NpcActs`.) Retail's never did: of some 53,000 casts that came within 6 s of an action of the caster's own in the captures, with locks of 0.1 to 5.6 s, none began before the lock was over (to the server's turn, 0.05 to 0.09 s). To the client an action's effect ends whatever its user is casting, **the cast bar and the area on the ground with it**. A cast its director asks for while an action of the NPC's is on its way or its lock isn't over (the timeline's `animation_locks`, else 0.1) begins as that ends. Beroald's 9503 and 9507 (quest battle 157) began in the same instant as his 9502's effect, and Bob saw neither: "I got KO'd by the main man without any visual reason instantly". Test `an_npc_begins_no_cast_before_its_last_action_is_over` |
| **Nor before its step is over, and nothing of its own goes off in it** | (2026-12-29, after Bob's second run of 157; `Instance::npc_arrivals`, `begin_action`, `QueuedTaskData::NpcBegins`, `NpcCast::bar_left`.) Of 2,612 casts of retail's NPCs within 3 s of a step of theirs, 3 came in the same instant as one (all 34717's), and of 9,888 casts 16 had anything else of the caster's go off in them. Kawari's step, the cast and the swing went out in one tick: any cast now waits till the step is walked (its length at the ActorMove's speed, half a second at most), a swing goes out then too, and an action a director wants in the middle of a cast comes at its end. Until then only a rotation's casts waited (`begins_now`, a whole tick.) The cast's facing isn't the matter: retail's ActorCast turns the body by itself (2,561 casts with the NPC last seen facing 5° or more elsewhere had no ActorMove with them), and `face_for_cast` does no harm |
| **An NPC stands through its cast's animation lock** | (2026-11-18.) After an action it cast on itself (an area round or before it) lands, an NPC stays where it stands for the action's animation lock (the timeline's `animation_locks`; `action::stand_through_lock`, 1 s and more), still attacking: Cape Westwind's boss never moved sooner in four runs (2.2 s after 28868, 28871 and 28877, lock 2.1; 3.2 s after 28870 and 28876, 3.1; 5.2 s after 28878, 5.1). Not after an action without a cast, or one cast on someone else: the four who come for him moved within half a second of their 28884 to 28886 (lock 2.6), and he 0.6 s after his 28875 on the player. A timeline without `animation_locks` is as before. Test `an_npc_stands_through_its_actions_lock`. |
| **The archers' second shot** | (2026-12-29, `AutoAttackClock::second`.) An NPC that shoots the moment it takes someone on, with others like it, goes on by a clock of its own: the second comes anywhere between two times after the first (Master Musosai's four: 0.18 to 3.0 s, sixteen of sixteen), then every `every`. All four of ours shot together every 3 s. Test `the_archers_second_shots_are_their_own` |
| **Auto-attacks on retail's clock** | (2026-12-10, `Timeline::auto_attack`, `npc_behavior::{swing_in, start_auto_attack_clock, auto_attack_after_action, set_auto_attack_due}`, `Instance::auto_attack_due`.) An NPC whose timeline has an `auto_attack` clock swings `first` seconds after it takes someone on (turning to someone else leaves the clock be), then every `every`; its own actions in `after` put the next swing that long after them; its director can set it (`director:auto_attack_in(who, seconds)`), which also calls off a swing already on its way. A swing due before the next half-second tick goes off at its time, to the task tick (20 ms), and the next counts from when it was due (one late, out of reach or casting, counts from when it went.) Retail's Leviathan swung 2.1 s after the pull and every 5.08 s (41 of 41 between two swings, 5.03 to 5.14 but three), 2.54 s after 2165 and 11.0 after 1860, the tail 2.63 after 2164; Kawari's swung every 3 s from 9 s in. NPCs without a clock are as before (every 3 s.) Tests `leviathan_stays_put_and_swings_on_retails_clock`, `an_auto_attack_on_retails_clock_swings_when_due`, `leviathans_actions_and_director_set_his_next_swing`. |
| **A dying action** | (2026-12-10, `Timeline::dying_action`, `actor::begin_dying`, `QueuedTaskData::FinishDying`, `Instance::dying`.) An NPC whose timeline has one uses it on itself as its health runs out (its casts cut off, SetMode `[2, 2]` before it and again with its effect), and dies `death_after` seconds later (Kill, SetMode `[2, 0]`, Defeated 2.08 s on, as any death.) Its director hears of its fall as it begins. Retail's Gyre Spumes burst with 1871 that way, dying 3.02 s after (28 of 28, Bob's captures 1890bb0c, 2f153964, a992d4c2); Kawari's died at once and a hidden helper burst for them. Test `a_gyre_spume_bursts_as_it_falls_and_dies_after`. |
| **An action that ends its user** | (2026-12-27, `Timeline::ends_with`, `actor::ends_with_its_action`.) Whatever its health, an NPC that uses it dies of it: SetMode `[2, 2]` just before the ActionEffect, nothing more of its own, and its death `death_after` seconds later. Its director hears of its fall as it's used. Killed before, it dies as anyone. The Crimson Duelist's summoner at 84 % of his health, 1.07 s after his 7871, and what his hound spat 3.02 and 3.04 s after its 7872 (Bob's capture 5f05f877). Test `an_action_that_ends_its_user`. |
| **Statuses counted between NPCs** | (2026-12-27, `modifiers::between_npcs`.) One NPC's hit on another is its recorded amount times what the statuses counted up (`COUNTED`) and Minimum make of it. **Slashing Resistance Down** (572: 12 % each, of slashing damage only, up to 8) and **Minimum** (438: a tenth dealt, half as much again taken, for players too): X'rhun's 220 a 22 or 23 and the hound's 607 on him 871 to 913 under it. Test `minimum_and_slashing_resistance_down_count_between_npcs`. |
| **Status 53** | (2026-12-27, `modifiers.rs`.) What marauders' and axes' 474 gives them for 15 s, its effect's first byte 50: half as much physical damage again (Master Musosai's axes, 152 to 165 a swing with it, 102 to 107 without; capture df31880a.) |
| **Casting what reaches, from afar** | (2026-12-10, `npc_behavior::reaching_rotation`.) An enemy out of its reach (its `attack_range`) uses what of its rotation reaches its target from where it stands, by the Action sheet's range between the two hitboxes' edges (`out_of_action_range`; an action round itself or with a weapon's reach is left out), stopping for the cast as ever and walking on after; party bots have their own (`bot_choice`.) Retail's wavetooth Sahagin cast 2214 (range 25) 18 to 22 yalms off as it came, and its wavespine Sahagin their Paralysis (1862, 50) from 3 to 22; Kawari's walked to the tank first. Test `an_enemy_casts_what_reaches_from_where_it_stands`. |
| **One that never turns strikes facing where it was put** | (2026-12-10.) An NPC that stays put (`Timeline::fixed`, `stays_put`) neither turns to whom it strikes nor sends its single-target ActionEffect facing them: retail's Leviathan struck his tank 26 yalms to his side facing where the director put him (107 of 107). |
| **An NPC's effect shown where retail aimed it** | (2026-12-10, `action::animation_shown_on`.) An NPC's action that retail aimed at the NPC itself (`cast_aims.json`'s `self`, now the effects' aims too, not only the casts') plays its animation on the NPC whomever it struck; one aimed at no one (`none`) plays at its spot with 0xE0000000, uncast too (a helper put there: Leviathan's 1859 and 1877.) Retail's wavespine Sahagin played its 1863 cone on itself 48 times of 48; Kawari's on the player. 105 actions added from the captures at hand (`npc-audit --aims`). |
| **A director's Appear counts from the client's spawn** | (2026-12-10, `PendingAppearance::after_shown`, `Instance::shown_at`, `update_appearances` on the director's 0.1 s timer.) A director's `appear_bnpc` delay runs from when the NPC's SpawnNpc went out, as retail's 0.80 s (adds, median of sixteen) and 0.62 to 0.93 (Leviathan's tail) were. Kawari's counted from the director's spawn on the half-second tick, and the spawn itself went out on the next one. Its adds appeared 0.5 s after their SpawnNpc, and its tail's Appear went before its SpawnNpc and was lost. A pet's appearance is as before. Test `a_directors_appear_waits_for_the_spawn_to_go_out`. |
| **Appear without a fade, or untargetable** | (2026-12-10, `director:appear_bnpc(who, timeline, delay, fade, targetable)`, `PendingAppearance::{fade_in, targetable}`.) Both default to true (Appear `[1, timeline]` and SetTargetable `[1]`.) Retail's Leviathan's body (2695) appeared at once, Appear `[0, 0]`, and stayed untargetable (SetTargetable `[0]` 0.04 s on, the director's). Test `an_npc_can_appear_without_a_fade_and_stay_untargetable`. |
| **A guard in front** | (2026-11-18.) `director:guard_front`: a damaging hit from inside an NPC's guard shows effect 6 with nothing through (`06 00 00 9C 00 00 00 00`; `TargetEffectKind::Block`, also what a player's block of an enemy's hit shows, with the amount that got through) and gives none of its statuses; the director hears `onActorGuarded` ([Quest battles](quest-battles.md), Cape Westwind). |
| **A held NPC keeps its path ahead of it** | (2026-11-18, `npc_behavior::stands_still`.) The tick has two passes: one moves each NPC along its path, one takes it further along for the next tick. Only the first asked whether the NPC stands still (held by `busy_bnpc`, `root_bnpc` or an action's lock, stunned or bound, or casting), so one held for a few seconds had its whole path behind it when let go and covered it in **one ActorMove**: Cape Westwind's boss, 5.5 s after beginning 28868 in the middle, was on the player's own spot 13.9 yalms away (Bob's mark: "still teleporting to ring end and ring center"). Both ask now. Every NPC that casts or is stunned while chasing did this, by as much as it could run in the time. Test `an_npc_that_stands_still_gets_no_further_along_its_path`. |
| **An NPC turns to its cast** | (2026-11-18, `npc_behavior::face_for_cast`.) Retail sends an ActorMove with each of a boss's ActorCasts: where it stands, with the cast's facing (Cape Westwind, Bob's Chronofoil capture 178b0de0). Kawari's ActorCast carried the facing (which aims the marker) and the body turned only if the walk turned it; an NPC kept where it stands never did, so the marker lay one way and the swing went another (Bob: "he is showing his boss aoe in the right spot then shooting it in the wrong spot": the boss's 28874 while the four are out, his facing left at 0.0 and the casts at 1.62 to 2.78). A timeline's cast sends the move, **with every cast**: the first version sent it only when the NPC's facing differed from the cast's, and the cast's had already been given to the NPC by then, so none went out (Bob's next test: "attack still doesn't perfectly align with aoe"; the server's capture has no ActorMove with any of 28874's four casts). Test `an_npc_turns_to_its_cast`, which now looks at what's sent. |
| **A director stops an NPC's auto-attacks** | (2026-11-18, `director:hold_attacks`, `Instance::attacks_held`, `npc_behavior::auto_attacks`.) The NPC casts and moves as ever and doesn't swing. Cape Westwind's boss never auto-attacked while the four were out or in his last part (six retail runs, players beside him in both); kneeling in the middle, the server's swung at Bob eight times in 21 s ("boss is using melee when he shouldn't"). Test `a_director_stops_an_npcs_auto_attacks`. |
| **SpawnObject's flags byte** | (2026-11-18, `core/src/ipc/zone/server/spawn_object.rs`.) The byte after an object's kind is two flags, not one boolean: bit 0 not targetable, bit 2 (`flag_4`) unknown. Retail's event objects had 0, 1, 4 or 5 (31, 47, 11 and 30 in seventeen captures); 5 went out as 1. `director:spawn_eobj`'s fifth argument sets it. Test `the_flags_byte_keeps_both_its_bits` (retail's 64 bytes for Cape Westwind's burning ground, read and written back). |
| **An action at no one that isn't an area** | (2026-11-18, `action::lands_on_no_one`.) Retail's leap (Cape Westwind's boss's 28872, no cast) is an **AoeEffect8 with no targets**, its animation's target 0xE0000000, its lock 2.1 s and its **position where he comes down** (the arena's middle, wherever he leapt from); SnapNextMove and an ActorMove there follow 1.1 s later (speed byte 60, facing as he had). Kawari sent an ActionEffect1 naming the boss himself, so the client had nowhere to play the leap to, and Bob saw only the move ("another circle end to circle middle teleport"). An NPC's action that `cast_aims.json` lists under "none" (28872 added: the list was casts only), given the NPC itself by its timeline's `"target": "nobody"` and doing nothing, goes out as retail's; its position is where its director aimed it (`director:aim_action`), else where the NPC stands; and the NPC stands through its lock (`stand_through_lock`: he walked 3 yalms between the leap and his next cast). Test `a_leap_lands_on_no_one`. |
| **Attract** | (2026-11-18, `TargetEffectKind::Attract`, kind 32; `effects:attract(row)`.) `20 00 00 00 00 00` then a row of the **Attract** sheet: the client draws the target to the action's source itself, as it does a Knockback's push. Cape Westwind's helper's 28880 on the player is row 17: from 10.0 yalms off the helper to 0.1 in 0.9 s, the same spot in four runs. It was read as kind 31 with the Knockback sheet's row 17, which pushed Bob 5 yalms away from the boss. Not dropped by a miss unless the action also hits: **only a hit can miss** now (`roll_npc_hit`: an NPC's action with no damage, a pull, a push or a status alone, always lands; a level 1 helper's pull on a level 50 player could be rolled away). Tests `only_a_hit_can_miss`, `action_effect.rs`'s round trip. |
| **Held in place, free to act** | (2026-11-18, `modifiers::is_held_in_place`, `server/mod.rs`.) Retail's Condition packet gained bit 43 (`Condition::SufferingStatusAffliction72`) as Cape Westwind's boss's 28879 landed with status 3134 (the chain of his last part), and lost it as the player left the duty 107 s later, the status on them throughout (Bob's Chronofoil capture 178b0de0; Bob: "it should pull you to him, and freeze you in place only to attack"). The server sets it while a status in `HELD_IN_PLACE` (3134 alone) is on a player, beside the two it already set for a status that stops everything (the Navel's gaol). That the client stops walking for it is retail's behaviour as Bob describes it, not something seen here yet. Test `the_chains_status_holds_a_player_in_place`. |
| **Between two floors** | (2026-11-18, `collision::settle`.) Someone put between two floors less than 2 yalms apart (`HEADROOM`: no room to stand on the lower) is on the upper one; before, on the nearer. Cape Westwind's ground has an older surface about 1.2 yalms under it at the middle, and retail's height for the boss's leap there (64.35) is nearer that than the ground the client shows (65.08), so he walked off under the ground. Test `settles_on_the_upper_of_two_floors_with_no_room_between`. What the lower surface is isn't known (no layout here to look at). **2026-11-20**: only one *between* the two, not one standing on the lower (within `ON_THE_FLOOR`, 0.25 yalms, over it): lifting those too stood the Player NPCs about a yalm up in the air in Castrum Meridianum, on something less than 2 yalms over the ground (Bob: "they was literally standing in the air about 1 yalm … before that this bug never existed"). Cape Westwind's boss comes down 0.45 over the floor beneath, so he still goes up to the ground. |
| **One timeline file for each BNpcBase** | (2026-11-18.) The server gives an NPC the first file it finds ending `_<base>.json`. Base 9020 (the helpers) had two from 2026-11-16, `CopperbellHelper_9020.json` and `Helper_9020.json`, so one duty's recorded amounts or the other's were never used: Cape Westwind's 28869 took 7 from Bob. Merged into `Helper_9020.json`; test `one_timeline_file_for_each_base` (core). |
| **Tossed into the air** | An action whose script calls `effects:toss(gimmick_jump, value)` throws whoever it lands on: its effects carry kind 62 (the value, param0 the GimmickJump row) after the status, and each one hit is sent ActorControl 220 (ExecuteGimmickJump) from themselves: where they land (their own spot), the GimmickJump row, and the duty's count of tosses so far (`action::toss_target`, `Instance::tosses`). A miss takes it off. The Stone Vigil's whirlwinds (28731: damage, status 2656, kind 62 with 173 and row 64; retail's every hit). Retail also sent ActorControlSelf 236 to the one tossed (3, then 0: its count, below), sent since 2026-11-11; kind 62 with nothing in its first byte is still a pet's summoning. Test `a_whirlwind_tosses_whoever_it_hits`. |
| **Putting the player somewhere** | Every ActorSetPos of the player's and every gimmick jump of theirs (ActorControl 220) is followed at once by ActorControlSelf 236 with a count: 1 for the first after a ZoneInit, then 2, 3, 0, 1... (Bob's Chronofoil captures: all 534 ActorSetPos and 61 jumps, 247 zone-ins, 323 steps of one). Half of retail's WalkInEvents (25 of 52) came with one too, by no rule found, so those don't. What the client does with it isn't known (upstream's `MovementRelatedUnk`). Since 2026-11-11 (`zone_connection::puts_the_player`, `position_sequence_after`, `ZoneConnection::position_sequence`); test `putting_the_player_somewhere_is_counted_as_retail_s_was`. |
| **Transcendent** (418) | Whoever has it can't be hurt: a hit's damage shows as Invincible (effect 7) and takes nothing, as an invulnerable NPC's (`action::cannot_be_hurt`, for a target, a bystander and everyone in an area). Their first action takes it off (`action::ends_protection`, LoseEffect to everyone near). Given at a raise for 5 s, to players and party bots; a raised bot moves but uses no action while it has it ([Party bots](party-bots.md#when-a-bot-dies)). Retail (Consolegameswiki, "Resurrect"): 5 s, "removed when the timer expires or if the player executes any action"; nobody was raised in Bob's captures, so it isn't recorded. Until 2026-11-10 418 was given and did nothing. Not done: damage over time still ticks on someone who has it, and moving doesn't end it (the wiki says only acting does). Test `someone_just_raised_takes_no_damage_until_they_act`. |
| **One that can't be hurt** | An invulnerable NPC (`set_invulnerable`: a boss's helper, a shielded enemy) or someone just raised. An attack on it shows "Invincible" (effect 7) for each hit, with the combo's 27 if it has one, **and leaves no status** (`action::shown_to_the_invulnerable`): retail's 1,270 actions on such a target in every Chronofoil capture at hand were 7 alone (600), 7 and 27 (660) or 7 twice, never a status, for actions that give one every other time (Aero 73 times, Aero II 101, Thunder, Thunder II). Until 2026-11-15 Kawari turned only the damage into 7, so Thunder's damage over time went on a Magitek Vanguard H-1 behind its generator and took 226 and 218 a tick (Bob's mark in Escape from Castrum Centri's battle; test `an_attack_leaves_no_status_on_one_that_can_t_be_hurt`). An area attack's statuses skip it the same way. A status already on it when it became invulnerable still ticks (not seen on retail either way). |
| **Whom an area on oneself is for** | (2026-12-25, `action::is_for_those_around`.) An area an NPC casts on itself lands on those around it when it hurts or throws them, carries kind 61 (`effects:item_work()`), or gives a status that harms (`gamedata::is_harmful_status`: the Status sheet's StatusCategory 2); one that only gives a beneficial status (1) is a buff and stays on its caster. Shiva's 2466 (Deep Freeze, eight of eight three times), enemies' Flash (Blind, four to six) and Leviathan's 1869 are the ones the captures' facts have that only the new rule catches; Like Mother, Like Daughter's 1683s and 1687 (Transparent) the buffs. |
| **What an NPC's area leaves on those it caught** | (2026-12-24.) A damage over time ticks on whoever the area gave its status (`action::given_a_status`). An area an NPC casts on itself, as helpers do, had its ticks put on the NPC, where they ended at once: Snowcloak's Deep Freeze (3479) ticked only from 29593, which is aimed at someone, not from 29599, 29601 or 29648. And a status such an action takes off (effect 16, `effects:lose_effect`) does come off everyone it lands on (`action::statuses_taken_off`); it was only shown. Found building Shiva's freeze (487) and the 2442 that breaks it (Bob's Chronofoil capture d47efb6a). Test `an_area_s_statuses_are_those_it_caught`. |
| **Gazes** | An action whose script calls `effects:gaze()` lands only on those facing the caster, within 90° either way of where they look (`action::faces`); anyone looking away is missed (a Miss in their place, their status and damage both gone), and stays in the result as retail showed them. From quest battle 17's boss, whose paralysing 513 caught the player and Sylphie: in Bob's Chronofoil capture df6f5af9 (13 casts in three runs) every target facing it within 58° was paralysed and every one turned 94° or more away missed. The floating eye (BNpcBase 182, timeline `FloatingEye_182`) opens with the same 513 once a fight (Power of Deduction's, four retail fights: first in three, 5 s in in the other, missing or catching no one each time), then casts 970 every 3 s as its auto-attack. |
| **Walked to the caster (Seduced)** | An action whose script calls `effects:walk_to_caster(seconds, speed, pose)` walks each player it lands on towards the one who used it, whatever they do, for `seconds`: as the hit lands (`EFFECT_RESULT_AFTER`) the player is sent ForcedMoveTowards (fork opcode 132: `speed`, then the caster) and shown in `pose` to everyone near (ActorControl 82, Kawari has no name for it), and `seconds` later ForcedMoveEnd (fork opcode 166) and 82 with 0 (`QueuedTaskData::WalkToCaster`, `WalkToCasterEnd`). Their client does the walking. Lady Amandine's Beguiling Mist (28643, with its two Seduced statuses, 2266 and 227): `walk_to_caster(3.0, 4, 1132)`, as retail's packets were to every player it hit in all five runs (Bob's Chronofoil captures of Haukke Manor, 2026-11-02 and -03: about 3.5 yalms a second, its rotation fixed.) What retail's opcodes 820 (as it began, to the player), 839 and UpdateClassInfo (as it ended) do isn't known; Kawari doesn't send them. NPCs (party bots, Duty Support members) aren't walked: retail's Duty Support members weren't either. |
| **On the whole party** | An NPC's action whose script calls `effects:on_party()` lands on every member of the party, wherever they are, and on no one else: the players first, then the party's NPCs (party bots, Duty Support members) as they came, those still standing (`action::whole_party`), each with the script's effects; it goes as an AoeEffect8 aimed at the NPC itself, each member a target, and the NPC gets nothing. `effects:execute_combo(sequence)` now names the action it's for (it was left 0). The Porta Decumana's helpers' 28511 and 28542 (`execute_combo(0)` and `on_party()`): retail's AoeEffect8 at the helper named the player and the three Duty Support members, each with ExecuteCombo (27, 128, the action) and nothing else, every one in Connor's af05916c and Bob's 9ba7d981 and 6320ae56. Built 2026-11-27 (Bob: what retail shows is built, not noted as missing); test `an_npc_s_action_on_the_whole_party_names_every_member`. |
| **Status-only area attacks** | An NPC's area action spreads over its area when it does damage **or puts a status on its target** (`is_hostile_effect`): the same boss's 513 does no damage and caught both. Until 2026-11-01 only damage spread, so an area debuff hit its target alone. Only a status on someone of the other side counts: one an NPC puts on itself or on its own side is a buff, and a heal doesn't spread either (taken for attacks from `801f36f` to the next fix the same day, a self-buff with an area went to the caster's enemies instead of it: Like Mother, Like Daughter's 1683s and 1687 cast 416 on themselves, its sprite 313). |
| **Sides (who's an enemy)** | By **battalion**, as the Battalion sheet's IsEnemyTo says (`action::at_war`, `PLAYER_BATTALION` 0): a player's area actions land only on battle NPCs at war with their battalion, auto-attacks only on those at war with the players', an NPC's area attack catches its target's side by the same rule, the bots dodge only the casts of those at war with the players, and an enemy's on-ally moves pick its own side by it. Not the HOSTILE character flag (0x2) or the "Enemy" subkind (5): retail sends both for allies too. Ul'dah's Most Wanted's gladiator came with flags 2, subkind 5 and battalion 0, the thugs with flags 3, subkind 5 and battalion 4 (Bob's Chronofoil capture a763f0a0). Read by the flag and the subkind, the gladiator was an enemy: the player's Total Eclipse hit him four times, each hit put the player on his enmity list (he showed in the enemy list), and once the thugs were down he turned on the player, hitting for real with no swing shown, the client still drawing him as a friend (Bob's bundle 20261105-163414, 2026-11-05). |
| **Hurting one's own side** | An NPC's damage to one of its own side adds no enmity there: quest battle 17's boss drains a yodomi on its side, and the yodomi kept on the player and Sylphie (otherwise each drain would have turned the yodomi on it). "Its own side" is both the character flag's side (HOSTILE or not) and battalions not at war (the Battalion sheet's IsEnemyTo; players and their bots are battalion 0, monsters 4). From `801f36f` (2026-11-01) to 2026-11-04 it was the flag alone, so a passive monster (no HOSTILE flag, like most of the low-level ones round the cities) counted as the player's side: a player's single-target hits on it gave no enmity, so it didn't fight back and its death credited no one (no quest kill, Hunting Log entry or EXP; Bob's bundle 20261104-130013, Way of the Gladiator's kills not counted). Area hits were never affected. |
| **Ground-targeted actions** | The client's ActionRequestGroundTargeted (fork opcode, see [Fork Opcodes](opcodes.md)) is answered like an action on the player themselves, so the hotbar gets its result; placing the area (Asylum's AreaObject: base 1771, radius 15, owned by the caster) isn't done. Before, the request wasn't understood at all. |
| **Striking dummies** | Keep attackers on their enmity list but don't move, turn or fight back; resetting enmity clears it. |

Player side: sheathing stops auto-attacking (the client doesn't always ask).

## Class rotations (`server/rotation.rs`)

NPCs in duties fight with their class's actions (Miraudont is a lancer, Yda a pugilist, Papalymo a thaumaturge), so a
timeline can give an NPC a **rotation** instead of fixed timepoints. The class mechanics are read from the Action sheet
at runtime (`GameData::get_action_mechanics`): whether an action is on the GCD (CooldownGroup 58, or as its additional
group), its recast, and the action it follows in a combo (`ActionCombo`). The rotation only adds what retail's
recordings show, and `questkit battle` writes it from a Recorder 2.7 recording:

```json
"rotation": {
  "pace": 4.0,
  "actions": [
    { "action": 83, "then": 78, "comment": "Life Surge: on cooldown, then Vorpal Thrust" },
    { "action": 82, "comment": "Leg Sweep: on cooldown" },
    { "action": 76, "every": 40, "comment": "Feint: every 40 s, not on cooldown" },
    { "action": 78, "comment": "Vorpal Thrust: only right after True Thrust (its ActionCombo)" },
    { "action": 75 }
  ]
}
```

Every tick (500 ms) the first ready entry is used:

| Rule | |
|---|---|
| `pace` | Seconds between the NPC's weaponskills and spells. Retail NPCs act far less often than players (allies use one every 3–12 s). |
| GCD actions | Only once `pace` has passed; a combo step only right after its `ActionCombo`, within 15 s, when that step is in the rotation too (retail NPCs whose kit lacks it use the later step on its own: Underneath the Sultantree's stranger and Rage of Halone); one with a longer recast than `pace` waits for it. |
| Abilities | Between two GCD actions only (never before the first), a second after the last one, one at a time; then their recast (or `every`). |
| No GCD actions | A kit with nothing on the GCD (NPC actions in no recast group: Victory in Peril's thaumaturges' Fire 966, the corsairs' Fast Blade 717 and True Thrust 722, the blanga's Bloody Claw 739) uses each action as its `every`, or its recast and at least `pace`, allows. Kept to the weaving rule they never acted: there was no GCD action to weave after (Bob's bundle of 2026-10-22). |
| `refresh` | Not again on the same target for that many seconds: a damage-over-time or debuff, re-applied as it wears off (timed per target, since players' statuses aren't visible here). |
| `then` | The GCD action that comes next (a buff's follow-up). |
| `target_hp_below`, `self_hp_below` | Only below that health %. |
| `on_ally` | A BNpcBase: the action goes on a living NPC of that kind on its own side (the lowest layout ID of them) instead of its target, and waits while there's none (`Situation::allies`, `target_for`). Quest battle 17's boss drains (1127) a yodomi on its side every 26 s while one is out. |
| `ally_hp_below` | (2026-11-18; whom it picks since 2026-11-19) A percentage: the action goes on a living NPC of its own side other than itself that's below it, the lowest layout ID of them, instead of its target, and waits while there's none (`Situation::side`). Castrum Meridianum's BNpcBase 14574 and its heal (29178, a 1.2 s cast), three uses in five retail runs: on allies at 9, 21 and 31 % of their health, the last with another at 23 % (so not the most hurt, which is what this was until Bob's capture deea324c; the others stood at 59 % and more): 50 there. Test `a_heal_waits_for_its_time_and_an_ally_hurt_enough` |
| `not_before` | (2026-11-19) Seconds: not until the NPC's fight is that old, counted from the first action it used in it (`RotationState::fight_age`; a fight is over once it has used nothing for 20 s, `FIGHT_OVER_AFTER`, so a party that fell and came back meets the wait again). The same heal began 43.3, 43.4 and 45.3 s after the NPC's first cast, in the first of its spell's turns from 43 s on, though an ally had been at 6 to 8 % from 25 s; the two that lived 42 and 45 s never used it (Bob's Chronofoil captures 9ba7d981, 6320ae56 and deea324c): 43 there, with `every` 43 (not seen again in 19 s; a guess) |
| (launchers) | (2026-11-21) Not a rotation field: unseen NPCs that rain an attack on fixed spots while the party is near them (`launcher.rs`, `resources/data/launchers.json`: territory, layout, action, `every` (one picked at random each time), `near`, `spots`). Each goes on while a player or a party bot is within `near` of one of its spots (across the ground), picks a spot at random not within 6 yalms of its last, is put there (ActorSetPos) and casts on itself, as retail's did. Castrum Meridianum's four BNpcBase 6358 and 29154 ([Dungeons](dungeons.md)); the Praetorium's ten and 29049, each with one spot of its own, which a director puts on and off (`director:launcher`, `Instance::launchers_off`: they cast only while their stretch is fought). Nobody fights a launcher (`launcher::is_launcher`): no player's area hits it and no bot takes it on (on the enemies' battalion, Bob's tank bot attacked one and everyone's areas killed it; retail's took no hit in five runs). Test `nobody_fights_a_launcher`. Tests `castrum_meridianums_launchers_rain_on_their_spots_while_the_party_is_near`, `the_praetoriums_launchers_cast_only_while_the_director_has_them_on` |
| `first_uses` | (2026-11-21, Bob: "can you have every caster of a kind vary like retail does") Retail's first uses of the action after the pull, one per NPC that used it: each fight the NPC draws one of them at random as its `not_before` (`RotationState::wait_for`; drawn again when a new fight begins, shared by a `slot`), so those of a kind begin at retail's spread of seconds, not one. Castrum Meridianum's 14570 first cast 29171 at 14.0, 16.2, 26.0, 33.4, 36.6, 37.6, 40.1 and 42.8 s in five retail runs; with `not_before` 35 (the median) every one began at 35 s. `questkit rates --fix` writes it, leaving out first uses past three times the median (an NPC that had a target long before it fought: the Praetorium's 14560, 14562 and 14563 in Bob's 6320ae56, 94 to 128 s). Test `first_uses_vary_from_npc_to_npc_and_fight_to_fight`. **Counted from the pull since 2026-12-29** (`RotationState::in_battle`, `pulled`): the fight only began with the NPC's first action, so one whose every action waits never used any (39 kinds; Master Musosai's axes in Bob's run of that day). `not_before` counts from the pull too till there's a first action. Test `what_all_waits_for_the_fight_begins_from_the_pull` |
| `slot`, `weight` | (2026-11-21) Entries with the same `slot` are one turn between them: it comes every `every`, counted from the last use of any of them (`not_before` as each has it), and one of them is used then, picked at random by `weight` (1 when not given; `rotation::pick_by_weight`). Castrum Meridianum's BNpcBase 14578 and 14663 cast 29181 or 29182, and 14664 29183 or 29184 (43 to 18 times: `weight` 2.4), every 17.2 to 17.4 s, which of the two at random, in all five retail runs (`questkit rates`); each had an `every` of its own and both came, twice as often as retail's. Test `a_slot_is_one_turn_for_its_entries` |
| `chance` | (2026-11-21) 0 to 1: how likely it is to be used each time it comes due; when the roll passes it by, it waits `every` again as if it had been used (`RotationState`'s `passed`). Castrum Meridianum's packs of three 14577 cast 29175 once, by one of the three in most runs: 7 of the 15 lives in five retail runs that fought past its first use (0.47); `questkit rates --fix` gives it where fewer than 80 % of four or more such lives used it. Test `a_chance_passed_by_waits_its_every_again` |
| `lead_in` | (2026-12-25) What the NPC uses on itself right before this action, in order, 0.31 s from one to the next (`LEAD_IN_EVERY`): a ninja's mudras before the ninjutsu they make (quest battle 101's 3512 and 3513). For an action with no cast. |
| `heals_below` | (2026-12-27) `{ "players": 60, "side": 50 }`: a heal, on the most hurt of the players under the first % and its own side under the second, itself among them (`Situation::players`, `HealsBelow`), and only while someone is. The Crimson Duelist's X'rhun's 7882: on the player at 16 to 57 % as it began, never as he chose with them at 61 % or more; on himself at 21 to 47.5 %, never at 53.5. |
| `ring` | (2026-12-27; beside `actions`, not in it) `[{ "action": 7874, "unless": 1249 }, …]`: the actions the NPC goes through one after another, round and round, `pace` and its animation locks apart; `actions` come first, each by its own rules. A step with `unless` is passed over while it has that status; after one with `leads` the next comes whatever `actions` say (what his 7874 makes instant); after one with `again: 0.3` the ring begins again that often (his 7876: 8 of 28). Its place is kept until it has used nothing for 13 s (`RING_OVER_AFTER`), then it begins again: X'rhun went on after 9.4, 9.6 and 10.1 s and began again after 13.4 and 25.0; Axe in the Stone's marauder went on after 12.6. Out of its attack range the next step waits till its own range reaches (`ring_reaches`.) His is 7874, 7875, 7874, 7876, 7877, 7878, 7879, 7880. Tests `a_ring_begins_again_as_often_as_retails`, `a_ring_goes_round_in_its_order_with_heals_between`. |
| `gaps` | (2026-12-27; beside `pace`) `[7.58, 5.58, …]`: retail's times from one of its actions to the next; it takes one at random each time, in place of `pace` (`RotationState::gap`; an ability between two of its weaponskills draws none.) Retail's NPCs wait a time of their own and then some number of 2 s more: Axe in the Stone's conjurer 3.6, 5.6 or 7.6 s, its big megalocrabs 6.4 or 8.4. Leave out the waits for someone to fight. An action can have its own (`gaps` in its entry): the wait after it, in place of these. The Crimson Duelist's imps went on 8.0 s after a 510 and 8.8 to 12.6 after a 511. Tests `gaps_are_retails_one_drawn_each_time`, `an_action_has_waits_of_its_own`. |
| (instant casts) | (2026-12-27) An NPC's rotation casts at once what a player would (`action::casts_at_once`: under Dualcast, 1249): X'rhun's 7875 and 7876, 5.0 s by the sheet, and his second heal in a row. |
| (a slot's `not_before`) | (2026-12-27) One of a `slot` whose own `not_before` hasn't come isn't drawn: the imps' first of 510 and 511 is always 511 (seven of seven.) |
| (a cast waits for a step) | (2026-11-21, Bob: "the enemies aren't waiting to cast their area of effect action before moving") A rotation action with a cast doesn't begin on a tick the NPC took a step (`npc_behavior::begins_now`): that step's ActorMove went out with the ActorCast and the client walked it half a second into its cast bar. It begins the next tick, standing. Retail's casters had stopped: the last step before every cast of 29171, 29173, 29174, 29181 and 29182 in Bob's captures 50e72631 and 9ba7d981 came at least 0.09 s before it, none with it. Test `an_area_retail_put_on_its_caster_is_cast_there` |
| (facing) | (2026-11-21, Bob: "enemies and allies don't always follow the policy of facing the target of their attack unless their doing AOE's") A single-target action's ActionEffect goes out turned to its target (`facing_towards`, `action.rs`), whichever way its user faced or began its cast, and an NPC or party bot stays turned to it (the server's rotation for it, so its next move and a respawn keep it). An area attack keeps the way it was aimed as its cast began (Kottos' Catapult, 2026-10-26). Test `an_attack_faces_its_target` |
| `at_random_foe` | (2026-11-20) On one of those it's fighting (its enmity list), picked at random each turn (`Situation::random_foe`), instead of its target: a spot action lands where they stood as it began. Castrum Meridianum's BNpcBase 14572 and its 29176 (a 2.7 s cast on a spot): nine uses in five retail runs, each on the spot a member of the party stood on (0.0 to 0.1 yalms off: the tank, the player or another), once by each that cast it, 43.3 to 46.4 s into its fight (`not_before` 43, `every` 600). It had no `every` and went on its target every turn, at a set place (Bob's mark: "they're supposed to resemble cannon bombardment"). Test `a_bombardment_goes_on_one_of_those_it_fights` |

A rotation's action replaces that tick's auto-attack; casts work as for any NPC action (it stands still while casting).
Heals on allies stay in the content's Lua (`runHeals`), since they pick a target other than the NPC's own.

## Knockbacks on NPCs (`server/action.rs`)

An action's knockback (`TargetEffectKind::Knockback`, effect kind 31, its value a Knockback sheet row: Distance,
Speed, Direction) is played by the client for its own player: retail's thrown player sent UpdatePositionHandlerInstance
with the KNOCKBACK move flag (0x08) about 1.0 s after the AoeEffect8, and the server showed the others an ActorMove
flagged KNOCKBACK as they set off and one without the flag where they landed (Bob's Chronofoil capture 35e30205,
Augmented Suffering at 1109.2 s: 0.84-1.02 s after it, 12 yalms in 0.4-0.7 s). Nothing moved an NPC (a party bot, a
Duty Support member). Now an NPC's action that knocks back an NPC throws it on the server (`knock_back_npc`, called
after the bystanders are hit): straight away from the source (Direction 0; one on the source goes the way it faces,
`knocked_back_to`), Distance yalms across the collision (`Collision::walk`, sliding along walls, never off a ledge;
without collision, nowhere if the navmesh has no ground there), `KNOCKBACK_DELAY` (0.9 s) after the hit; it's busy
(`Instance::busy_npcs`, which party bots now heed too) until it lands, Distance over Speed seconds on (Speed taken as
yalms a second). `update_knockbacks` (each world tick) sets its position and sends the two ActorMoves. Since
2026-12-09 Direction 1 too: the way the source faces, turned by the row's DirectionArg degrees (`knocked_along`): The
Whorleater (Hard)'s barge knocks everyone 25 yalms along it as Leviathan comes up, rows 32 (180: north, from knockers
facing south) and 31 (0: south). Other directions aren't built (logged at debug), nor a player's knockback on an
enemy.

**An enemy thrown** (2026-12-27, `KnockbackKind::Thrown`) is shown by `NpcRush` (its unknown
word 0 where a rush's is 2) with how long it takes, and an ActorMove 0.8 s after it sets off, though the hit was its last:
Musosai's Rebuke on Beroald (9505, row 1: 10 yalms in 0.5 s, 0.90 s after it; Bob's Chronofoil capture 5f05f877). Tests `a_knockback_throws_an_npc`, `the_barge_knocks_everyone_the_way_its_knocker_faces`,
`a_thrown_enemy_goes_though_it_falls`.

## Fall damage (`server/fall.rs`)

Retail's falls (Bob's Chronofoil captures, 2026-10-28: 49 falls that hurt and 470 landings that didn't, levels 6 to
88), as Kawari plays them:

* **When**: the client's UpdatePositionHandler says when the player leaves the ground (MoveAnimationState
  LeavingCollision, 1, at byte 5; byte 4 is the animation type, byte 6 the jump state) and lands (EnteringCollision,
  2). The drop is the last height they stood at (taken while neither flag is set and the jump state is NoneOrFalling)
  less the landing's.
* **How much**: nothing below 10 yalms (9.99 never hurt, 10.0 did); then `10 + 0.228 × (drop − 10)²` % of the maximum
  HP (within 1.2 % of the 19 falls whose height could be measured, 4 % at most), rounded.
* **Never to 0 out of combat**: at least 1 HP is left (retail's 272 of 273 HP, 33,381 of 33,382 after the highest
  falls). In combat (Condition InCombat) a fall can kill (a long-time player's note, Bob, 2026-10-28).
* **What's sent**: ActorControl 45 `FallDamage` (the damage, 1) from the player to them and everyone around, then
  their StatusEffectList. No ActionEffect.
* Not hurt: dead, or in a gimmick jump. **A mounted player is hurt as one on foot** (since 2026-11-18): Connor's
  capture e834e436 has a mounted fall (character mode 4) of about 12 yalms for 241, and no capture has a mounted
  drop of 10 yalms that didn't hurt. Kawari spared the mounted, with nothing behind it, and Bob rode off a cliff in
  the Central Shroud (55.9 to 16.7 yalms' height, 39.6 from where he last stood, in 2.05 s) for nothing ("no fall
  damage from cliff"). Test `a_mounted_fall_hurts`.
* **A flight is no fall** (2026-12-24). A mount takes off with a jump: LeavingCollision as for any jump, then on every move
  the animation type's 0x01, for as long as it flies, and client trigger 616 (StartFlying) with the first; coming down
  tells of no landing. Retail, all of Bob's Chronofoil captures: 92 flights, 10,410 moves with 0x01, 84 begun with
  LeavingCollision, 90 triggers, none ended in EnteringCollision. Kawari waited for that landing and kept the height of
  the take-off, so Bob's jump off Camp Dragonhead (312.0) was still under way an hour later when he hopped off a ledge
  of 0.9 yalms, in combat: "fell 100.2 yalms and took 3668" (his mark: "I died from an embarressingly low fall"). A
  flying move ends the jump now, and a drop out of the air counts from where the flight ended (`FallState::moved`).
  It replaces the guess by how long a mounted drop took. Test `a_take_off_is_not_a_fall_that_never_ends`.

**A mounted player isn't attacked** (since 2026-11-10, `npc_behavior`'s `mounted_players`): an enemy after one waits,
neither casting nor swinging, until they're off (retail's ambush ridden into, capture 1fac2416: the enemies came out
0.65 s after the walk-in, and the first acted 2.4 s after he got off, 5.3 s in; Kawari's hit him half a second after
they came, Bob's bundle 20261110-120801). Whether retail's enemies walk up to a mounted player meanwhile, and whether
one already fighting can be ridden away from, wasn't seen; Kawari's walk up.

## Off the edge (`server/brink.rs`)

(2026-12-30.) `director:floor(x, z, radius, lost_below, { x, y, z })` says the arena is a round floor over nothing: the
party's bots keep on it (`dodge.rs` takes it for the arena), and whoever comes below `lost_below` is lost: ActorControl 80
with all the HP they had, Kill, then PrepareZoning (type 25), and 1.5 s later they lie at the spot given. Said again with a smaller
radius, what was outside is gone; `director:floor()` ends it. A player's own client falls, and the server goes by where
it says they are. A bot thrown past the edge (`action::throw_npc`) or left on a ring that goes falls here, at retail's
26.7 yalms a second. The Navel (Hard)'s three Geocrushes and the Navel's two use it. From the player's own positions in
Bob's Chronofoil capture 4e6e5a6c, and another of the party thrown off with him; both died in the same instant, 25 and 42 yalms
down, so 30 here. Tests in `brink.rs`.

**Who falls** (2027-01-01; Bob's marks of 2026-12-31 and 2027-01-01 in the Navel (Hard): "player bots still being found
dead when spawning into this trial"). A bot falls when a knockback lands it past the edge (`brink::thrown_to`) or the ring it stood
on goes (`brink::set`), and for nothing else: one found past it any other way was put there by the server, so it's put on
the floor and the log says so ("was past the arena's edge"). Every place beside a player is kept on the floor too
(`brink::on_the_floor`.) Until then whoever was past it fell, and three things put four of Bob's seven there:

* the Duty Finder's bots stayed where they were spawned, 2.5 yalms behind him (25.55 and 26.39 from the middle), as only a
  party's own were given their places. The first fix (2026-12-31) moved the bots already in when the director said what
  floor it is; the Duty Finder's come 0.3 s after that;
* the floor was said to end at 25, Boss Mod's. It goes on to 26.4: someone in Bob's capture 1fe61bf6 walked about there
  before the fight, and the server's navmesh ends at 26.3. Both spots had ground under them;
* nothing kept one from falling that hadn't been thrown.

Everyone now comes in on [retail's own spots](dungeons.md#where-a-party-stands). Tests `the_duty_finders_bots_come_into_the_navel_alive`
(from his capture's positions) and `brink.rs`'s.

## In a granite gaol

(2026-12-30.) One with status 292 is out of everyone's reach (`modifiers::in_a_gaol`): an enemy's action passes them by,
single or area (`modifiers::passes_by`), but for the gaol's own Granite Sepulchre (1477); an enemy turns to whoever it hates most of
the rest (`npc_behavior::most_hated`), and with no one else neither swings nor acts. From the Navel (Hard) with two (Bob's
Chronofoil capture 1fe61bf6): 19 of Titan's attacks while one or both were in. The Navel's gaols are the same status; no
area attack came while anyone was in one there (Bob's b1511d8f, two gaols), so nothing says otherwise. Test `one_in_a_granite_gaol_is_left_be`.

## Paralysis (`server/paralysis.rs`)

Status 17, as retail played it out in Bob's Chronofoil captures (85 windows of it on players and NPCs, 2026-10-14 to
2026-11-01, from 7 to 30 s long, all with param 0):

* **When**: every 3 s while the actor has it (`ROLL_INTERVAL`), it may seize up: 290 procs in 593 three-second ticks,
  so one roll in two (`PROC_CHANCE`). Retail's procs were always a multiple of 3 s apart, at no fixed point after
  the status came; Kawari's first roll is 3 s after it does.
* **What's sent**: ActorControl 23 (`FloatingNumberVFX`) `17, 30, 0, actor` from the actor to everyone around, retail's
  values as they were.
* **What it stops**: whatever the actor is casting is cancelled, CancelCast `541, 1, action, 1` for a spell (players'
  Stone, Cure, Aero; Sylphie's; a chocobo's) and `540, 1, action, 1` for anything else (NPCs' weaponskills, a mount);
  a quest's progress bar `540, 4, bar, 1` ([Timing](timing.md#event-actions-progress-bars): Seeing Eye to Winged Eye's
  look-out, 0.9 s into the bar). An NPC acts on nothing for a second after (`LOCKOUT`: retail's next action came
  0.98 s or more after every proc); players' clients hold themselves back until the server's next conditions (below).
* **The player is let go a second later by their conditions.** A player's client seizes up by itself at a proc
  and stays so until the server next sends its conditions: retail sent them, unchanged, 0.98 s after every proc on the
  player (capture 44df02fc: all of them, cast cut short or not), which is why the next ActionRequest came 1.03-1.26 s
  after. Kawari never did (`release_players` now does, at the first tick a second after the proc). That was the freeze
  in Bob's six bundles of 2026-11-04 (20261104-150457 to -180355): a proc while the player was casting was let go by
  the Casting updates that followed anyway, but one that cut a cast short (conditions just before it, then nothing)
  left them unable to act or move for good, the status long gone. The fixes before it changed other things to
  retail's that weren't the cause:
  * the proc and CancelCast reach the player as ActorControl (the 2026.10.16 client hands ActorControl,
    ActorControlTarget and ActorControlSelf to the same function, 0x140B3A8C0, so it made no difference);
  * StatusEffectList and UpdateClassInfo after the proc (retail's 3 s tick, which the procs fall on);
  * the Casting condition, which retail sets right after the player's ActorCast and clears as the cast lands or is cut
    short (`action::set_casting`);
  * the status's param, 0 on retail (EffectResult and every StatusEffectList), 50 in Kawari's Paralyze and gaze
    scripts, read from the ActionEffect's status entry's second byte (`0E 32`), which isn't the param (the fourth is:
    Sprint's 30).
* **The paralysed player's own packets**, in retail's order: when the proc cut a cast short, Condition (Casting off)
  and CancelCast; the proc (ActorControl 23), both from the player; StatusEffectList and UpdateClassInfo; 0.98 s
  later Condition. Retail also sent ActorControl 1540 (`0, 3, an NPC`) with some procs: a **heal tick** that happened
  to come then, nothing of paralysis's (Kawari Witness, Bob's Cape Westwind runs of 2026-11-18: forty 1540s on the
  player, each `[0, amount, source]` with their HP up by that amount within 0.7 s, the source 0xE0000000 for the
  3 or 4 HP of standing regeneration and the player for their own). Not sent with a proc.

Before 2026-11-01 paralysis did nothing (quest battle 17's gaze and the floating eye's gave it).

## Over-time ticks

A target's over-time effects tick together, every 3 s, and retail shows each kind as one tick (Bob's Chronofoil
captures): all of its DoTs as ActorControl 1541 `(0, amount, source, 0xFFFFFFFF)`, all of its HoTs as 1540
`(0, amount, source, critical)` with status 0 (a ground effect ticking on its own has its status: Asylum 1911, Sacred
Soil 1944), and MP restored over time (Lucid Dreaming) as ActorControl 23 `(0, 11, amount, the target)` from them (785,
550 each). A combined tick names one of its effects' sources, even with two healers' HoTs on the target. Kawari sent
one tick per effect, each on its own 3 s from when it was applied, and nothing for MP, until 2026-11-11; now a new
effect joins its target's ticks and each target gets one tick per kind, its effects' total, named after the first
one's source (`periodic::add_to_totals`, `tick_control`). Test `a_target_s_over_time_effects_tick_together`.

**A death strips the statuses** (`kill_actor`, `gamedata::stays_at_a_death`): all but those the Status sheet marks
IsPermanent and the raise's Weakness (43) and Brink of Death (44), kept so the next raise gives Brink; their ends go
with them, and the status list shows it, with no LoseEffect for any. Retail, Bob's Chronofoil captures (June to
October 2026): at 22 of his deaths every timed status was gone from the first StatusEffectList at the death (Regen 158,
Medica II 150, Vulnerability Up 1789, Damage Up 687, Healing Potency Up 1099, 202, 240, 1218, 1911, 1912, 1297, 1822,
1848, 2618, 317), no LoseEffect came, and The Echo (42), Epic Echo (2734) and EXP Bonus (1050), all IsPermanent, were
still listed after it and after the raise; Bob: "all statuses are stripped when you die save for one ... related to
being revived". Before, a death left the statuses on and called off their ends, so a bot that fell under Regen got up
with it for good, listed at 0.0 s and never ticking (his mark of 2026-11-26). Whether Weakness itself stays in the
list while dead isn't in a capture; it's kept for the raise. Test `a_death_strips_its_statuses`.

**The first tick** of a target's only effect comes anywhere in the 2.4 s after it lands: everyone's ticks go by a clock
that runs all the time, so a 30 s effect ticks ten times. It was counted 3 s from the landing, and the last fell due the
moment the status ran out: nine (until 2026-12-29.)

**A job gauge that grows while a status lasts**, in battle only: `effects:gauge_over_time(status, "kenki", 10)`
(`PeriodicKind::Gauge`; Meditate.)

## Barriers

A barrier absorbs damage before its holder's HP, and retail's EffectResult carries what's left of all of a target's
barriers as a share of their maximum HP (the `shield` byte, in percent; 7,270 results in Bob's Chronofoil captures,
with Galvanize 297 among others). Since 2026-11-11 (`server/barrier.rs`): a script gives a barrier with the status
that holds it, `effects:barrier(status, hp)` or `barrier_percent(status, percent of maximum HP)` on whoever gets the
action's statuses, `barrier_self`/`barrier_percent_self` on the user; damage (an action's, an area's, a DoT's tick)
takes from the barriers first, oldest first, and one used up loses its status (LoseEffect and the list); the
EffectResult's `shield` is what's left (rounded up). Test `a_barrier_takes_the_damage_first`. The sizes are the 7.x
tooltips': Galvanize 180 % of Adloquium's heal and 160 % of Succor's, Eukrasian Diagnosis 180 %, Divine Benison a
500-potency heal, Divine Caress and The Spire 400, Haima 300, Manaward 30 % of maximum HP, Radiant Aegis, Shade Shift
and Tempera Coat 20 %, Guardian 15 %, Shake It Off 15 %, Arcane Crest and Divine Veil 10 %, The Blackest Night 25 % of
the target's. In Bob's captures nine Adloquiums left 2.43-2.50 times their heal as shield, four others 1.18-1.93, so
retail's Galvanize isn't pinned down yet (`known-issues.md`).

## Sprint and Jog

Sprint (action 3) gives status 50 with param 30 for 20 s. As it runs out retail gives Jog (4209, +20 % speed) at once,
out of combat: GainEffect `[4209, 20]` and the status list, then Sprint's LoseEffect `[50, 30, the player]` and the
list again, to everyone around; Jog comes from the player, param 20, with no end (Bob's Chronofoil captures, 126 Jogs,
each 20.2 s after a Sprint). It goes with LoseEffect `[4209, 20, the player]` as soon as the player uses an action
(Sprint again, a spell, Teleport, a mount) or is fought. Kawari gave no Jog until 2026-11-11; now Sprint's expiry
gives it (`effect::sprint_ran_out`, before Sprint's loss is sent), and any ActionRequest or the start of InCombat ends
it (`effect::jog_ends`). Test `sprint_leaves_jog_until_the_player_acts`. Whether retail keeps either over a zone change
is mixed in the captures (Jog was sometimes gone at a zone change, sometimes sent again in the new zone's list), so
Kawari still drops statuses there.

## Defeating enemies

When a battle NPC dies, everyone on its enmity list, and their party in the same instance, gets:

* **Quest credit**: each of their active quests' `onBNpcKill(base_id, layout_id, player)` (see [Quests](quests.md)).
* **EXP**: ParamGrow's `ScaledQuestXP` for the enemy's level (= 45 + 5 × level, exactly what retail gave; enemies
  above you give no more). Enemies **below** you give less (`kill_exp_percent`): all of it down to 2 levels below,
  then 10 % less a level (retail: 70 % at 4 below, 60 % at 5, about 40 % at 7). The level is the synced one when
  synced. From Bob's Chronofoil captures (141 kills, two characters).
* **Kill chains** for enemies at or above your level: +0, 20, 25, 30, 40, then 50 % (the sixth kill on), and the next
  kill has 100, 80, 60, 40, 20, then 10 s to keep it going (`exp_chain_bonus`; it was +20/25/30 in a flat 60 s).
  Each counting kill sends ActorControlSelf 12 `ExpChain` (its place from 0, the window in hundredths) before the EXP
  message, as retail. In duties there are no chains, and players synced down get no kill EXP at all (retail).
* **The other bonuses**: rested EXP, the Armoury Bonus, worn items and food: [below](#bonuses-on-exp).
* **EXP packets:** the floating message's fourth value is the enemy (0xE0000000 for EXP from anything else); after a
  gain only SetEXP (ActorControlSelf 43: the EXP and rested pool) is sent, PlayerStats and the class info only on a
  level-up, whose message's fourth value is the level now (the synced one when synced).
* **Drops** (`resources/scripts/battle/Drops.lua`, by BNpcName): items from Garland Tools' data; chance and amount
  from recordings where known (anole 67 % ×3, ground squirrel 21 % ×2, trickster imp 11 %, counting Bob's 2026-10
  captures too), otherwise one 50 % roll (a guess). Central Shroud only so far. A drop is obtained directly with
  retail's **LootMessage** (fork opcode 190 on 2026.10.06, 32 bytes: kind 3, who, item, count → "You obtain ..."),
  then an ack (0xFFFFFFFF, 6). LootMessage's other kinds: 9 gil, 0/1 need/greed rolls and winners, 7 cast a lot, 2/8
  can't obtain.

Level-ups announce only the new levels (the message's third value is the previous level).

**Death and respawn** (Bob's captures, 1,581 deaths): the death animation (Kill), then **Defeated** (ActorControl 6,
the killer twice, an invalid ID for none) to everyone nearby 2.0 s later (Kawari: the one it hated most stands in for
the killer; it never sent Defeated before), DeadFadeOut 8.05 s after the death, DeleteActor 1.75 s after that (was 8 +
2 s). Respawns count from the deletion, in retail's steps by level (`mob_respawn_time`): 15.7 s for levels 1–4, 30.9 s
for 5–9, 61 s from 10 (retail also used 120.7 s at some spots of any level; Kawari used 120 s for everything).

## Bonuses on EXP

(2026-12-27, `ZoneConnection::gain_exp`, `ExpBonuses`, `armoury_bonus`, `worn_exp_bonus`, `rested_exp_part` in
`zone_connection/stats.rs`; untested in game.) What an EXP gain has on top of its own EXP, worked out from every EXP message
in Bob's Chronofoil captures: 60bb0f75's character got 20 % more than df31880a's for the same kills, syntheses and gathers,
from a helm. These rules give the EXP, the percentage shown and the rested EXP used of all 2,078 gains with a bonus they were
checked on (what they don't: [known issues](known-issues.md#bonuses-on-exp-2026-12-27-untested-in-game)).

| | How much | Enemies, duties' bosses | Crafting, gathering | FATEs | Quests, a first clear, gather or synthesis |
|---|---|---|---|---|---|
| **Chain** (a gather's boon too) | [above](#defeating-enemies), [Gathering](gathering.md) | yes | yes | | |
| **Armoury Bonus** | 100 % for a battle class below the highest of the player's battle classes, however far (277 kills of 277, levels 1 to 11, 86 and 87; none of the highest's); 50 % from 90, by the wiki | yes | no | yes | |
| **Worn items** | 20, 30 or 10 % each up to a level of their own (the synced one, synced: the Brand-new Ring's 30 worked again at 31 synced to 27); two add up | yes | yes | no | |
| **Food** | ItemFood's own column, 3 % for all | yes | yes | no | |
| **Rested EXP** | half the EXP | yes | yes | no | |

* All count from the EXP itself and add up, each rounded down, but the chain's part, which gets the Armoury Bonus too: a
  level 1 enemy's 50 is 124 with 25 % and 100 (12 for the chain, doubled), and the message says 150 %.
* **Rested EXP** is half the EXP; it takes three times that of the bar, in whole seconds (201,600 a bar), and gives what
  those seconds are worth: the whole half where they come out even (levels 1 and 2), else mostly one less. The message says
  50 %. A pool too short gives what it's worth, says what that came to, and is empty.
* **The items** are listed by their IDs (`WORN_EXP_BONUSES`, twelve): only their descriptions say so, no column does.
* Until then only the chain and rested EXP counted, the rested part was `floor(1.5 × EXP) − 1` at every level and shown as
  48 or 49 %, and nobody had an Armoury Bonus: a lower class's kills gave half of retail's EXP.

Tests `exp_bonuses`, `rested_exp`, `armoury_bonus_and_worn_items`.

## Healer engine and the White Mage kit

From the first fork merge (`dc63634`):

* Heals restore HP (Benediction heals to full). Spells cost MP from the Action sheet; Thin Air, Freecure and Swiftcast
  are consumed; Swiftcast makes the next cast instant and Presence of Mind cuts cast times by 20 %, on top of upstream's
  adjusted cast times (since 2026-12-28 as haste: recasts and auto-attacks too).
* Area actions hit every enemy or party member in range. DoTs, HoTs and MP-over-time tick every 3 s.
* The Lily gauge (Lilies, Blood Lily) with `spend_lily` / `spend_blood_lily`.
* Action scripts can see the caster's statuses (`get_effect`); refreshing a status no longer makes it expire early.
* All 36 Conjurer/White Mage actions and 6 role actions (`resources/scripts/actions/`), with 7.56 potencies;
  Global.lua has their status/trait IDs and `whmPotency` (Maim and Mend +10 %/+30 %) and `traitPotency`.
* Fixed: every action wiped the instance's queued tasks (an inverted `retain`).

Enemy skills added for the Central Shroud and the quest battles: Frost Breath, Ice Spikes, Blood Drain, Acorn
Armageddon (Heavy ~14 s), True Grit, Plaincracker, Hammer Beak, Snap Jaw and others (see `actions/003`–`actions/009`),
plus True Strike, Snap Punch, Fire, Thunder for the quest battle allies, and Bloody Claw, Rage of Halone and Spirits
Within for Underneath the Sultantree.

## Class and role actions, levels 1–50

Every action from level 1 to 50 of Gladiator/Paladin, Pugilist/Monk, Marauder/Warrior, Lancer/Dragoon, Archer/Bard,
Thaumaturge/Black Mage, Arcanist/Summoner, Scholar and Rogue/Ninja has a script now (131 new, 26 rewritten; Conjurer/White
Mage was already complete), plus the role actions up to 50 (Rampart, Provoke, Reprisal, Shirk, Interject, Low Blow,
Second Wind, Bloodbath, True North, Addle, Leg Sweep, Sleep, Rescue, Esuna). How they were checked:

* **Retail data:** Bob's captures only have Conjurer/White Mage player actions (and the healer role actions), so the
  others are from the 7.x game data: potencies are the tooltip text (the **max-level** values; each script says so, and
  the client's tooltip on Kawari shows the value at your level to compare), status IDs and durations from the Status
  sheet. 7.x player IDs where they differ from the old ones NPCs still use: Blizzard II 25793, Thunder II 7447, Wide
  Volley 36974, Leg Sweep 7863.
* **Shared IDs:** 18 actions are also used by quest battle NPCs (9, 53, 54, 56, 70, 75, 78, 97, 100, 106, 113, 141,
  142, 144, 147, 154, 156): their scripts keep the recorded NPC numbers unless `isPlayerCaster(player)` (the new
  `player.is_player`).
* **Combo steps** use `in_combo` for their combo potency and bonus (Riot Blade 330 and MP, Maim, Storm's Path/Eye, Vorpal
  Thrust, Gust Slash...). Traits: `classPotency(player, potency, TRAITS_...)` for Thaumaturge and Arcanist Maim and Mend
  and Archer's Increased Action Damage.
* **New engine methods:** `effects:provoke()` (top of the target's enmity), `effects:cleanse()` (removes the target's
  first status with Status.CanDispel), `effects:gaze()` (see Gazes), `effects:walk_to_caster(seconds, speed, pose)` (see Walked to the caster), `effects:on_party()` (see On the whole party), `effects:model_state(value)` (effect 56, which retail's Shiva's change of weapon carried: 86, 84, 87; what the client does with it isn't known), `effects:heal_over_time_self(status, duration,
  tick)` (a regen on the caster: quest battle 17's boss's drain gives it Regen, 158, for 21 s at about 90 a tick); players' `player.is_player`, `hp`, `max_hp`, `mp`, `max_mp` for scripts.
* **Second Wind** is potency 500 below level 94 (it was 800).
* **Potencies measured from synced party members** (Bob's Chronofoil captures: plain hits by players synced to 31,
  36, 50 and 80; within a job, damage ratios between actions are potency ratios, anchored on actions no trait changes,
  which agreed within 0–3 %): every untraited action Kawari scripts already had retail's tooltip value; the ones a
  trait at 54–94 raises had their max-level value, now retail's for 1–50: Fast Blade 150, Riot Blade combo 260, Heavy
  Swing 150, Maim combo 250, Storm's Path/Eye combo 380, True Thrust 170, Vorpal Thrust combo 240, Disembowel combo
  200, Jump 250, Piercing Talon 150 (enhanced 230), Bootshine 190, True Strike 270, Snap Punch 240, Twin Snakes 340,
  Demolish 280, Dragon Kick 250, Spinning Edge 180, Gust Slash combo 260, Aeolian Edge combo 280, Throwing Dagger
  120, Scholar's Ruin II 140, Art of War 150, Slice 260. Positionals measured: Snap Punch flank, Demolish
  and Aeolian Edge rear +60, Trick Attack rear +100 (done 2026-12-28, with the tooltips' potencies by level); Monk's Raptor's Fury +200, Coeurl's Fury +150; Astral Fire III ×1.8
  fire and ×0.7 ice; direct hit ×1.25, critical about ×1.55 at sync 50. Out-of-combo potencies of combo steps
  weren't measurable (almost no such hits).
* **Statuses checked against retail** (every status any action applied in the captures, with the scripts run under
  lupa): IDs and durations agreed for nearly every scripted action. Fixed: Sheltron is status 1856 (not 728);
  Temperance's damage reduction is the party's 1873 (1872, the White Mage's, is +20 % healing magic, not
  implemented); Rampart has no healing bonus below level 94; Firestarter and Thunderhead have no time limit, and
  Thunderhead is only granted when it isn't up (never by Umbral Soul); Shield Samba goes to the party; Cover's param
  20; True Grit's Blind 7 s and Acorn Armageddon's Heavy 15 s. Surging Tempest's refresh adds 30 s to the time left
  (up to 60) and eating again adds the food's time to Well Fed's (up to twice it), as retail; scripts can read a
  status's time left (`player:effect_time_left(id)`). The self-status effect (kind 15) carries 0x80 in its
  last byte, the target's EffectResult names the target, and ActorControl 20's source is left empty, as retail.
* **Raise and Resurrection** offer the dead target a revive (status 148, param 8, 60 s; the effect's second byte 20).
  Accepting it (client trigger 200 with 5) brings them back beside their raiser (the revive offer's source, where they
  stand as it's accepted: retail put the raised player within a yalm of the raiser in every one of 44 raises in Bob's
  captures, up to 21 yalms from where they died; Kawari had them get up where they lay, Bob's bundle of 2026-10-25) with 20 % of their HP and MP, Weakness
  (43, 100 s; Brink of Death 44 if already weakened) and status 418 (Transcendent, 5 s), through a warp with the raise's effect (181,
  warp type 5); returning to the starting point (8) gives full HP and MP and takes Weakness and Brink away (**out in the world that's
  the home point**, [Travel](travel.md#dead-out-in-the-world)). From
  Bob's captures (19 raises, 7 returns). Retail also lowers main stats by about 26 % under Weakness and 50 % under
  Brink (not done), stands the player up 3 s after the warp, and keeps Weakness through a death.
* **Aetherflow** (Arcanist/Summoner, 2026-10-22): Energy Drain fills it to two stacks (`gain_aetherflow`), Fester and
  Painflare spend one (`spend_aetherflow`); the client won't use Fester without a stack, so before this it couldn't be
  cast at all (Bob's 2026-10-22 bundle). It's the low two bits of the ninth byte of ActorGauge's data (retail: 0x02
  after each Energy Drain, 0x01 after the Fester after it, with Summoner's attunement flags in the other bits; Bob's
  Chronofoil capture of 2026-10-21), `job_gauge.rs`.
* **Carbuncle** (`server/pet.rs`): "Away" (PetAction 1, client trigger 1800) dismisses it as retail does: the owner
  gets ActorControlSelf 269 with the pet's BNpcName and 1, SetupPet with no pet, SetPetParameters 0 and 268 with the
  name and 0; the pet gets Kill and SetMode dead, DeadFadeOut 2.1 s later and is deleted 1.75 s after that (Bob's
  capture of 2026-10-21, three dismissals). Following its owner it walks straight on where the navmesh doesn't reach
  (as party bots do), and one more than 50 yalms behind (`PET_CATCH_UP_DISTANCE`, a guess: retail's only fell that far
  behind after teleports) is put beside its owner with an ActorSetPos, as retail puts it 1.9 yalms from its owner after
  a teleport. Other pet actions (Heel and the rest) are still only logged.
* **Job gauges** (`server/job_gauge.rs`, since 2026-11-10 beyond the Lilies and Aetherflow): counters the action
  scripts change by name (`effects:gauge_add("beast", 10)`, `effects:gauge_set("element", 3)`) and read
  (`player:gauge("beast")`), sent to the client in ActorGauge at FFXIVClientStructs' offsets (WarriorGauge.BeastGauge
  0x08, MonkGauge.Chakra 0x08, BlackMageGauge.ElementStance 0x0A and UmbralHearts 0x0B). Party bots keep their own
  (`PartyBot::gauge`, reset at a wipe).
  * **Warrior's Beast Gauge** (Global.lua `warGainBeast`/`warSpendBeast`): from The Beast Within (35) Maim's combo 10,
    Storm's Path's 20, Storm's Eye's 10, Mythril Tempest's 20 from 74, Infuriate 50; Inner Beast and Steel Cyclone
    spend 50, nothing under Inner Release. Infuriate gives Nascent Chaos only from 72 (it gave it at 50).
  * **Monk's chakra:** Steeled and Inspirited Meditation open one; from Deep Meditation (38) a critical weaponskill
    opens one (`server/action.rs`, `DEEP_MEDITATION_LEVEL`); Steel Peak and Howling Fist spend five. Perfect Balance's
    three stacks go one a weaponskill (`mnkUsePerfectBalance`; they never went before).
  * **Black Mage's Astral Fire and Umbral Ice** (Global.lua `blm*`, the official job guide's numbers for 7.x): Fire
    spells 40/60/80 % stronger in Astral Fire I/II/III and twice the MP without Umbral Hearts, free in Umbral Ice and
    10 % weaker a stack there; Ice spells free in Umbral Ice, 2,500/5,000/10,000 MP back on landing one there, 10 %
    weaker a stack in Astral Fire; no MP over time in Astral Fire (players and bots, `server/mod.rs`); Fire and Fire II
    a stack of Astral Fire (or Umbral Ice gone), Blizzard and Blizzard II the other way, Fire III and Flare Astral Fire
    III, Blizzard III Umbral Ice III, Transpose one of the other, Umbral Soul one more Umbral Ice and an Umbral Heart
    from 58, Freeze three hearts from 58; one stack at most before 20, two before 35. Thunderhead comes with a change of
    element (or one from none), as the client's tooltip says, where it came with every Fire and Blizzard.
* **Not there:** pets other than Carbuncle (no egis, no Eos, no
  demi-summons: their attacks come with the Summoner's spells), movement actions (Thunderclap,
  Rescue...), barriers absorbing damage, Bloodbath's lifesteal, Peloton for the party. See
  [Known Issues](known-issues.md#combat).

**Combat items** (`items/Items.lua`): potions (ItemAction 847: the % of max HP up to the cap), ethers (848, MP),
elixirs (849, their caps), status removal (842), food (844–846: Well Fed 48 with the ItemFood row, plus 10000 for HQ, and duration;
its stats above).

## The ARR jobs, levels 51–100

Since 2026-11-10 every action of Paladin, Warrior, Monk, Dragoon, Bard, Ninja, White Mage, Black Mage, Summoner and
Scholar from 51 to 100 has a script (about 230 new, from the official job guide's 7.x tooltips at level 100; each
script's header says so), and their job gauges are played out:

* **Gauge fields** (`lua::GaugeField`, 26 counters an array in `JobGauge::fields`, each with its range): beast, chakra
  (0-10), element, umbral_hearts, polyglot, paradox, astral_soul, enochian_timer, oath, opo_fury, raptor_fury,
  coeurl_fury, beast_chakra (three 2-bit slots), nadi, lotd (tenths of a second), firstminds_focus, repertoire,
  soul_voice, coda, ninki, kazematoi, mudras (three 2-bit slots), attunement, attunement_type, arcana, fairy; plus
  Aetherflow (`gain_aetherflow(n)`: two for Energy Drain, three for the Scholar's Aetherflow and Dissipation) and the
  Lilies. The server ticks two of them (`JobGauge::tick`, players and party bots, `server/mod.rs`): Life of the Dragon
  runs down, and from 70 a Black Mage in Astral Fire or Umbral Ice gets a Polyglot every 30 s (one at most at 70, two
  from 80, three from 98).
* **ActorGauge layout** (`job_gauge.rs`'s `to_packet_data`, at FFXIVClientStructs' offsets): data[0] is offset 0x07
  for the Paladin (Oath at data[1], 0x64 at 100 in Bob's captures) and the Summoner (AetherFlags at data[8]), 0x08 for
  the White Mage (Lilies); the others are assumed to be 0x07 like the Paladin's and Summoner's (`at()`), not yet seen.
* **Guaranteed critical and direct hits** (`effects:guarantee_critical()`, `guarantee_direct_hit()`): the hit's rolls
  are 0 (`server/action.rs`): Opo-opo form's Bootshine/Leaping Opo, Life Surge, Recitation's heals...
* **Paladin**: Oath 5 a landed auto-attack from 35 (`pldGainOath`, both auto-attack scripts), Sheltron, Holy Sheltron,
  Intervention 50; Fight or Flight gives Goring Blade Ready from 54, Requiescat / Imperator the Confiteor chain and
  Divine Might, Royal Authority the Atonement chain (`pldMagicPotency`).
* **Warrior**: Berserk / Inner Release make the next three weaponskills sure criticals and direct hits (`warBerserk`);
  Inner Release's Primal Rend, Primal Wrath, Primal Ruination; Infuriate's Nascent Chaos turns Fell Cleave and Decimate
  into Inner Chaos and Chaotic Cyclone.
* **Monk**: the Furies (Dragon Kick, Twin Snakes, Demolish give theirs, Bootshine, True Strike, Snap Punch spend them),
  one form at a time (`mnkShift`), the Beast Chakra under Perfect Balance from 60 (`mnkBeastChakra`), Masterful Blitz
  (three of one Elixir Field / Burst and the Lunar Nadi, three different Flint Strike / Rising Phoenix and the Solar,
  two kinds Celestial Revolution, both Nadi Tornado Kick / Phantom Rush), chakra on four critical weaponskills in five
  from 38 and every one from 74 (Deep Meditation II), Fire's and Wind's Reply after their Riddles.
* **Dragoon**: Life of the Dragon (Geirskogul from 70, 20 s, 15 % more damage: `drgDamage`), Nastrond and Stardiver in
  it, Life Surge's sure critical (`drgWeaponskill`), Dive Ready, Dragon's Flight, Starcross Ready, Firstminds' Focus
  for Wyrmwind Thrust.
* **Bard**: the songs (`brdStartSong`: one at a time, Repertoire from the weaponskills while one lasts with Soul Voice 5
  from 80, the Codas from 90), Pitch Perfect at the Minuet's Repertoire, Apex Arrow's Soul Voice and Blast Arrow,
  Hawk's Eye from Burst Shot (35 %; Burst Shot was upstream's stub without it), Barrage's Resonant Arrow, Radiant
  Finale's Radiant Encore.
* **Ninja**: the mudras (`ninMudra`: Ten 1, Chi 2, Jin 3, the IDs 18805-18807 retail's client sends for the second
  and third too), Ninjutsu casts what they make (`ninNinjutsuOf`: Fuma Shuriken, Katon, Raiton, Hyoton, Huton, Doton,
  Suiton, Goka Mekkyaku and Hyosho Ranryu under Kassatsu, Rabbit Medium for a repeated mudra), Shadow Walker for
  Trick Attack / Kunai's Bane and Meisui, Raiju after Raiton, Ninki from 62 (Bunshin, Bhavacakra, Zesho Meppo...),
  Kazematoi.
* **Black Mage**: Enochian (56: 5 % more in either element, up to 27 % from 96), Polyglot (Foul, Xenoglossy,
  Amplifier), Paradox (switching from Astral Fire III or from Umbral Ice III with three hearts, from 90), Astral Soul
  (Fire IV, Flare three) for Flare Star, Fire IV / Despair / Blizzard IV; Manafont also gives Astral Fire III, three
  Umbral Hearts and Paradox, as the job guide says.
* **Summoner**: the arcana (Aethercharge, and from 58 the demi-summons' trance: `arcana`), the summons (`smnSummon`:
  Ruby / Topaz / Emerald Carbuncle, Ifrit, Titan, Garuda, their IIs from 90) attuning it, the gem spells retail's
  client sends (Ruby/Topaz/Emerald Ruin I-III, Rite, Outburst, Disaster, Catastrophe, 25808-25834: `smnGem`), the
  Favors (Mountain Buster, Slipstream, Crimson Cyclone - Crimson Strike), Further Ruin for Ruin IV, Searing Light's
  Ruby's Glimmer, Dreadwyrm / Firebird / Lightwyrm Trance's spells with the demi's own attack (`smnDemiHit`: no pets).
* **Scholar**: Aetherflow three stacks, spent by Energy Drain, Lustrate, Sacred Soil, Indomitability and
  Excogitation (none under Recitation, whose heals are critical: `schSpendAetherflow`), 10 Faerie Gauge each from 70
  (Aetherpact spends it), Dissipation, Chain Stratagem's Impact Imminent for Baneful Impaction, Seraphism's
  Manifestation and Accession. The fairy and Seraph aren't there: Fey Blessing and Consolation are the Scholar's own.
* **White Mage**: Liturgy of the Bell ended early (28509) heals 200 a stack left.

How they were checked: run under lupa against each job's rotation (a harness running the real scripts with a mock
EffectsBuilder, every level band and one or three targets, no errors) and against retail's uses in Bob's captures
where there were some (Paladin, Warrior, Monk, Dragoon, Black Mage, Summoner, Scholar and White Mage at 80-89).

## The jobs from Heavensward on, levels 1–100

Since 2026-11-10 Dark Knight, Gunbreaker, Machinist, Samurai, Dancer, Reaper, Viper, Red Mage, Pictomancer,
Astrologian and Sage have every action scripted (436 new scripts and 18 of upstream's stubs replaced, from the official job guide's 7.x text: level-100 numbers,
with the lower ones its traits list below their levels through `tierPotency`, Maim and Mend and Increased Action Damage
by level through `levelPotency`; status IDs from Boss Mod's lists and the statuses the actions put on in Bob's captures).
Each job's helpers are in Global.lua (`drk*`, `gnb*`, `mch*`, `sam*`, `dnc*`, `rpr*`, `vpr*`, `rdm*`, `pct*`, `ast*`,
`sge*`), and its gauge is played out:

* **Gauge fields** (`lua::GaugeField`, 64 now): blood, darkside (tenths of a second, run down by `JobGauge::tick`),
  dark_arts; cartridges (two, three from 88, six under Bloodfest); heat, battery; feathers, esprit, dance_steps (three
  bits a step), step_index; kenki, sen (1 Setsu, 2 Getsu, 4 Ka), meditation, kaeshi; soul, shroud, lemure, void;
  offerings, coils, tribute; white_mana, black_mana, mana_stacks; palette, white_paint, canvas (the motifs: 1 Pom, 2
  Wing, 4 Claw, 8 Maw, 16 hammer, 32 starry sky), creature (depictions 1-4, portraits 16 Moogle, 32 Madeen); ast_cards
  (three cards, four bits each), ast_arcana, ast_draw; addersgall (one every 20 s from 45, `tick`), addersgall_timer,
  addersting, eukrasia. Three are the server's only, not shown: shadow_hits (the Dark Knight's simulacrum), pet_hits
  and pet_potency (the Machinist's turret and queen).
* **ActorGauge** at FFXIVClientStructs' offsets less 7 (`at`), which the Dark Knight's packets in Bob's captures
  confirm (DarksideTimer, 0x0A, at data[3..5]: 0x7530 after an Edge of Darkness) as the Black Mage's do (ElementStance,
  0x0A, data[3]: 0xFF in Umbral Ice I).
* **Pets** aren't on the server, so their attacks come with the job's own weaponskills: the Dark Knight's Living
  Shadow (six hits, 420 each, Shadowbringer's 570 and Disesteem's 620 among them), the Machinist's Rook Autoturret
  (four, 84 a hit at 50 Battery) and Automaton Queen (six, 262 at 50 Battery, 197 before Crowned Collider at 86), twice
  that at 100 Battery; Rook / Queen Overdrive lands what's left at once.
* **Instant casts** (`action.rs`'s `INSTANT_CASTS`): Dualcast (the Red Mage's spells give it, `rdmDualcast`, and spend
  it), Acceleration for Verthunder, Veraero (III), Scatter and Impact, Enhanced Harpe, Rainbow Bright for Rainbow Drip,
  Lightspeed. The server's cast bar was the full cast before.
* **Wildfire**: 240 for each of the Machinist's next six weaponskills, as they land (its end isn't marked on the
  server).
* **The Dancer's dance**: Standard / Technical Step draws its steps at random into the gauge, each step is done if
  it's the one due, and the finish the client sends (16191-16192, 16193-16196 for one to four steps) hits for its
  step count; Technical Finish's party buff comes with 33215-33218, which retail's client sends straight after the
  finish (always 33218 after 16196 in Bob's captures).
* **Retail's client IDs**: Enchanted Riposte, Zwerchhau and Redoublement under Magicked Swordplay as 45960-45962 (Bob's
  captures, Red Mages at 80-89, four each, as many as Manafication allows; scripted as the plain ones).
* **Combos** (`RotationState::last_combo`, party bots): only combo steps (an action with ActionCombo, or one another's
  ActionCombo names) carry a bot's combo on or break it, as players' already did (`takes_part_in_combos`): Gnashing
  Fang, Burst Strike, Sonic Break and the like between leave it be. Retail's Gunbreakers at 80-89 used Keen Edge 279
  times, Brutal Shell 268, Solid Barrel 253 with 123 Gnashing Fangs among them; the bots broke the combo at each.
* **Buffs and mitigation** (`modifiers.rs`): No Mercy, Fugetsu, Hunter's Instinct, Arcane Circle, Standard and
  Technical Finish, Embolden, Divination, The Balance and The Spear, Starry Muse (and Brotherhood, Riddle of Fire,
  Searing Light) on damage dealt; Death's Design on the target; Shadow Wall, Dark Mind, Oblation, Dark Missionary,
  Camouflage, Nebula, Great Nebula, Heart of Light / Stone / Corundum, Tactician, Shield Samba, Collective
  Unconscious, The Bole, Sun Sign, Kerachole, Taurochole, Holos, Expedient, Intervention, Passage of Arms and Divine
  Veil on damage taken; Superbolide's invulnerability, Living Dead's HP floor; The Arrow, Krasis, Physis II and
  Protraction on healing.
* **Raises**: Ascend, Egeiro and Verraise offer the revive as Raise does.

How they were checked: every script run under lupa at levels 1, 50, 80 and 100 with empty and full gauges (no errors),
and each job's rotation simulated with the real scripts at every band against one and three targets (every GCD used;
the Red Mage's casts instant under Dualcast). Against retail's players at 80-89 in Bob's captures: the Dark Knight's
Hard Slash, Syphon Strike, Souleater and Bloodspiller about 6 a minute each (retail 216, 211, 193, 215 uses), the
Gunbreaker's Keen Edge - Brutal Shell - Solid Barrel 4.7 / 4.3 / 4.3 with Gnashing Fang 2 (279 / 268 / 253 / 123),
the Samurai's Hakaze 6, Shinten 6.7, Gekko 3, Yukikaze 3, Kasha 2.7, Midare 2.3 (85, 67, 44, 39, 42, 34).

### Potencies by level

A trait changes many potencies on the way to 100, and the game's own tooltips carry the level of each change (the
ActionTransient sheet's text, whole in the Chinese and Korean clients' exports). **`questkit potencies`** runs every action
script at every level, in and out of its combo, from its side, and under each status and gauge it asks about, and sets what
it hits, heals and ticks for against the tooltip there. On 2026-12-29 185 of the players' scripts differed somewhere (Bob:
"Many later jobs still have wrong potencies at low levels"), 129 of them in a number, and each now has its tiers
(`tierPotency`). At level 100 those tooltips say what the English ones do, all 565 of them. Among the changes below 84:
Royal Authority 360 for 460, Souleater 320 for 480, Heated Clean Shot 360 for 420, Fell Cleave 520 for 580. Above it the
classes' first actions had stayed at their low-level numbers (Fast Blade 150 for 220).

What it still lists is no hit of the action's own: a cure when a status ends, a pet's, what a status adds elsewhere
([Known Issues](known-issues.md#combat)).

### The Samurai

Checked against retail on 2026-12-28 (Bob: "something doesn't feel right about these samurai actions … you should have
comparison with retail"), his fight in quest battle 157 on the server beside the 437 Samurai actions of the three captures
of 2026-12-27 (5f05f877, df31880a, 60bb0f75), all at 50. What other levels do is from the game's own tooltips, which carry
the level each number changes at; at 50 they and the captures agree.

| | Potency (out of combo / in it) | From |
|---|---|---|
| Hakaze | 180, 200 | 1, 66 |
| Jinpu, Shifu | 100 / 260, 120 / 280, 140 / 300 | 1, 66, 94 |
| Yukikaze | 100 / 280, 110 / 290, 160 / 340 | 50, 84, 94 |
| Gekko (rear), Kasha (flank), +50 from there | 100 / 310, 110 / 320, 160 / 370 | 30 / 40, 84, 94 |
| Mangetsu, Oka | 100 / 120 | 35, 45 |
| Enpi | 100; enhanced 260, 270 | 15; 56, 94 |
| Higanbana | 200 and 45 a tick, 50 | 30, 94 |
| Midare Setsugekka, Kaeshi: Setsugekka | 620, 680 | 50 / 74, 94 |
| Ogi and Kaeshi: Namikiri | 860, 1,000 | 90, 94 |
| Shoha | 560, 640 | 80, 94 |

* **Fugetsu** and **Fuka** are 10 %, 13 from 78 (above: strength, haste). Fuka on: GCD 2.22 s for 2.46, Iaijutsu 1.6 s for
  1.76, an auto-attack every 2.4 s for 2.6.
* **Iaijutsu** cast in 1.3 s flat from 74, which neither speed nor Fuka changes (51 of 51; `client_rules::fixed_cast_ms`).
* **Kenki** comes in at 52: Yukikaze 10 (15 from 62), Gekko, Kasha, Mangetsu, Oka and Enpi 5 (10); Hakaze, Jinpu, Shifu,
  Fuga and Gyofu give their 5 only from 62. Third Eye gives 10 when it cuts a hit, and is gone with it
  (`modifiers::SPENT_ON_A_HIT`); Tengentsu the same, and leaves its Foresight 9 s.
* **Meditate**: 10 Kenki every 3 s of its 15 in battle, and from 80 a stack of Meditation with each. No capture has one: the
  rate is a guess from its tooltip.
* **Meditation** comes in at 80 (Iaijutsu), 90 (Ogi Namikiri): the gauge had one after a Higanbana at 50.
* **Meikyo Shisui** goes with every weaponskill but the Iaijutsu and Ogi Namikiri, Hakaze too.
* **Tsubame-gaeshi** has a status for each Iaijutsu it repeats: 3852 Goken, 4216 Setsugekka, 4217 and 4218 the Tendo ones
  (what the Action sheet has each Kaeshi cost), so the client offers the right one.

## Adding a monster or skill

1. Record it (Kawari Recorder → Monsters tab: level, HP per level, skills, damage to players at your level).
2. Timeline: `resources/timelines/<Name>_<BNpcBase>.json` with its hitbox, auto-attack, `damage_to_players`,
   timepoints.
3. Skill script: `resources/scripts/actions/<id / 100>/<Name>_<id>.lua`, potency relative to its auto-attack.
4. Drops: `Drops.lua` by BNpcName.
5. Fixed spawns: the zone's drop-in.

## What an NPC's action does to its user, and whom it holds

(2026-12-25, from The Reason Roaille's battle, Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877.)

* **A rush** (`effects:rush_to_target(row)`, effect kind 33, `server/rush.rs`): the action takes its user to its target by
  the Attract sheet's row. Retail's grappling machine (BNpcBase 3509, action 3086, row 51: 15 yalms a second, 20 at the
  most), six times: the ActionEffect; 0.63 s later the packet `NpcRush` (the way it faces, how long, where to), which the
  client moves it by; an ActorMove to the same spot 0.1 s after that time. It stopped 2.42 to 2.51 yalms short of its
  target's middle. It does nothing else meanwhile (`Instance::busy_npcs`.)
* **A line between two** (`effects:channel(row)`, kind 56): the Channeling sheet's row, from the action's user to its
  target, till the user falls.
* **A hold that ends with its holder** (`modifiers::ENDS_WITH_ITS_SOURCE`): 609 (Seized) stops its bearer
  (`is_incapacitated`; retail sent no SetTargetable) and ticks for 500, and goes the moment whoever gave it falls; 279
  (Rehabilitation, 1000 a tick) the same way.
* **Boost** (203, its parameter a percent): the next special attack its bearer lands does that much more, and spends it
  (`modifiers::boost`; the attack's script calls `effects:consume_effect(203)`.) One that hits no one leaves it, and an
  auto-attack neither has it nor spends it.

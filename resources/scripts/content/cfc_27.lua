-- Snowcloak
--
-- From Bob's Chronofoil captures of 2026-12-23 with Duty Support, at 50: 44b21690 (visit 0.4, 23.6 minutes, a White
-- Mage, during quest 75, which unlocks it), ae9f13ce (0.1, 25.3 minutes, a Paladin: three wipes to the trash and one to
-- the last boss) and 7cf9b2be (1.1, 20.9 minutes, a Summoner), read with `questkit chronofoil --battle`, `npc-audit`
-- and packet by packet; and The Scrub's guide (his transcript, the same day) for what they didn't show. Three pulls of
-- the first boss, four of the second, five of the last. What's still a guess is said where it stands and in
-- docs/src/fork/known-issues.md. Numbers only; names and text are the game's.
--
-- Up a pass of falling ice to five wolves, whose bear drops the key of the first boss's gate; over ice bridges the wind
-- blows across, past walls of snow that crumble as you come, to the second; through a cave that lets its enemies out in
-- waves, and past harriers who drink dragon's blood, to the finger that opens the last boss's door.
--
-- Written with the dungeon framework (content/lib/Dungeon.lua, loaded first): the rooms, pulls, falls and wipes are
-- declared below; the bosses' moves are on its clock from each pull (`D:after`), which a fall or a wipe drops.
-- Seconds in comments are from a pull unless they say otherwise.

-- ---- What stands where ----

-- The bosses' rooms. All three have the same EObjs (2002872 a wall, 2002735 a line), so they go by layout ID.
-- PlaceNames of logs 2012 to 2014. Their floors are Boss Mod's arenas (github.com/awgil/ffxiv_bossmod,
-- BSD-3-Clause), a yalm in.
BOSS1 = 4725664
BOSS1_WALL = 4725551
BOSS1_LINE = 4725550
BOSS1_PLACE = 1395
BOSS1_WAY_ON = 4725554
BOSS1_FLOOR = { x = 56.4, z = -88.5, half_x = 17.0, half_z = 17.0, round = true }
BOSS1_MIDDLE = { x = 56.17, y = -2.33, z = -88.33 }
BOSS1_HELPER = 5009739
BOSS1_HELPERS_AT = { x = 52.016, y = -2.5, z = -90.081 }
BOSS2 = 9269350
BOSS2_WALL = 4725658
BOSS2_LINE = 4725657
BOSS2_PLACE = 1396
BOSS2_WAY_ON = 4725661
BOSS2_FLOOR = { x = -98.1, z = -115.6, half_x = 18.5, half_z = 18.5, round = true }
BOSS2_MIDDLE = { x = -98.53, y = 10.64, z = -115.53 }
BOSS3 = 9269515
BOSS3_WALL = 4729357
BOSS3_LINE = 4729353
BOSS3_PLACE = 1398
BOSS3_FLOOR = { x = 1.0, z = 65.0, half_x = 24.0, half_z = 24.0, round = true }
BOSS3_MIDDLE = { x = 0.99, y = 40.09, z = 64.99 }
BOSS3_HELPER = 9269573
-- The helpers with no layout ID on retail (BNpcBase 9020).
HELPER = 99009020
-- The duty's music, and a boss's (none was sent for the last.)
BGM = 233
BGM_BOSS = 206

-- Where the shortcut by the entrance (2000700) takes whoever uses it: where retail put Bob after his wipes. It moves on
-- as a boss is pulled and again as he falls. (The first is a guess, where he stood before the first boss's line: nobody
-- was sent back while that was the last one met.)
SHORTCUTS = {
    { x = 45.4, y = -1.7, z = -68.8, rotation = 2.65 },
    { x = -70.73, y = 7.96, z = -106.17, rotation = -1.8326 },
    { x = -34.72, y = 40.0, z = 65.33, rotation = 1.5708 },
}
SHORTCUTS_AFTER = {
    { x = 57.93, y = -2.5, z = -102.5, rotation = 3.1416 },
    { x = -109.5, y = 10.5, z = -97.17, rotation = -0.7855 },
}

-- The first key: the bear that comes as the last of five wolves falls (0.45 s after) drops it where it falls (0.45 s
-- after its log), and it opens the gate, behind which the first boss is brought in. The second: the last of the four
-- before the last door.
WOLVES = { 4725529, 4725531, 4725532, 4725533, 4725534 }
BEAR = 5018296
BEAR_AFTER = 0.45
BEAR_NAME = 3028
EOBJ_KEY1 = 2004225
KEY1_ARGS = 1538
KEY1_ITEM = 2001447
EOBJ_GATE1 = 2004203
EOBJ_KEY2 = 2004226
KEY2_ARGS = 67074
KEY2_ITEM = 2001448
KEY2_NAME = 3035
EOBJ_GATE2 = 2004224
KEY_AFTER = 0.45
LOG_DROPPED = 2069
LOG_OBTAINED = 2031
LOG_GATE1 = 2374
LOG_GATE2 = 2375
-- (2.0 s each on retail; the bars' kinds are Haukke Manor's keys' and doors', whose times are the same.)
EVENT_ACTION_PICK_UP = 21
EVENT_ACTION_OPEN = 24

-- DirectorVars: how far (1 the key, 2 the first boss, 4 the second, 8 the second key, 16 the last), the same with the
-- next to do, and the key held (1, 2, or 0.)
VAR_DONE = 0
VAR_SHOWN = 1
VAR_KEY = 2

-- The falling ice (BNpcBase 3397): spawned over its spot, 0.6 to 0.9 s after ActorControl 36 and 3160 (2.7 s), 5.1 s
-- after that 3200 (2.7 s), gone 4.1 s after it lands. The two on the way up came as the player was 20.3, 22.7 and 23.4
-- yalms from the first and 14.6, 13.8 and 12.6 from the second (three runs), whoever of the others was nearer.
ICE_ON_THE_WAY = {
    { layout = 4725519, x = 64.55, z = 39.79, near = 22.5 },
    { layout = 4725523, x = 52.2, z = 25.35, near = 14.0 },
}
ICE_CAVE = { 4729341, 4729342 }
ACTION_ICE_FALLS = 3160
ACTION_ICE_BURSTS = 3200
ICE_FALLS_AFTER = 0.7
ICE_BURSTS_AFTER = 5.1
ICE_GONE_AFTER = 7.1
CONTROL_APPEARS = 36

-- Walls of snow and ice: ActorControl 413 [4, 8] as one crumbles (`director:eobj_timeline`), what stood behind it out a
-- moment later. `near`: as a player comes that near it, the same place in all three runs to a yalm or two (20.8, 20.1,
-- 20.5; 23.0, 22.5, 21.9; 21.7, 22.0, 20.1; and 19.7, 19.5, 19.7 to the fourth), whatever still fought.
STATE_CRUMBLES = { 4, 8 }
STATE_BACK = { 1, 2 }
WALL_AFTER_THIRD_PACK = 4725547
THIRD_PACK = { 4725542, 4725543, 4725544 }
SNOW_WALLS = {
    { wall = 4725562, x = 32.62, z = -117.58, near = 20.5, spawns = { 4725569 }, after = 1.75 },
    { wall = 4725567, x = 5.65, z = -107.76, near = 22.5, spawns = { 4725571 }, after = 1.75 },
    { wall = 4725588, x = -50.19, z = -94.79, near = 21.5, spawns = { 4995845 }, after = 1.85 },
}
BOSS2_COMES_WALL = { wall = 4725582, x = -39.83, z = -155.59, near = 19.7, spawns = { 4725579 }, after = 0.2 }
BOSS2_COMES_PACK = { 5032596, 5032598, 5040740 }
WALL_BEFORE_BOSS2 = 4725587
PACK_BEFORE_BOSS2 = { 4725595, 4725599, 4725600 }
-- Those between the first boss and the second, brought in 0.36 s after it falls.
AFTER_BOSS1 = { 4725600, 4725599, 4725595, 4725577, 4725576, 4725575 }
AFTER_BOSS1_AFTER = 0.36

-- The winds across the bridges: 413 [4, 8] as one blows, [1, 2] 5.02 s later as it drops, and so on (447 times in three
-- runs), from when the player first came by (12.0, 12.4 and 10.9 yalms from its object; 18.0, 17.3, 16.8; 13.2, 10.5,
-- 11.7), through a wipe too. The second and third are told to drop as the second boss is pulled (every pull), and one
-- that wasn't blowing then never blows again; one that was drops at once but keeps its beat, and blows on (the third at
-- 44b21690's first pull; every other was still, and stayed so.) The first never stops. Whoever stands in
-- one has Frostbite (285, no time of its own) until it drops or they leave it, about 300 every 3 s. Where each blows is
-- Boss Mod's (BossmodReborn's module of the pack, BSD-3-Clause: `x`, `z` and `towards` in degrees, 17 yalms long
-- and 17 to each side.)
WINDS = {
    { eobj = 5018301, near_x = 1.84, near_z = -135.72, near = 12.0, x = 1.5, z = -140.75, towards = -135.0 },
    { eobj = 4725581, near_x = -30.98, near_z = -162.84, near = 17.5, x = -31.462, z = -167.332, towards = -36.0 },
    { eobj = 4725584, near_x = -53.24, near_z = -135.33, near = 12.0, x = -51.839, z = -132.241, towards = -13.0 },
}
WIND_FOR = 5.02
WIND_LONG = 17.0
WIND_WIDE = 17.0
STATUS_FROSTBITE = 285
FROSTBITE_TICK = 300

-- The cave: as the player comes in (17.6 yalms from its middle), four of its walls open and those behind come for the
-- party, the next pack beyond it there too. As they've fallen the alcove's four come one by one, 2.0 s apart from 2.0 s
-- on, their walls 0.13 s before each, and ice 2.0 s after the last; as they have, the cyclops, 0.45 s after its wall,
-- and ice 2.0 s after it; as it has, 2.0 s after, the way on, and 0.2 s after that both ices and the first aevis.
CAVE_MIDDLE = { x = -58.0, z = 0.0 }
CAVE_NEAR = 17.8
CAVE_WALLS = { 4729294, 4729295, 4729283, 4729284 }
CAVE_FIRST = { 4729303, 4729302, 4729316, 4729315 }
BEYOND_THE_CAVE = { 4729347, 4729348, 5032848 }
ALCOVE = {
    { wall = 4729287, layout = 4729307, at = 2.0 },
    { wall = 4729285, layout = 4729304, at = 4.0 },
    { wall = 4729290, layout = 4729314, at = 6.0 },
    { wall = 4729289, layout = 4729313, at = 8.0 },
}
ALCOVE_SPAWN_AFTER = 0.13
-- How each comes in (`D:comesIn`), the same line in all three runs: from where it's let out to where it first turned for
-- someone. The two up on the ledges and two of the alcove's jump down.
COMES_IN = {
    [4729302] = { from = { -90.1, 28.4, -26.2 }, way = { { -74.6, 28.6, -17.2 } } },
    [4729303] = { from = { -89.0, 28.4, 0.3 }, way = { { -72.1, 28.5, -6.1 } } },
    [4729315] = { from = { -74.8, 39.0, 18.8 },
        way = { { -73.7, 39.1, 15.9 }, { -72.4, 37.8, 5.1 }, { -72.3, 28.5, 4.8, true } } },
    [4729316] = { from = { -43.0, 39.0, 17.9 },
        way = { { -44.8, 39.2, 15.2 }, { -47.9, 38.0, 5.4 }, { -48.2, 28.5, 5.0, true } } },
    [4729307] = { from = { -43.3, 28.4, 13.8 }, way = { { -50.9, 28.4, 4.1 } } },
    [4729304] = { from = { -75.4, 28.6, 17.3 }, way = { { -73.5, 28.6, 10.9 }, { -73.0, 28.5, 8.1 } }, speed = 9.0 },
    [4729314] = { from = { -94.9, 39.7, 2.0 },
        way = { { -92.5, 39.7, 1.1 }, { -81.0, 36.6, -4.8 }, { -80.0, 28.5, -5.2, true } } },
    [4729313] = { from = { -96.0, 37.5, -11.6 },
        way = { { -91.8, 37.2, -11.5 }, { -80.1, 33.3, -12.2 }, { -78.8, 28.5, -12.2, true } } },
    [4729310] = { from = { -30.1, 28.4, -8.3 }, way = { { -38.6, 28.5, -8.7 } } },
}
ALCOVE_ICE_AT = 10.3
CYCLOPS = 4729310
CYCLOPS_WALL = 4729288
CYCLOPS_AFTER = 0.45
CYCLOPS_ICE_AT = 2.3
CAVE_WAY_ON = 4729286
CAVE_WAY_ON_AT = 2.0
FIRST_AEVIS = 4729317
FIRST_AEVIS_AT = 2.2

-- The harriers (BNpcBase 3361): one that finishes Dragon's Blood (2224) is an aevis (3362), whole, where it stood: it's
-- let go of (SetTargetable off, faded out) 1.07 s after its cast lands, the aevis there 0.15 s later and after whoever
-- it was after, itself gone 1.2 s after that.
ACTION_DRAGONS_BLOOD = 2224
HARRIERS = { [4729347] = 4729349, [4729348] = 4729350 }
HARRIER_NEXT = { [4729349] = 4729347, [4729350] = 4729348 }
AEVIS_AFTER = 0.57 -- from the script's hearing of it, 0.5 s after it lands
AEVIS_SPAWNS_AFTER = 0.15
HARRIER_GONE_AFTER = 1.3
-- What they say as they take someone on (NpcYell), one of two each.
YELLS = {
    [4729347] = { 2267, 2268 }, [4729348] = { 2267, 2268 },
    [4729317] = { 2270, 2271 }, [4729349] = { 2270, 2271 }, [4729350] = { 2270, 2271 },
    [5032848] = { 2270, 2271 }, [5118448] = { 2270, 2271 },
}

-- The small sprites before the cave (BNpcBase 3385): 3156 (3.7 s, round it, itself too), and it falls 2.05 s after
-- it lands (five of five.)
ACTION_SELF_DESTRUCT = 3156
SPRITE_FALLS_AFTER = 1.55 -- from the script's hearing of it, 0.5 s after it lands
SPRITES = { [5032840] = true, [5032841] = true, [5032842] = true, [5032843] = true, [5032844] = true }

-- The cutscenes: 648 as the party passes the second gate (the last boss there 2.1 to 2.4 s into it), 649 at the clear.
CUTSCENE_BOSS3 = 648
CUTSCENE_BOSS3_PARAMS = { 1, 107, 1, 0 }
BOSS3_COMES_AFTER = 2.2
-- (-48.2, -49.7 and -49.5 as it began.)
PAST_GATE2_X = -50.0
CUTSCENE_CLEAR = 649
CUTSCENE_CLEAR_PARAMS = { 1, 18, 0, 0 }
-- Duty Support's members as event NPCs once it's cleared: theirs only, not for a party of bots (Bob, 2026-12-23.)
AFTER_CLEAR = { 9415669, 9415668, 9415667 }
AFTER_CLEAR_AFTER = 3.4

-- What the coffers held in the three runs (item IDs.)
LOOT = {
    [392] = { { 9391 } },
    [393] = { { 9389 }, { 6248 }, { 6247 } },
    [394] = { { 6237 }, { 9387 }, { 6241 } },
    [395] = { { 9388 }, { 9388 }, { 6245 } },
}
COFFER_BOSS1 = 392
COFFERS_BOSS2 = { 394, 393 }
COFFER_CLEAR = 395

-- ---- The first boss ----
-- Snow Drift (3080, 4.7 s) at 14.2, 48.8 and 85.5, from the room's middle, where he stays till his next Cold Wave:
-- 2.05 s after it lands a helper's 3079 on everyone, and whoever isn't moving then is Frozen (3286, 120 s) once more;
-- the fourth is Deep Freeze (the guide). Ice Guillotine (3084), a cone at the tank, 2.13 s after that. Then, 13.0 s
-- from the Snow Drift's start, the frost bomb; or once, Tundra (3082; at 12.7, 12.9 and 15.8 s): ice round the room
-- 5.0 s after it begins, Frozen for whoever touches it. It was the second round's all three times, with him at 35, 38
-- and 37 % when the bomb would have come, and the third round had its bomb again (at 4 %): so it goes by his health, as
-- the guide has it (30 %, it says), and the line is somewhere from 38 % up. Cold Wave (3083, 2.7 s) 22.6 s from the Snow
-- Drift, or 8.9 from the Tundra (8.8, 8.9, 9.9), with his helpers' 3111 (3.7 s) under some of the party but the tank,
-- Frozen once more for whoever it hits (0.6 s after); and the next Snow Drift 12.0 s after it.
ACTION_SNOW_DRIFT = 3080
ACTION_SNOW_DRIFT_LANDS = 3079
ACTION_GUILLOTINE = 3084
ACTION_TUNDRA = 3082
ACTION_COLD_WAVE = 3083
ACTION_COLD_WAVE_LANDS = 3111
ACTION_BOMB = 3085
SNOW_DRIFT_FIRST = 14.2
SNOW_DRIFT_LANDS_AT = 7.04
GUILLOTINE_AT = 9.17
BOMB_AT = 13.0
-- (A guess: anything from 38 to about 75 % would do for the three runs.)
TUNDRA_BELOW = 40
TUNDRA_ICE_AFTER = 5.04
COLD_WAVE_AT = 22.6
COLD_WAVE_AFTER_TUNDRA = 8.9
COLD_WAVE_LANDS_AFTER = 4.6
COLD_WAVE_RADIUS = 8.0
-- The first fell on two, three and one of them, every later one (three) on one: three picks that can fall on the same
-- one is a guess that fits.
COLD_WAVE_FIRST_PICKS = 3
COLD_WAVE_PICKS = 1
NEXT_SNOW_DRIFT = 12.0
BOMB = 4979783
-- (Broken 2.4 to 4.0 s after it came, all three; when it goes off is a guess, and its cast, 3 s, Boss Mod's.)
BOMB_GOES_OFF_AFTER = 20.0
BOMB_CAST = 3.3
TUNDRA_ICE = 4979784
TUNDRA_INSIDE = 12.0 -- Boss Mod's, from its floor's middle
TUNDRA_AGAIN = 3.0 -- a guess: how soon it freezes one who stays in it once more
STATUS_FROZEN = 3286
FROZEN_SECONDS = 120.0
FROZEN_MOST = 4
STATUS_DEEP_FREEZE = 3479
DEEP_FREEZE_SECONDS = 10.0
DEEP_FREEZE_TICK = 345
-- Standing still: no further than this between two looks (half a second; a walk is 1.2 yalms.)
STILL = 0.15
-- Duty Support's spots (the same each time.) They step to one side and back, twice, as the Snow Drift lands, gather
-- before the Cold Wave and run out of it.
DRIFT_SPOTS = { tank = { 56.2, -92.3 }, melee = { 52.2, -86.4 }, ranged = { 60.2, -86.4 }, healer = { 56.2, -84.3 } }
DRIFT_STEP = { tank = { 59.2, -91.4 }, melee = { 52.2, -89.3 }, ranged = { 58.2, -85.4 }, healer = { 53.1, -85.3 } }
WAVE_GATHER = { tank = { 56.2, -89.3 }, melee = { 56.2, -87.3 }, ranged = { 57.1, -87.3 }, healer = { 55.2, -87.3 } }
WAVE_OUT = { tank = { 56.2, -98.3 }, melee = { 46.2, -87.3 }, ranged = { 66.1, -87.3 }, healer = { 56.2, -78.4 } }

-- ---- The second boss ----
-- Buffet (29585) at 4.1; Northerlies (29582) from the room's middle at 13.7, which brings snowballs 6.15 s after it
-- begins: four the first time, six from then on. He breathes on one of the four (29583, 8.4 s) or two of the six (8.6
-- and 12.2 s), across from each other, each growing 0.9 s later (ModelScale 11). Updrift (29584) with their helpers'
-- 29589 (a large one's, 15 yalms) and 29590 (a small one's, 2) at 10.5 (14.3) s, the snowballs' own 29587 or 29588
-- 5.1 s later, all gone 5.1 s after that. Then Spin (29586) from the middle and, 3.0 s after it, a helper's ring
-- (29591); Frozen Spike (25583, a helper's 29592 on each of the party under Lockon 67) 7.4 s after the Spin begins. The
-- next Northerlies at 44.4 s; after six it's at 57.4, a Buffet between at 25.4.
ACTION_BUFFET = 29585
ACTION_NORTHERLIES = 29582
ACTION_ICY_WIND = 29583
ACTION_UPDRIFT = 29584
ACTION_LARGE_FALLS = 29587
ACTION_SMALL_FALLS = 29588
ACTION_LARGE_BURSTS = 29589
ACTION_SMALL_BURSTS = 29590
ACTION_SPIN = 29586
ACTION_RING = 29591
ACTION_SPIKE = 25583
ACTION_SPIKE_LANDS = 29592
LOCKON_SPIKE = 67
SNOWBALL = 9269351
MODEL_SCALE_LARGE = 11
BALLS_AT = 6.15
GROWS_AFTER = 0.9
BALLS_FALL_AFTER = 5.1
BALLS_GONE_AFTER = 5.1
RING_AFTER = 3.03
SPIKE_AFTER = 7.4
-- Each snowball's spot and its helper's layout ID.
FOUR_BALLS = {
    { x = -106.0, z = -108.0, helper = 9269355 },
    { x = -106.0, z = -123.0, helper = 9269353 },
    { x = -91.0, z = -123.0, helper = 9269354 },
    { x = -91.0, z = -108.0, helper = 9269356 },
}
SIX_BALLS = {
    { x = -98.5, z = -103.0, helper = 9269511 },
    { x = -88.5, z = -110.5, helper = 9269509 },
    { x = -88.5, z = -120.5, helper = 9269505 },
    { x = -98.5, z = -128.0, helper = 9269432 },
    { x = -108.5, z = -120.5, helper = 9269433 },
    { x = -108.5, z = -110.5, helper = 9269506 },
}
BALLS_Y = 10.5
-- The two of the six he breathes on: one and the one across from it, 2 then 5 or 3 then 6 the first time (two and two of
-- four pulls), and each time after the next one round (3 then 6 after the first, 4 then 1 after the second: four of
-- four.)
LARGE_STARTS = { 2, 3 }
FOUR = { wind = { 8.4 }, updrift = 10.5, spin = 25.4, next = 44.4 }
SIX = { wind = { 8.6, 12.2 }, updrift = 14.3, buffet = 25.4, spin = 38.4, next = 57.4 }
BUFFET_FIRST = 4.1
NORTHERLIES_FIRST = 13.7
-- Duty Support's spots: for the Northerlies, by which snowball is large, before the Spin and inside its ring.
NORTHERLIES_SPOTS = {
    tank = { -102.5, -117.5 }, melee = { -99.5, -111.5 }, ranged = { -95.5, -118.5 }, healer = { -94.5, -113.5 },
}
-- Of the four, each has a corner of their own past its snowball, and goes to another's when it's theirs that's large
-- (`moved`). (Seen with the first, second and third large; the healer's `moved` is a guess.)
FOUR_SPOTS = {
    { role = "melee", ball = 1, own = { -108.5, -105.5 }, moved = { -90.5, -103.5 } },
    { role = "tank", ball = 2, own = { -108.5, -125.5 }, moved = { -110.5, -107.5 } },
    { role = "ranged", ball = 3, own = { -88.5, -125.5 }, moved = { -86.5, -107.5 } },
    { role = "healer", ball = 4, own = { -88.5, -105.5 }, moved = { -86.5, -123.5 } },
}
-- Of the six, by the pair (1 and 4, 2 and 5, 3 and 6.) The first pair's melee and the second's healer weren't there:
-- theirs are the others' across the room.
SIX_SPOTS = {
    { tank = { -110.5, -116.5 }, melee = { -110.5, -113.5 }, ranged = { -86.5, -116.5 }, healer = { -86.5, -113.5 } },
    { tank = { -93.5, -126.5 }, melee = { -105.5, -104.5 }, ranged = { -91.5, -126.5 }, healer = { -105.5, -102.5 } },
    { tank = { -103.5, -126.5 }, melee = { -94.5, -102.5 }, ranged = { -91.5, -104.5 }, healer = { -91.5, -102.5 } },
}
SPIN_OUT = {
    tank = { -108.5, -121.5 }, melee = { -103.5, -104.5 }, ranged = { -91.5, -124.5 }, healer = { -90.5, -103.5 },
}
SPIN_IN = {
    tank = { -104.1, -118.7 }, melee = { -101.6, -110.0 }, ranged = { -94.5, -122.5 }, healer = { -91.5, -111.5 },
}

-- ---- The last boss ----
-- Thousand-year Storm (29594 on himself, 29595 from his helper 0.09 s later) at 5.2; Howling Moon (29598) at 14.9: four
-- shards 1.65 s after it, falling (29600) 0.65 s after that; he's at the room's middle 6.45 s after it (29597, and a
-- leap 0.85 s later) and stays there from then on; Lunar Cry (29599, 7.7 s) at 9.1 s, on whoever has no shard between
-- them and him, and the shards burst (29601) 10.5 s after it begins. Ecliptic Bite (29596) on the tank (Lockon 218) at
-- 46.5, Heavensward Roar (29593) at one of the party at 60.3, and from 74.2 a round of 68.15 s: Howling Moon, three of
-- its four shards glowing (ActorControl 62 [0, 1], 5.25 s after they came) and bursting early (29648, with the Lunar
-- Cry, 5.7 s, so 2.0 s before it), the fourth 10.45 s after it as before; Ecliptic Bite at 32.6, Thousand-year Storm at
-- 40.3, Heavensward Roar at 54.2 (the same to 0.4 s in all five pulls.) The shards' two sets: either first, then the
-- other, and the sides again the third time, whichever it had been (four of four; no fight went on longer.)
-- Which three glow: the one that didn't was the second (four times), the third (once) or the fourth (three times); any
-- of them, here. Whatever of his ice hits someone is Deep Freeze (3479) too: 29593, 29599, 29601 and 29648.
ACTION_STORM = 29594
ACTION_STORM_LANDS = 29595
ACTION_MOON = 29598
ACTION_TO_THE_MIDDLE = 29597
ACTION_CRY = 29599
ACTION_BITE = 29596
ACTION_ROAR = 29593
ACTION_SHARD_FALLS = 29600
ACTION_SHARD_BURSTS = 29601
ACTION_SHARD_BURSTS_EARLY = 29648
LOCKON_BITE = 218
SHARD = 9269516
SHARD_SETS = {
    { { 9.5, 73.5 }, { -7.5, 73.5 }, { 9.5, 56.5 }, { -7.5, 56.5 } },
    { { 13.0, 65.0 }, { 1.0, 77.0 }, { 1.0, 53.0 }, { -11.0, 65.0 } },
}
SHARDS_Y = 40.068
CONTROL_GLOWS = 62
STORM_FIRST = 5.2
MOON_FIRST = 14.9
BITE_FIRST = 46.5
ROAR_FIRST = 60.3
ROUND_FIRST = 74.2
ROUND_EVERY = 68.15
BITE_AT = 32.6
STORM_AT = 40.3
ROAR_AT = 54.2
SHARDS_AT = 1.65
SHARDS_FALL_AT = 2.3
MIDDLE_AT = 6.45
LEAP_AFTER = 0.85
SHARDS_GLOW_AT = 6.9
CRY_AT = 9.1
CRY_CAST = 7.97
SHARD_BURSTS_AT = 19.6
SHARD_GONE_AFTER = 6.15 -- from the burst's cast
EARLY_GONE_AFTER = 10.15
-- Duty Support's spots: by him while the shards fall and between his attacks; behind a shard for the Lunar Cry, close in
-- as they burst.
STORM_SPOTS = { tank = { 7.0, 65.0 }, melee = { -4.0, 62.0 }, ranged = { -4.0, 68.0 }, healer = { -5.0, 65.0 } }
CLOSE_IN = { tank = { 4.0, 65.0 }, melee = { -1.0, 62.0 }, ranged = { -1.0, 68.0 }, healer = { -2.0, 65.0 } }
-- Behind each shard, from it (`SHARD_SETS`' order; the two corners to the east, never seen used, are the west's across.)
BEHIND = {
    {
        { tank = { 1.5, 1.5 }, melee = { 2.5, 1.5 }, ranged = { 1.5, 2.5 }, healer = { 2.5, 2.5 } },
        { tank = { -1.5, 1.5 }, melee = { -2.5, 1.5 }, ranged = { -1.5, 2.5 }, healer = { -2.5, 2.5 } },
        { tank = { 1.5, -1.5 }, melee = { 1.5, -2.5 }, ranged = { 2.5, -1.5 }, healer = { 2.5, -2.5 } },
        { tank = { -1.5, -1.5 }, melee = { -1.5, -2.5 }, ranged = { -2.5, -1.5 }, healer = { -2.5, -2.5 } },
    },
    {
        { tank = { 2.0, 0.0 }, melee = { 2.0, 1.0 }, ranged = { 2.0, -1.0 }, healer = { 3.0, 0.0 } },
        { tank = { 0.0, 2.0 }, melee = { 1.0, 2.0 }, ranged = { -1.0, 2.0 }, healer = { 0.0, 3.0 } },
        { tank = { 0.0, -2.0 }, melee = { 1.0, -2.0 }, ranged = { -1.0, -2.0 }, healer = { 0.0, -3.0 } },
        { tank = { -2.0, 0.0 }, melee = { -2.0, 1.0 }, ranged = { -2.0, -1.0 }, healer = { -3.0, 0.0 } },
    },
}
-- When all four shelter: the tank to the one on his own side, the rest to one behind them (the corner's tank a guess.)
FIRST_SHELTERS = { { tank = 1, others = 2 }, { tank = 1, others = 4 } }

-- ---- Duty Support's story lines (NpcYell), when retail's said them ----
-- `at`: as a player comes within `near` yalms of where Bob was then. Who says what goes by who's there (`D:says`): the
-- three sets of three that the runs had (no healer of theirs, no tank, no melee) between them give every one of these.
LINES = {
    { name = "line_start", at = { 86.0, 97.0 }, near = 6.0,
        says = { { "healer", 15000, 0 }, { "melee", 15001, 0, without = "healer" },
                 { "tank", 15002, 3.0, with = "healer" } } },
    { name = "line_wolves", at = { 68.6, -8.5 }, near = 6.0,
        says = { { "tank", 15003, 0 }, { "melee", 15005, 3.0, with = "tank" },
                 { "ranged", 15004, 0, without = "tank" } } },
    { name = "line_boss1", at = { 45.4, -68.8 }, near = 6.0,
        says = { { "melee", 15007, 0 }, { "ranged", 15008, 3.0, with = "melee" },
                 { "healer", 15006, 0, without = "melee" } } },
    { name = "line_wall", at = { 33.9, -121.7 }, near = 6.0,
        says = { { "ranged", 15013, 0, with = "tank" }, { "tank", 15011, 0 },
                 { "melee", 15012, 0, without = "tank" } } },
    { name = "line_boss2", at = { -75.9, -111.0 }, near = 6.0,
        says = { { "melee", 15017, 0 }, { "healer", 15018, 3.0, with = "melee" },
                 { "tank", 15016, 0, without = "melee" } } },
    { name = "line_cave", at = { -60.7, -31.7 }, near = 6.0,
        says = { { "tank", 15023, 0 }, { "melee", 15025, 3.0, with = "tank" },
                 { "healer", 15024, 0, without = "tank" } } },
    { name = "line_harriers", at = { -62.8, 25.5 }, near = 6.0, after = FIRST_AEVIS,
        says = { { "melee", 15027, 0 }, { "ranged", 15028, 3.0, with = "melee" },
                 { "tank", 15026, 0, without = "melee" } } },
    { name = "line_boss3", at = { -23.2, 65.7 }, near = 6.0,
        says = { { "ranged", 15029, 0 }, { "healer", 15031, 3.0 } } },
}
LINE_BOSS1_FALLS = { { "ranged", 15009, 0 }, { "healer", 15010, 3.0 } }
LINE_WIND = { { "ranged", 15014, 0.4 }, { "melee", 15015, 3.3 } }
LINE_BOSS2_FALLS = {
    { "healer", 15019, 0 }, { "tank", 15022, 3.0, with = "healer" }, { "ranged", 15020, 0, without = "healer" },
}

DUNGEON = Dungeon.new()
D = DUNGEON

key = 0
done = 0
gate1_open = false
gate2_open = false
boss3_came = false
winds = {}
frostbitten = {}
-- The fights' own: forgotten by a wipe.
frozen = {}
last_seen = {}
still = {}
tundra = nil
tundra_done = false
waves = 0
large_start = nil
balls = {}
shards = {}
shard_set = 1
shard_round = 0
yelled = {}
-- The harriers that finished their cast.
turned = {}

-- ---- Small things ----

local function sendVars(director)
    director:set_data(VAR_DONE, done)
    -- What's done and the next of it: every step below the first not done, and that one.
    local shown = math.min(done * 2 + 1, 31)
    director:set_data(VAR_SHOWN, shown)
    director:set_data(VAR_KEY, key)
end

local function within(member, x, z, yalms)
    local dx, dz = member.x - x, member.z - z
    return dx * dx + dz * dz <= yalms * yalms
end

local function idOf(layout)
    local it = D.info and D.info[layout]
    return it and it.id
end

local function standing()
    local list = {}
    for _, member in ipairs(D.party) do
        if member.hp == nil or member.hp > 0 then
            table.insert(list, member)
        end
    end
    return list
end

-- Whom a boss is fighting: his tank.
local function tankOf(boss)
    local it = D.info and D.info[boss]
    return it and it.target_id
end

-- Which way from one spot another is, as the game turns (0 is +z.)
local function facing(from, x, z)
    return math.atan(x - from.x, z - from.z)
end

-- A boss goes to his room's middle over `seconds` (retail's walked there just before each attack from it.)
local function toTheMiddle(director, boss, middle, seconds)
    local it = D.info and D.info[boss]
    if it == nil then
        return
    end
    local dx, dz = middle.x - it.x, middle.z - it.z
    local away = math.sqrt(dx * dx + dz * dz)
    director:root_bnpc(boss, seconds)
    if away > 0.3 then
        director:sweep_bnpc(boss, middle.x, middle.y, middle.z, away / seconds)
    end
end

function shortcutTo(director, at)
    director:update_shortcut_spot(at.x, at.y, at.z, at.rotation)
end

-- Ice comes down on its spot and bursts there.
local function dropIce(director, layout)
    local ice = director:spawn_bnpc(layout) or layout
    director:hold_bnpc(ice)
    D:inSeconds(ICE_FALLS_AFTER, function(d)
        d:bnpc_control(ice, CONTROL_APPEARS, {})
        d:actor_use_action(ice, ACTION_ICE_FALLS)
    end, true)
    D:inSeconds(ICE_FALLS_AFTER + ICE_BURSTS_AFTER, function(d)
        d:actor_use_action(ice, ACTION_ICE_BURSTS)
    end, true)
    D:inSeconds(ICE_FALLS_AFTER + ICE_BURSTS_AFTER + ICE_GONE_AFTER, function(d)
        d:despawn_bnpc(ice)
    end, true)
end

local function crumble(director, wall)
    director:eobj_timeline(wall, STATE_CRUMBLES, true)
end

-- One of the cave's comes in along its way.
local function comesIn(director, layout)
    local one = COMES_IN[layout]
    D:comesIn(director, layout, one.from, one.way, one.speed)
end

-- ---- What the party's steps set off ----

for _, line in ipairs(LINES) do
    D:step({ name = line.name,
        ready = line.after and function() return D.dead[line.after] end or nil,
        where = function(m) return m.player and within(m, line.at[1], line.at[2], line.near) end,
        run = function(d)
            D:says(d, line.says)
        end })
end

for _, ice in ipairs(ICE_ON_THE_WAY) do
    D:step({ name = "ice" .. ice.layout,
        where = function(m) return m.player and within(m, ice.x, ice.z, ice.near) end,
        run = function(d) dropIce(d, ice.layout) end })
end

for _, snow in ipairs(SNOW_WALLS) do
    D:step({ name = "wall" .. snow.wall, ready = function() return D.dead[BOSS1] end,
        where = function(m) return m.player and within(m, snow.x, snow.z, snow.near) end,
        run = function(d)
            crumble(d, snow.wall)
            D:inSeconds(snow.after, function(d2)
                for _, layout in ipairs(snow.spawns) do
                    d2:spawn_bnpc(layout)
                end
            end, true)
        end })
end

for index, wind in ipairs(WINDS) do
    D:step({ name = "wind" .. index, ready = function() return D.dead[BOSS1] end,
        where = function(m) return m.player and within(m, wind.near_x, wind.near_z, wind.near) end,
        run = function(d)
            winds[index] = { blows = false }
            blow(d, index)
            if index == 1 then
                D:says(d, LINE_WIND)
            end
        end })
end

-- The wall before the second boss's way: he and the one behind it are there as it crumbles.
D:step({ name = "boss2_comes", ready = function() return D:allDead(BOSS2_COMES_PACK) end,
    where = function(m)
        return m.player and within(m, BOSS2_COMES_WALL.x, BOSS2_COMES_WALL.z, BOSS2_COMES_WALL.near)
    end,
    run = function(d)
        crumble(d, BOSS2_COMES_WALL.wall)
        D:inSeconds(BOSS2_COMES_WALL.after, function(d2)
            for _, layout in ipairs(BOSS2_COMES_WALL.spawns) do
                d2:spawn_bnpc(layout)
            end
            D:bringBoss(d2, D:bossById(2))
        end, true)
    end })

D:step({ name = "cave", ready = function() return D.dead[BOSS2] end,
    where = function(m) return m.player and within(m, CAVE_MIDDLE.x, CAVE_MIDDLE.z, CAVE_NEAR) end,
    run = function(d)
        for _, wall in ipairs(CAVE_WALLS) do
            crumble(d, wall)
        end
        for _, layout in ipairs(BEYOND_THE_CAVE) do
            d:spawn_bnpc(layout)
        end
        for _, layout in ipairs(CAVE_FIRST) do
            comesIn(d, layout)
        end
    end })

D:step({ name = "last_room", ready = function() return gate2_open end,
    where = function(m) return m.player and m.x >= PAST_GATE2_X and m.z > 50.0 end,
    run = function(d)
        d:play_cutscene(CUTSCENE_BOSS3, CUTSCENE_BOSS3_PARAMS)
        D:inSeconds(BOSS3_COMES_AFTER, function(d2)
            boss3_came = true
            D:bringBoss(d2, D:bossById(3))
        end, true)
    end })

-- ---- The packs whose fall opens the way ----

D:pack({ name = "wolves", layouts = WOLVES, on_fall = function(director)
    D:inSeconds(BEAR_AFTER, function(d) d:spawn_bnpc(BEAR) end, true)
end })
D:pack({ name = "third", layouts = THIRD_PACK, on_fall = function(director)
    crumble(director, WALL_AFTER_THIRD_PACK)
end })
D:pack({ name = "before_boss2", layouts = PACK_BEFORE_BOSS2, on_fall = function(director)
    crumble(director, WALL_BEFORE_BOSS2)
end })
D:pack({ name = "cave_first", layouts = CAVE_FIRST, on_fall = function(director)
    for _, one in ipairs(ALCOVE) do
        D:inSeconds(one.at, function(d)
            crumble(d, one.wall)
        end, true)
        D:inSeconds(one.at + ALCOVE_SPAWN_AFTER, function(d)
            comesIn(d, one.layout)
        end, true)
    end
    D:inSeconds(ALCOVE_ICE_AT, function(d) dropIce(d, ICE_CAVE[1]) end, true)
end })
D:pack({ name = "alcove", layouts = { 4729307, 4729304, 4729314, 4729313 }, on_fall = function(director)
    crumble(director, CYCLOPS_WALL)
    D:inSeconds(CYCLOPS_AFTER, function(d)
        comesIn(d, CYCLOPS)
    end, true)
    D:inSeconds(CYCLOPS_ICE_AT, function(d) dropIce(d, ICE_CAVE[2]) end, true)
end })
D:pack({ name = "cyclops", layouts = { CYCLOPS }, on_fall = function(director)
    D:inSeconds(CAVE_WAY_ON_AT, function(d) crumble(d, CAVE_WAY_ON) end, true)
    D:inSeconds(FIRST_AEVIS_AT, function(d)
        dropIce(d, ICE_CAVE[1])
        dropIce(d, ICE_CAVE[2])
        d:spawn_bnpc(FIRST_AEVIS)
    end, true)
end })

-- ---- The winds ----

function blow(director, index)
    local wind = winds[index]
    if wind == nil or wind.stopped then
        return
    end
    wind.blows = not wind.blows
    wind.dropped = false
    director:eobj_timeline(WINDS[index].eobj, wind.blows and STATE_CRUMBLES or STATE_BACK)
    D:inSeconds(WIND_FOR, function(d) blow(d, index) end, true)
end

-- Told to drop: a still one stays so, a blowing one drops and keeps its beat (`WINDS`.)
function dropWind(director, index)
    local wind = winds[index]
    if wind == nil or wind.stopped then
        return
    end
    wind.stopped = not wind.blows
    wind.dropped = wind.blows
    director:eobj_timeline(WINDS[index].eobj, STATE_BACK)
end

-- Whether someone stands where a wind blows: the length ahead of its spot, the width to each side.
function inWind(member, index)
    local wind = WINDS[index]
    local turn = math.rad(wind.towards)
    local dx, dz = member.x - wind.x, member.z - wind.z
    local ahead = dx * math.sin(turn) + dz * math.cos(turn)
    local aside = dx * math.cos(turn) - dz * math.sin(turn)
    return ahead >= 0 and ahead <= WIND_LONG and math.abs(aside) <= WIND_WIDE
end

function frostbite(director)
    local now_in = {}
    for index, wind in pairs(winds) do
        if wind.blows and not wind.dropped then
            for _, member in ipairs(standing()) do
                if member.id ~= nil and inWind(member, index) then
                    now_in[member.id] = true
                end
            end
        end
    end
    for id, _ in pairs(now_in) do
        if not frostbitten[id] then
            frostbitten[id] = true
            director:gain_effect(id, STATUS_FROSTBITE, 0, 0, FROSTBITE_TICK)
        end
    end
    for id, _ in pairs(frostbitten) do
        if not now_in[id] then
            frostbitten[id] = nil
            director:lose_effect(id, STATUS_FROSTBITE)
        end
    end
end

-- ---- The first boss ----

function freeze(director, member)
    if member.id == nil then
        return
    end
    local had = frozen[member.id]
    local stack = ((had ~= nil and D.clock < had.till) and had.stack or 0) + 1
    if stack >= FROZEN_MOST then
        frozen[member.id] = nil
        director:lose_effect(member.id, STATUS_FROZEN)
        director:gain_effect(member.id, STATUS_DEEP_FREEZE, 1, DEEP_FREEZE_SECONDS, DEEP_FREEZE_TICK)
    else
        frozen[member.id] = { stack = stack, till = D.clock + FROZEN_SECONDS }
        director:gain_effect(member.id, STATUS_FROZEN, stack, FROZEN_SECONDS)
    end
end

function thaw(director)
    for id, _ in pairs(frozen) do
        director:lose_effect(id, STATUS_FROZEN)
    end
    frozen = {}
end

-- Who stood still since the last look, for the Snow Drift.
function watchSteps()
    for _, member in ipairs(D.party) do
        if member.id ~= nil then
            local was = last_seen[member.id]
            still[member.id] = was ~= nil and within(member, was.x, was.z, STILL)
            last_seen[member.id] = { x = member.x, z = member.z }
        end
    end
end

function snowDrift(director)
    local boss = idOf(BOSS1)
    if boss == nil then
        return
    end
    director:actor_use_action(boss, ACTION_SNOW_DRIFT)
    -- (Every bot, the Duty Finder's too (`true`): no shape on the ground says to step as it lands, nor to gather for the
    -- Cold Wave and run out of it. Bob's mark of 2026-12-23: his stood where they were and froze.)
    D:after(0.8, function(d) d:party_positions(DRIFT_SPOTS, SNOW_DRIFT_LANDS_AT - 2.2, true) end)
    D:after(SNOW_DRIFT_LANDS_AT - 1.3, function(d) d:party_positions(DRIFT_STEP, 1.5, true) end)
    D:after(SNOW_DRIFT_LANDS_AT, function(d)
        local helper = D:helperAt(d, BOSS1_MIDDLE.x, BOSS1_MIDDLE.y, BOSS1_MIDDLE.z)
        if helper ~= nil then
            d:actor_use_action(helper, ACTION_SNOW_DRIFT_LANDS)
        end
        for _, member in ipairs(standing()) do
            if still[member.id] then
                freeze(d, member)
            end
        end
    end)
    D:after(SNOW_DRIFT_LANDS_AT + 0.2, function(d) d:party_positions(DRIFT_SPOTS, 5.0, true) end)
    D:after(GUILLOTINE_AT, function(d) d:actor_use_action(boss, ACTION_GUILLOTINE, tankOf(BOSS1)) end)

    -- (A bomb or the Tundra is settled as it comes due, by his health then.)
    D:after(BOMB_AT, function(d)
        local health = D.health[BOSS1]
        local wave = COLD_WAVE_AT - BOMB_AT
        if not tundra_done and health ~= nil and health < TUNDRA_BELOW then
            tundra_done = true
            wave = COLD_WAVE_AFTER_TUNDRA
            d:actor_use_action(boss, ACTION_TUNDRA)
            D:after(TUNDRA_ICE_AFTER, function(d2)
                tundra = {}
                d2:eobj_timeline(TUNDRA_ICE, STATE_CRUMBLES)
            end)
        else
            frostBomb(d)
        end
        D:after(wave - 3.2, function(d2) d2:party_positions(WAVE_GATHER, 5.2, true) end)
        D:after(wave, function(d2) coldWave(d2, boss) end)
        D:after(wave + NEXT_SNOW_DRIFT, snowDrift)
        D:after(wave + NEXT_SNOW_DRIFT - 0.8, function(d2) toTheMiddle(d2, BOSS1, BOSS1_MIDDLE, 0.8) end)
    end)
    -- He stands there till his Cold Wave has landed.
    D:after(0.1, function(d) d:root_bnpc(BOSS1, COLD_WAVE_AT + 4.0) end)
end

function coldWave(director, boss)
    director:actor_use_action(boss, ACTION_COLD_WAVE)
    local tank = tankOf(BOSS1)
    local others = {}
    for _, member in ipairs(standing()) do
        if member.id ~= tank then
            table.insert(others, member)
        end
    end
    local spots = {}
    local picked = {}
    waves = waves + 1
    for _ = 1, waves == 1 and COLD_WAVE_FIRST_PICKS or COLD_WAVE_PICKS do
        local index = #others > 0 and math.random(#others) or 0
        if index > 0 and not picked[index] then
            picked[index] = true
            table.insert(spots, { x = others[index].x, z = others[index].z })
        end
    end
    for _, spot in ipairs(spots) do
        local helper = D:helperAt(director, spot.x, BOSS1_MIDDLE.y, spot.z)
        if helper ~= nil then
            director:aim_action(helper, ACTION_COLD_WAVE_LANDS, spot.x, BOSS1_MIDDLE.y, spot.z)
            director:actor_use_action(helper, ACTION_COLD_WAVE_LANDS)
        end
    end
    D:after(1.9, function(d) d:party_positions(WAVE_OUT, 5.0, true) end)
    -- (Who's in it as it lands, Frozen a moment later.)
    D:after(COLD_WAVE_LANDS_AFTER - 0.6, function(d)
        local caught = {}
        for _, member in ipairs(standing()) do
            for _, spot in ipairs(spots) do
                if within(member, spot.x, spot.z, COLD_WAVE_RADIUS) then
                    caught[#caught + 1] = member
                    break
                end
            end
        end
        D:after(0.6, function(d2)
            for _, member in ipairs(caught) do
                freeze(d2, member)
            end
        end)
    end)
end

function frostBomb(director)
    local bomb = director:spawn_bnpc(BOMB) or BOMB
    director:join_fight(BOMB, BOSS1)
    director:focus_bnpc(BOMB)
    D.dead[BOMB] = nil
    D:after(BOMB_GOES_OFF_AFTER, function(d)
        if D.dead[BOMB] then
            return
        end
        d:actor_use_action(bomb, ACTION_BOMB)
        D:after(BOMB_CAST, function(d2)
            if not D.dead[BOMB] then
                d2:kill_bnpc(BOMB)
            end
        end)
    end)
end

-- The ice round the room: whoever touches it.
function iceRound(director)
    if tundra == nil then
        return
    end
    for _, member in ipairs(standing()) do
        if member.id ~= nil and not within(member, BOSS1_FLOOR.x, BOSS1_FLOOR.z, TUNDRA_INSIDE)
            and (tundra[member.id] == nil or D.clock >= tundra[member.id]) then
            tundra[member.id] = D.clock + TUNDRA_AGAIN
            freeze(director, member)
        end
    end
end

function endBoss1(director)
    thaw(director)
    director:party_positions(nil)
    if tundra ~= nil then
        director:eobj_timeline(TUNDRA_ICE, STATE_BACK)
    end
    tundra = nil
    tundra_done = false
    waves = 0
    director:despawn_bnpc(BOMB)
end

D:boss({ id = 1, layout = BOSS1, wall = BOSS1_WALL, line = BOSS1_LINE, place = BOSS1_PLACE, arena = BOSS1_FLOOR,
    middle = BOSS1_HELPERS_AT, helpers = { layout = BOSS1_HELPER, count = 4 }, comes_later = true,
    ready = function() return gate1_open end,
    bgm = BGM_BOSS, after_bgm = BGM,
    on_pull = function(director)
        shortcutTo(director, SHORTCUTS[1])
        D:after(SNOW_DRIFT_FIRST - 0.9, function(d) toTheMiddle(d, BOSS1, BOSS1_MIDDLE, 0.8) end)
        D:after(SNOW_DRIFT_FIRST, snowDrift)
    end,
    on_death = function(director)
        endBoss1(director)
        done = done | 2
        sendVars(director)
        director:hide_eobj(BOSS1_WAY_ON)
        director:spawn_treasure(COFFER_BOSS1)
        shortcutTo(director, SHORTCUTS_AFTER[1])
        D:says(director, LINE_BOSS1_FALLS)
        D:inSeconds(AFTER_BOSS1_AFTER, function(d)
            for _, layout in ipairs(AFTER_BOSS1) do
                d:spawn_bnpc(layout)
            end
        end, true)
    end,
    on_wipe = endBoss1 })

-- ---- The second boss ----

function takeBallsAway(director)
    for _, ball in ipairs(balls) do
        director:despawn_bnpc(ball.id)
        director:release_bnpc(ball.helper)
        director:despawn_bnpc(ball.helper)
    end
    balls = {}
end

function bringBalls(director, spots)
    balls = {}
    for index, spot in ipairs(spots) do
        local ball = director:spawn_bnpc(SNOWBALL, spot.x, BALLS_Y, spot.z, 0.0) or SNOWBALL
        local helper = director:spawn_bnpc(spot.helper) or spot.helper
        director:hold_bnpc(ball)
        director:hold_bnpc(helper)
        balls[index] = { id = ball, helper = helper, x = spot.x, z = spot.z, large = false }
    end
end

function icyWind(director, boss, index)
    local ball = balls[index]
    if ball == nil then
        return
    end
    director:move_bnpc(BOSS2, BOSS2_MIDDLE.x, BOSS2_MIDDLE.y, BOSS2_MIDDLE.z, facing(BOSS2_MIDDLE, ball.x, ball.z))
    director:actor_use_action(boss, ACTION_ICY_WIND)
    D:after(GROWS_AFTER, function(d)
        ball.large = true
        d:set_model_scale(ball.id, MODEL_SCALE_LARGE)
    end)
end

-- Where the party goes with this one of the four large (`FOUR_SPOTS`.)
function fourSpots(large)
    local spots = {}
    for _, one in ipairs(FOUR_SPOTS) do
        spots[one.role] = one.ball == large and one.moved or one.own
    end
    return spots
end

-- The six's two large ones this time (`LARGE_STARTS`), and where the party goes then.
function sixLarge()
    if large_start == nil then
        large_start = LARGE_STARTS[math.random(#LARGE_STARTS)]
    else
        large_start = large_start % #SIX_BALLS + 1
    end
    local across = (large_start + 2) % #SIX_BALLS + 1
    return { large_start, across }, SIX_SPOTS[(large_start - 1) % 3 + 1]
end

function updrift(director, boss, spots)
    director:actor_use_action(boss, ACTION_UPDRIFT)
    for _, ball in ipairs(balls) do
        director:actor_use_action(ball.helper, ball.large and ACTION_LARGE_BURSTS or ACTION_SMALL_BURSTS)
    end
    D:after(1.0, function(d) d:party_positions(spots, 6.6) end)
    D:after(BALLS_FALL_AFTER, function(d)
        for _, ball in ipairs(balls) do
            d:actor_use_action(ball.id, ball.large and ACTION_LARGE_FALLS or ACTION_SMALL_FALLS)
        end
    end)
    D:after(BALLS_FALL_AFTER + BALLS_GONE_AFTER, takeBallsAway)
end

function spin(director, boss)
    director:actor_use_action(boss, ACTION_SPIN)
    D:after(0.8, function(d) d:party_positions(SPIN_OUT, 5.2) end)
    D:after(6.1, function(d) d:party_positions(SPIN_IN, 7.5) end)
    D:after(RING_AFTER, function(d)
        local helper = D:helperAt(d, BOSS2_MIDDLE.x, BOSS2_MIDDLE.y, BOSS2_MIDDLE.z)
        if helper ~= nil then
            d:actor_use_action(helper, ACTION_RING)
        end
    end)
    D:after(SPIKE_AFTER, function(d)
        for _, member in ipairs(standing()) do
            D.next_helper = D.next_helper % #D.helpers + 1
            local helper = D.helpers[D.next_helper]
            if helper ~= nil then
                d:actor_use_action(helper, ACTION_SPIKE_LANDS, member.id)
                D:lockon(d, member.id, LOCKON_SPIKE)
            end
        end
        d:actor_use_action(boss, ACTION_SPIKE)
    end)
end

-- From one Northerlies to the next: four snowballs, then six ever after.
function northerlies(director, first)
    local boss = idOf(BOSS2)
    if boss == nil then
        return
    end
    local turn = first and FOUR or SIX
    local spots = first and FOUR_BALLS or SIX_BALLS
    local large, go
    if first then
        large = { math.random(#FOUR_BALLS) }
        go = fourSpots(large[1])
    else
        large, go = sixLarge()
    end
    director:actor_use_action(boss, ACTION_NORTHERLIES)
    director:root_bnpc(BOSS2, turn.updrift + 7.0)
    D:after(0.8, function(d) d:party_positions(NORTHERLIES_SPOTS, turn.updrift) end)
    D:after(BALLS_AT, function(d) bringBalls(d, spots) end)
    for i, at in ipairs(turn.wind) do
        D:after(at, function(d) icyWind(d, boss, large[i]) end)
    end
    D:after(turn.updrift, function(d) updrift(d, boss, go) end)
    if turn.buffet ~= nil then
        D:after(turn.buffet, function(d) d:actor_use_action(boss, ACTION_BUFFET) end)
    end
    D:after(turn.spin - 0.7, function(d) toTheMiddle(d, BOSS2, BOSS2_MIDDLE, 0.6) end)
    D:after(turn.spin, function(d)
        d:root_bnpc(BOSS2, turn.next - turn.spin - 0.5)
        spin(d, boss)
    end)
    D:after(turn.next - 0.4, function(d) toTheMiddle(d, BOSS2, BOSS2_MIDDLE, 0.3) end)
    D:after(turn.next, function(d) northerlies(d, false) end)
end

function endBoss2(director)
    takeBallsAway(director)
    large_start = nil
    director:party_positions(nil)
end

D:boss({ id = 2, layout = BOSS2, wall = BOSS2_WALL, line = BOSS2_LINE, place = BOSS2_PLACE, arena = BOSS2_FLOOR,
    middle = { x = -105.709, y = 10.238, z = -119.616 }, helpers = { layout = HELPER, count = 5 }, comes_later = true,
    bgm = BGM_BOSS, after_bgm = BGM,
    on_pull = function(director)
        shortcutTo(director, SHORTCUTS[2])
        dropWind(director, 2)
        dropWind(director, 3)
        D:after(BUFFET_FIRST, function(d)
            local boss = idOf(BOSS2)
            if boss ~= nil then
                d:actor_use_action(boss, ACTION_BUFFET)
            end
        end)
        D:after(NORTHERLIES_FIRST - 0.7, function(d) toTheMiddle(d, BOSS2, BOSS2_MIDDLE, 0.6) end)
        D:after(NORTHERLIES_FIRST, function(d) northerlies(d, true) end)
    end,
    on_death = function(director)
        endBoss2(director)
        done = done | 4
        sendVars(director)
        director:hide_eobj(BOSS2_WAY_ON)
        for _, coffer in ipairs(COFFERS_BOSS2) do
            director:spawn_treasure(coffer)
        end
        shortcutTo(director, SHORTCUTS_AFTER[2])
        D:says(director, LINE_BOSS2_FALLS)
    end,
    on_wipe = endBoss2 })

-- ---- The last boss ----

function takeShardsAway(director)
    for _, shard in ipairs(shards) do
        if not shard.gone then
            director:despawn_bnpc(shard.id)
        end
    end
    shards = {}
end

function storm(director, boss)
    director:actor_use_action(boss, ACTION_STORM)
    local it = D.info[BOSS3]
    local helper = D:helperAt(director, it.x, it.y, it.z)
    if helper ~= nil then
        D:after(0.1, function(d) d:actor_use_action(helper, ACTION_STORM_LANDS) end)
    end
end

function bite(director, boss)
    local tank = tankOf(BOSS3)
    if tank == nil then
        return
    end
    director:actor_use_action(boss, ACTION_BITE, tank)
    D:lockon(director, tank, LOCKON_BITE)
end

-- At one of the party, the tank as like as another.
function roar(director, boss)
    local list = standing()
    if #list == 0 then
        return
    end
    local at = list[math.random(#list)]
    local it = D.info[BOSS3]
    director:busy_bnpc(BOSS3, 5.0)
    director:move_bnpc(BOSS3, it.x, it.y, it.z, facing(it, at.x, at.z))
    director:actor_use_action(boss, ACTION_ROAR)
end

-- Behind the shard that shelters (`BEHIND`): this one for everyone, or with all four, one for the tank and one for the
-- rest.
function behind(set, safe)
    local spots = {}
    for _, role in ipairs({ "tank", "melee", "ranged", "healer" }) do
        local index = safe
        if index == nil then
            index = role == "tank" and FIRST_SHELTERS[set].tank or FIRST_SHELTERS[set].others
        end
        local at, from = SHARD_SETS[set][index], BEHIND[set][index][role]
        spots[role] = { at[1] + from[1], at[2] + from[2] }
    end
    return spots
end

-- Which of the two sets falls this time: either, the other, the sides again, and in turn from there.
function nextShards()
    shard_round = shard_round + 1
    if shard_round == 1 then
        shard_set = math.random(#SHARD_SETS)
    elseif shard_round == 3 then
        shard_set = 2
    else
        shard_set = shard_set % #SHARD_SETS + 1
    end
    return shard_set
end

function howlingMoon(director, boss, glowing)
    director:actor_use_action(boss, ACTION_MOON)
    director:party_positions(STORM_SPOTS, CRY_AT)
    local which = nextShards()
    local set = SHARD_SETS[which]
    -- The one that doesn't glow.
    local safe = glowing and math.random(#set) or nil
    D:after(SHARDS_AT, function(d)
        takeShardsAway(d)
        for index, at in ipairs(set) do
            local id = d:spawn_bnpc(SHARD, at[1], SHARDS_Y, at[2], 0.0) or SHARD
            d:hold_bnpc(id)
            shards[index] = { id = id, x = at[1], z = at[2], glows = glowing and index ~= safe }
        end
    end)
    D:after(SHARDS_FALL_AT, function(d)
        for _, shard in ipairs(shards) do
            d:bnpc_control(shard.id, CONTROL_APPEARS, {})
            d:actor_use_action(shard.id, ACTION_SHARD_FALLS)
        end
    end)
    D:after(MIDDLE_AT, function(d)
        d:aim_action(BOSS3, ACTION_TO_THE_MIDDLE, BOSS3_MIDDLE.x, BOSS3_MIDDLE.y, BOSS3_MIDDLE.z)
        d:busy_bnpc(BOSS3, CRY_AT + CRY_CAST - MIDDLE_AT + 1.0)
        d:actor_use_action(boss, ACTION_TO_THE_MIDDLE, 0xE0000000)
    end)
    D:after(MIDDLE_AT + LEAP_AFTER, function(d)
        d:jump_bnpc(BOSS3, BOSS3_MIDDLE.x, BOSS3_MIDDLE.y, BOSS3_MIDDLE.z, nil, nil, true)
        -- He doesn't leave it again.
        d:root_bnpc(BOSS3, 3600.0)
    end)
    if glowing then
        D:after(SHARDS_GLOW_AT, function(d)
            for _, shard in ipairs(shards) do
                if shard.glows then
                    d:bnpc_control(shard.id, CONTROL_GLOWS, { 0, 1 })
                end
            end
        end)
    end
    D:after(CRY_AT, function(d)
        for _, shard in ipairs(shards) do
            if shard.glows then
                d:stops_sheltering(shard.id)
                d:actor_use_action(shard.id, ACTION_SHARD_BURSTS_EARLY)
            end
        end
        d:actor_use_action(boss, ACTION_CRY)
    end)
    D:after(CRY_AT + 0.2, function(d)
        d:party_positions(behind(which, safe), CRY_CAST + 0.9)
    end)
    D:after(CRY_AT + CRY_CAST + 1.2, function(d) d:party_positions(CLOSE_IN, 7.0) end)
    D:after(CRY_AT + EARLY_GONE_AFTER, function(d)
        for _, shard in ipairs(shards) do
            if shard.glows then
                shard.gone = true
                d:despawn_bnpc(shard.id)
            end
        end
    end)
    D:after(SHARD_BURSTS_AT, function(d)
        for _, shard in ipairs(shards) do
            if not shard.glows then
                d:actor_use_action(shard.id, ACTION_SHARD_BURSTS)
            end
        end
    end)
    D:after(SHARD_BURSTS_AT + SHARD_GONE_AFTER, takeShardsAway)
end

function lastRound(director)
    local boss = idOf(BOSS3)
    if boss == nil then
        return
    end
    howlingMoon(director, boss, true)
    D:after(BITE_AT, function(d) bite(d, boss) end)
    D:after(STORM_AT, function(d) storm(d, boss) end)
    D:after(ROAR_AT, function(d) roar(d, boss) end)
    D:after(ROUND_EVERY, lastRound)
end

function endBoss3(director)
    takeShardsAway(director)
    director:party_positions(nil)
end

D:boss({ id = 3, layout = BOSS3, wall = BOSS3_WALL, line = BOSS3_LINE, place = BOSS3_PLACE, arena = BOSS3_FLOOR,
    middle = { x = 1.0, y = 40.068, z = 65.0 }, helpers = { layout = BOSS3_HELPER, count = 1, release = true },
    comes_later = true, last = true, bgm = false,
    ready = function() return boss3_came end,
    on_pull = function(director)
        shortcutTo(director, SHORTCUTS[3])
        shard_round = 0
        local with = function(run)
            return function(d)
                local boss = idOf(BOSS3)
                if boss ~= nil then
                    run(d, boss)
                end
            end
        end
        D:after(STORM_FIRST, with(storm))
        D:after(MOON_FIRST, with(function(d, boss) howlingMoon(d, boss, false) end))
        D:after(BITE_FIRST, with(bite))
        D:after(ROAR_FIRST, with(roar))
        D:after(ROUND_FIRST, lastRound)
    end,
    on_death = function(director)
        endBoss3(director)
        done = done | 16
        sendVars(director)
        director:spawn_treasure(COFFER_CLEAR)
        director:play_cutscene(CUTSCENE_CLEAR, CUTSCENE_CLEAR_PARAMS)
        director:complete_duty()
        if D.duty_support then
            D:inSeconds(AFTER_CLEAR_AFTER, function(d)
                for _, layout in ipairs(AFTER_CLEAR) do
                    d:spawn_bnpc(layout)
                end
            end)
        end
    end,
    on_wipe = function(director)
        endBoss3(director)
        director:root_bnpc(BOSS3, 0.0)
    end })

-- ---- The harriers and the small sprites ----

function onActionLandedOnNpcs(director, layout_id, action_id, npcs, caster)
    ownActionLanded(director, layout_id, action_id, caster)
end

function onActionLanded(director, layout_id, action_id, players, caster)
    ownActionLanded(director, layout_id, action_id, caster)
end

function ownActionLanded(director, layout_id, action_id, caster)
    if action_id == ACTION_DRAGONS_BLOOD and HARRIERS[layout_id] ~= nil and D:once("aevis" .. layout_id) then
        local aevis = HARRIERS[layout_id]
        D:after(AEVIS_AFTER, function(d)
            if D.dead[layout_id] then
                return
            end
            d:set_targetable(layout_id, false)
            d:hold_bnpc(layout_id)
            d:fade_out_bnpc(layout_id)
        end)
        D:after(AEVIS_AFTER + AEVIS_SPAWNS_AFTER, function(d)
            if D.dead[layout_id] then
                return
            end
            local it = D.info and D.info[layout_id]
            if it ~= nil then
                d:spawn_bnpc(aevis, it.x, it.y, it.z, it.rotation)
            else
                d:spawn_bnpc(aevis)
            end
            d:join_fight(aevis, layout_id)
            turned[layout_id] = true
        end)
        D:after(AEVIS_AFTER + HARRIER_GONE_AFTER, function(d)
            if not D.dead[layout_id] then
                d:despawn_bnpc(layout_id)
            end
        end)
    elseif action_id == ACTION_SELF_DESTRUCT and SPRITES[layout_id] and not D.dead[layout_id] then
        D:inSeconds(SPRITE_FALLS_AFTER, function(d)
            if not D.dead[layout_id] then
                d:kill_bnpc(caster or layout_id)
            end
        end)
    end
end

-- As one takes someone on, its line.
function yells(director)
    for layout, lines in pairs(YELLS) do
        local it = D.info[layout]
        if it ~= nil and it.target ~= nil and not yelled[layout] then
            yelled[layout] = true
            director:yell(layout, lines[math.random(#lines)])
        end
    end
end

-- The four before the last door (an aevis for its harrier, if it turned): the last of them drops the finger.
function lastPackDown()
    local harrier = D.dead[4729348] and not turned[4729348]
    return D.dead[5118448] and D.dead[5032848] and (harrier or D.dead[4729350])
end

function dropKey(director, name, item, eobj, args, position)
    director:log_message(LOG_DROPPED, { name, item })
    local where = { x = position.x, y = position.y, z = position.z }
    D:inSeconds(KEY_AFTER, function(d) d:spawn_eobj(eobj, where, args) end, true)
end

-- ---- What the server calls ----

function onSetup(director)
    director:set_sequence(1)
    sendVars(director)
    D:setup(director)
    -- The ways on and the gates stand shut, and the walls of snow.
    for _, door in ipairs({ BOSS1_WAY_ON, BOSS2_WAY_ON, EOBJ_GATE1, EOBJ_GATE2 }) do
        director:show_eobj(door)
    end
    for coffer, openings in pairs(LOOT) do
        director:treasure_loot(coffer, openings)
    end
end

function onCommence(director)
end

local function between(director)
    watchSteps()
    frostbite(director)
    iceRound(director)
    yells(director)
end

function onUpdate(director, health, player_health, info)
    D:update(director, health, player_health, info, between)
end

function onActorCast(director, layout_id, action_id, actor_id, x, y, z, target_id)
    D:cast(director, layout_id, action_id, actor_id, x, y, z, target_id)
end

function onActorDeath(director, layout_id, position)
    D:died(director, layout_id, position)
    if layout_id == BEAR and D:once("key1") then
        dropKey(director, BEAR_NAME, KEY1_ITEM, EOBJ_KEY1, KEY1_ARGS, position)
    elseif lastPackDown() and D:once("key2") then
        dropKey(director, KEY2_NAME, KEY2_ITEM, EOBJ_KEY2, KEY2_ARGS, position)
    end
end

-- Everyone back at the start: the fight's own is forgotten (each boss's `on_wipe`.)
function onPartyWipe(director)
    D:wipe(director)
    frozen = {}
    last_seen = {}
    still = {}
end

function onGimmickAccessor(director, actor_id, id, params)
    if id == EOBJ_KEY1 or id == EOBJ_KEY2 then
        director:event_action(EVENT_ACTION_PICK_UP, actor_id, id)
    elseif id == EOBJ_GATE1 or id == EOBJ_GATE2 then
        director:event_action(EVENT_ACTION_OPEN, actor_id, id)
    else
        director:finish_gimmick(actor_id)
    end
end

function isGimmickFunctional(id)
    if id == EOBJ_GATE1 then
        return key == 1
    elseif id == EOBJ_GATE2 then
        return key == 2
    elseif id == EOBJ_KEY1 then
        return done & 1 == 0
    elseif id == EOBJ_KEY2 then
        return done & 8 == 0
    end
    return true
end

-- A key picked up or a gate opened: its line, the object gone, the variables.
function onEventActionCast(director, actor_id, target)
    director:finish_gimmick(actor_id)
    if target == EOBJ_KEY1 then
        key = 1
        done = done | 1
        director:log_message(LOG_OBTAINED, { KEY1_ITEM })
    elseif target == EOBJ_KEY2 then
        key = 2
        done = done | 8
        director:log_message(LOG_OBTAINED, { KEY2_ITEM })
    elseif target == EOBJ_GATE1 and key == 1 then
        key = 0
        gate1_open = true
        director:log_message(LOG_GATE1, { 0 })
    elseif target == EOBJ_GATE2 and key == 2 then
        key = 0
        gate2_open = true
        director:log_message(LOG_GATE2, { 0 })
    else
        return
    end
    director:hide_eobj(target)
    sendVars(director)
    if target == EOBJ_GATE1 then
        director:eobj_timeline(TUNDRA_ICE, STATE_BACK)
        D:bringBoss(director, D:bossById(1))
    end
end

function getDebugShortcut(id)
    return 0
end

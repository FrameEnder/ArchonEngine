-- The Keeper of the Lake
--
-- From Bob's Chronofoil captures of 2026-12-31, all with Duty Support at 50: a65853e2 (visit 0.2, 19.0 minutes, a White
-- Mage, during quest 366, which unlocks it; b96b3828 has its first half minute), e5086d50 (0.2, 38.4 minutes, a tank)
-- and a4de9cfc (0.3, 22.2 minutes, a Summoner), read with `questkit chronofoil --battle`, `npc-audit` and packet by
-- packet; its layout and the client's GimmickRects (the harness, the same day); and the attacks' shapes and the arenas
-- from Boss Mod (github.com/awgil/ffxiv_bossmod, BSD-3-Clause). Four pulls of the first boss, five of the second, three
-- of the last. What's a guess is said where it stands and in docs/src/fork/known-issues.md. Numbers only.
--
-- Up the wreck of the Agrius to the forecastle's Einhander and his ceruleum tanks; across to the quarterdeck, where two
-- keys open two barriers and two generators keep two Magitek Reapers, to the Magitek Gunship; and up the stern with
-- another gunship's bombs falling on both sides, to Midgardsormr.
--
-- Written with the dungeon framework (content/lib/Dungeon.lua, loaded first). Seconds in comments are from a pull
-- unless they say otherwise. The two moves to the next deck are the zone's own (GimmickRects 971 and 973,
-- `zone::send_on`.)

-- ---- What stands where ----

-- The bosses' rooms. All three have the same EObjs (2002872 a wall, 2002735 a line), so they go by layout ID.
-- PlaceNames of logs 2012 to 2014. Their floors are Boss Mod's arenas, a yalm in.
BOSS1 = 9261953
BOSS1_WALL = 5072854
BOSS1_LINE = 5072853
BOSS1_PLACE = 1503
BOSS1_WAY_ON = 5072857
BOSS1_FLOOR = { x = 18.85, z = -17.0, half_x = 19.0, half_z = 19.0, round = true }
BOSS1_MIDDLE = { x = 18.8, y = 26.7, z = -17.0 }
BOSS2 = 5076378
BOSS2_WALL = 5076371
BOSS2_LINE = 5076370
BOSS2_PLACE = 1505
BOSS2_WAY_ON = 5076372
BOSS2_FLOOR = { x = 8.5, z = -150.0, half_x = 18.0, half_z = 18.0, round = true }
BOSS2_MIDDLE = { x = 8.46, y = 346.08, z = -149.82 }
BOSS2_HELPER = 5592823
BOSS3 = 9263441
BOSS3_WALL = 5097820
BOSS3_LINE = 5097818
BOSS3_PLACE = 1507
BOSS3_FLOOR = { x = -41.0, z = -78.0, half_x = 18.5, half_z = 18.5, round = true }
BOSS3_AT = { x = -40.79, y = 641.09, z = -98.25 }
BOSS3_MIDDLE = { x = -40.79, y = 641.04, z = -78.25 }
-- The last boss's helpers, with no layout ID on retail (BNpcBase 9020).
HELPER = 99009020
-- The duty's music, and a boss's (the director's 0x80000001; none was sent for the last.)
BGM = 243
BGM_BOSS = 116

-- The shortcut by the entrance (2000700) takes whoever uses it to a pop range of the layout's: the three it has before
-- the bosses' rooms as each is pulled, the two in them once the first two have fallen. (Nobody used it in the run:
-- which goes with when is read from where they are.)
SHORTCUTS = { 11438364, 11438365, 11438366 }
SHORTCUTS_AFTER = { 5072371, 5072811 }

-- DirectorVars: the key held (1 or 0), the bosses down (1, 4 and 8) and how many barriers are off.
VAR_KEY = 0
VAR_BOSSES = 1
VAR_BARRIERS = 2
BOSS_BITS = { 1, 4, 8 }

STATE_OPENS = { 4, 8 }
STATE_SHUTS = { 1, 2 }
CONTROL_APPEARS = 36
CONTROL_STATE = 106
STATE_HIDDEN = 7
-- (Retail's two bars, 2.0 s each: Snowcloak's.)
EVENT_ACTION_PICK_UP = 21
EVENT_ACTION_OPEN = 24
LOG_DROPPED = 2069
LOG_OBTAINED = 2031
NOBODY = 0xE0000000

-- The first deck: the first three down, the way on (0.35 s before four more are there); those four down, the next.
FIRST_PACK = { 5072832, 5072813, 5072831 }
FIRST_WALL = 5072812
SECOND_PACK = { 5072837, 5072835, 5072836, 5072833 }
SECOND_PACK_AFTER = 0.35
SECOND_WALL = 5097907

-- The second deck. As Einhander falls (0.5 s after) its first three come; the axe-bearer drops the key where it falls;
-- the party in the range before the barrier (GimmickRect 975) opens three ways further on, 0.4 s before ten more are
-- there; the terminal (the key, a 2.0 s bar) takes the first barrier off. Each generator down opens two ways and lets
-- its Reaper be hit; the Reaper by the second drops the second key, whose terminal takes the second barrier off, shuts
-- the first three ways again and brings the gunship 0.27 s after.
SECOND_DECK = { 5073691, 5073690, 5073688 }
SECOND_DECK_AFTER = 0.5
KEY1_BEARER = 5073691
KEY1_NAME = 3362
EOBJ_KEY1 = 2004844
KEY1_ARGS = 1538
KEY2_BEARER = 5073717
KEY2_NAME = 3358
EOBJ_KEY2 = 2004975
KEY2_ARGS = 67074
KEY_ITEM = 2001567
KEY_AFTER = 0.4
EOBJ_TERMINAL1 = 2004829
EOBJ_TERMINAL2 = 2004834
BARRIER1 = 5073685
BARRIER2 = 5073697
LOG_BARRIER = 2404
LOG_FIELD = 2405
RANGE_BARRIER = 5073692
WAYS_FURTHER_ON = { 5073693, 5073694, 5073695 }
FURTHER_ON = {
    5672373, 5672372, 5672371, 5073722, 5073721, 5073718, 5073717, 5073708, 5073733, 5073734,
}
FURTHER_ON_AFTER = 0.4
GENERATORS = {
    { layout = 5073733, reaper = 5073708, opens = { 5073730, 5073729 } },
    { layout = 5073734, reaper = 5073717, opens = { 5073732, 5073731 } },
}
-- The Reapers' clock once they can be hit (their timeline's `after`.)
REAPER_LOOSE = 1
BOSS2_COMES_AFTER = 0.27

-- The third deck. As the party comes on to it (GimmickRect 976) the gunship is there, with a helper and six enemies: it
-- flies in and drops a bomb (3500 from it, its helper's 3482 a moment later) under someone of the party every 11.3 s,
-- 9.0 s after it came first, on friend and foe. Once the six are down its next is for the barrier (0.15 s after the
-- last fell), which opens as the bomb takes what stands for it. Past it (GimmickRect 977) the helper goes, the next is
-- there with three more, and it flies on and starts again 15.0 s after; their fall is the second barrier's, and it
-- flies off.
GUNSHIP = 5674170
LOG_ASSAULT = 2431
LOG_RETREAT = 2432
ACTION_BOMB_RUN = 3500
ACTION_BOMB = 3482
BOMB_EVERY = 11.3
BOMB_WALL_AFTER = 0.3
-- (One bomb at a time: the barrier's waits till the last is 3.3 s old, and they go on from it till the party is past;
-- the second stretch's first comes 26.1 s after the last of those, or once it's there.)
BOMB_TAKES = 3.3
NEXT_STRETCH_AFTER = 26.1
WALL_HIT_BY = 3.8
RANGE_STERN = 5096996
RANGE_PAST_WALL = 5097769
STERN = {
    { helper = 5097065, packs = { 5681559, 5097026, 5097025, 5097024, 5096997, 5097023 }, first = 9.0,
      wall = 5097058, opens = 5097053, wall_at = { x = 57.84, y = 609.18, z = -69.09 },
      way = { { 130.5, 595.3, -65.4 }, { 120.5, 600.5, -65.6 }, { 111.5, 605.6, -63.8 }, { 102.3, 610.7, -60.7 },
              { 95.8, 614.3, -53.6 }, { 81.9, 620.5, -38.6 }, { 76.6, 621.7, -35.0 } } },
    { helper = 5097066, packs = { 5097763, 5097762, 5097757 }, first = 15.0,
      wall = 5097059, opens = 5097054, wall_at = { x = -39.13, y = 637.48, z = -14.88 },
      way = { { 65.1, 628.3, -23.9 }, { 50.2, 638.0, -12.8 }, { 45.1, 638.1, -15.8 }, { 23.5, 637.5, -16.4 },
              { 12.9, 638.4, -13.9 }, { -5.8, 642.0, -4.2 }, { -16.9, 644.7, 6.2 }, { -42.7, 650.6, 25.4 } } },
}
GUNSHIP_AWAY = {
    { -50.3, 651.8, 28.9 }, { -61.2, 649.7, 27.4 }, { -80.5, 643.6, 22.4 }, { -97.5, 633.0, 13.5 },
    { -111.3, 624.1, 4.7 }, { -130.7, 611.7, -7.6 },
}
GUNSHIP_SPEED = 12.0
GUNSHIP_AWAY_AFTER = 0.7
GUNSHIP_FADES_AFTER = 10.0

-- The cutscenes: 696 as the party passes the second barrier (GimmickRect 978, the last boss there 0.2 s into it), 737
-- at the clear.
RANGE_BOSS3 = 5097867
CUTSCENE_BOSS3 = 696
CUTSCENE_BOSS3_PARAMS = { 1, 244, 1, 0 }
BOSS3_COMES_AFTER = 0.2
CUTSCENE_CLEAR = 737
CUTSCENE_CLEAR_PARAMS = { 1, 18, 0, 0 }
-- Duty Support's members as event NPCs once it's cleared, by role: theirs only (Bob, 2026-12-23, of Snowcloak's.)
AFTER_CLEAR = { tank = 9415675, melee = 9415676, ranged = 9415678, healer = 9415679 }
AFTER_CLEAR_AFTER = 3.4

-- What the coffers held in the three runs (item IDs; two of them were left shut in one.)
LOOT = {
    [413] = { { 10000 }, { 9999 }, { 9988 } }, [414] = { { 10001 }, { 9986 }, { 9989 } },
    [415] = { { 10003 }, { 9987 }, { 9987 } }, [416] = { { 9998 }, { 9990 } },
    [417] = { { 9992 }, { 10003 }, { 9977, 9996 } }, [418] = { { 9945 }, { 9975 }, { 9979 } },
    [420] = { { 9946 }, { 9952 } },
}
COFFER_BOSS1 = 417
COFFER_BOSS2 = 418
COFFER_CLEAR = 420

-- ---- Einhander ----

-- Aero Blast (29273) at 5.14, then by turns, each after what came before it: a Resounding Screech (29270) 9.2 s after a
-- Blast or 12.15 after a Swing, and a Heavy Swing (29620, on his target, Lockon 218) or the next Blast 37.8 s after a
-- Screech with the line, 29.2 after one with the cannon. From a Screech: 3.97 s on the six birds round the room are
-- there (ActorControl 407, 7747), and 4.05 s later each lets its tank go (ActorControl 62 [0, 0] on the tank, the two
-- animations together, `play_together`.) At 5.12 he leaps (29646, and the move 1.25 s later) out past one of them to
-- the room's edge, 19.5 yalms from its middle, turns to face it and at 8.3 uses either his line back through it (29271:
-- the tank he's by and the one across go up at 14.15, the other four at 22.65, 29275 each) or the cannon on the middle
-- (29272, weaker further out: all the tanks at 14.15.) He leaps back to the middle at 15.35.
-- The first Screech is the line's and the second the cannon's (all three pulls with two); the third was the line's in
-- one and the cannon's in the other two.
-- With the cannon one of the six has nothing, any but the one he's by: one, two (twice), three and four places on from
-- it in the five seen.
TANK = 9263925
BIRD = 9263924
-- The six, round the middle: each with the one three on across from it.
TANKS = {
    { x = 29.82, z = -16.95, rotation = -1.570, away = { 1.0, 0.0 } },
    { x = 24.32, z = -7.42, rotation = -2.618, away = { 0.5, 0.866 } },
    { x = 13.32, z = -7.42, rotation = 2.618, away = { -0.5, 0.866 } },
    { x = 7.82, z = -16.95, rotation = 1.570, away = { -1.0, 0.0 } },
    { x = 13.32, z = -26.47, rotation = 0.524, away = { -0.5, -0.866 } },
    { x = 24.32, z = -26.47, rotation = -0.524, away = { 0.5, -0.866 } },
}
TANKS_Y = 26.6
ACTION_BLAST = 29273
ACTION_SCREECH = 29270
ACTION_SWING = 29620
ACTION_LEAP = 29646
ACTION_CANNON = 29271
ACTION_MINI_CANNON = 29272
ACTION_TANK = 29275
LOCKON_BUSTER = 218
EINHANDER_BEGINS = 5.14
SCREECH_AFTER_BLAST = 9.2
SCREECH_AFTER_SWING = 12.15
NEXT_AFTER_LINE = 37.8
NEXT_AFTER_CANNON = 29.2
EDGE = 19.5
TIMELINE_BIRD = 7747
TIMELINE_LETS_GO = 4573
TIMELINE_COMES_DOWN = 4561
-- (49, a pose or a look, three of them in a row each time: what they set isn't known.)
CONTROL_LOOK = 49
CONTROL_SHOWS = 62
BIRD_LOOKS_FIRST = { 16, 50, 114 }
BIRD_LOOKS = { 112, 114, 114 }
-- Duty Support's spots while the tanks are down: 9 yalms out across the line, on either side, then where the first of
-- the two was, 15.5. (Each a step from the next.)
OUT_THERE = 15.5
BESIDE = { tank = { 0.0, 0.0 }, melee = { -1.0, -1.0 }, ranged = { -1.0, 0.0 }, healer = { 0.0, -1.0 } }

-- ---- The Magitek Gunship ----

-- One after the other, each by what came before it: Flame Thrower (3389) at 5.2 and, 4.56 s after it begins, his
-- helper's 3390 five times, 1.03 s apart, all the way he faced then; 9.85 s after it began he goes for the run; 11.2 s
-- after the run's first fire Carpet Bomb (3391, his helper's 3392 0.5 s after on the same spot) under one of the party;
-- 5.8 s after that the next Flame Thrower.
-- The run: he goes to a corner of the room's eight (17 yalms from its middle), and 4.45 s after he's there flies across
-- at 9 yalms a second, his helper dropping four Garlean Fires (3411) under him, 1.2 s apart, each leaving its fire
-- (EObj 2005194) for 1.6 s. Below two fifths he goes on along the room's side from its end (8.0 s after the first fire,
-- four more 0.8 s apart) and the bomb comes 18.1 s after the first. At 70 % (65.6 to 69 as they came) four come
-- whatever he's doing, and the vanguard at 30 %. The first time a bomb is over since he went below 70 %, and again
-- since he went below two fifths, he goes for the run at once and there's no Flame Thrower: that gives every cast of
-- all five pulls. (Two fifths: he still used Flame Thrower at 41.0 %, and ran on along the side at 37.3.)
ACTION_FLAMES = 3389
ACTION_FLAMES_AGAIN = 3390
ACTION_BOMB_AIMED = 3391
ACTION_BOMB_FALLS = 3392
ACTION_FIRE = 3411
EOBJ_FIRE = 2005194
FIRE_ARGS = 0x500203
FIRE_ARGS_NEXT = 0x10000
FIRE_FLAGS = 5
FIRE_Y = 346.02
FIRE_RADIUS = 8.0
FIRE_AFTER = 0.25
FIRE_FOR = 1.6
FLAMES_FIRST = 4.56
FLAMES_EVERY = 1.03
RUN_CORNER = 17.05
RUN_SPEED = 9.0
RUN_STANDS = 4.45
RUN_AFTER_FLAMES = 9.85
BOMB_AFTER_RUN = 11.2
BOMB_AFTER_LONG_RUN = 18.1
NEXT_AFTER_BOMB = 5.8
RUN_ALONG_AFTER = 8.0
FIRES_ACROSS = { { 0.05, 1.25 }, { 1.25, 12.05 }, { 2.41, 22.5 }, { 3.62, 33.4 } }
FIRES_ALONG = { { 0.04, 1.3 }, { 0.84, 8.5 }, { 1.69, 16.1 }, { 2.49, 23.3 } }
FOUR_BELOW = 70
FOUR = { 5607135, 5607134, 5607133, 5607130 }
LONG_RUN_BELOW = 40
VANGUARD_BELOW = 30
VANGUARD = 5607155
-- How long each stood before its first step (all of them at the tank.)
ADD_STANDS = { [5607135] = 2.5, [5607134] = 4.8, [5607133] = 4.8, [5607130] = 4.8, [5607155] = 2.8 }
-- Beside him and behind him for the flames: how far round from where he faces (degrees), and how far off.
FLAMES_SPOTS = { tank = { 72, 7.5 }, melee = { 178, 8.9 }, ranged = { -170, 14.0 }, healer = { 170, 13.0 } }

-- ---- Midgardsormr ----
-- He never moves, turns or swings. Admonishment (29889) at 6.2, Inner Turmoil (29888) at 14.4, Phantom Kin (29277) at
-- 25.6, Disgust (29891, his helper's 29892 0.53 s after it lands) at 56.0, Phantom Kin at 62.1.
-- Phantom Kin: as it lands (3.99 s) his two mirages are at the room's sides, one of two places each, and come out (407,
-- 4563); tethered to him 2.05 s later (35 [0, 198, him, 15]); and then the Phantom attack, one of three (29278 round
-- him, 29279 all but, 29280 a line), 7.17 s after the Kin began (16.2 the first time,
-- his talk in between), with both mirages' lines (29290) as it lands; they go (47 and 407, 4574) 4.1 s after those
-- begin.
-- At 80.15, that Kin over, two talks, 5.0 s apart, and 9.0 s after the first he can't be targeted, his gauge
-- (ContentGauge 59) fills 12 every tenth of a second, and two mirages fight (hidden for 0.8 s, their first step 5.3 s
-- after that); Antipathy (29285) 13.1 s in, once (they stood 42 to 44 s). By the clock, not his health: he was at 59.7,
-- 69.0 and at 70.2 %. 0.05 s after the second falls he can be targeted again. From then: Animadversion (29281) at 2.1;
-- Akh Morn (29283 on one of the party, Lockon 305, then 29284 at 7.1, 8.17 and 9.23 after it began, shared) at 17.34;
-- and from 28.7 Phantom Kin, Antipathy at 21.28, Condescension (29602 on his target, Lockon 218) at 28.43, Disgust at
-- 40.58; the same again at 51.75, but with Akh Morn at 40.55 and Disgust 15.3 s after it. He fell within 5 s of that
-- all three times: that it all comes again then is a guess. Antipathy: his helpers' three rings on the room's middle,
-- 29286 with it, 29287 2.0 s and 29288 4.05 s after.
ACTION_ADMONISHMENT = 29889
ACTION_INNER = 29888
ACTION_KIN = 29277
PHANTOM_INNER = 29278
PHANTOM_OUTER = 29279
PHANTOM_LINE = 29280
PHANTOMS = { PHANTOM_INNER, PHANTOM_OUTER, PHANTOM_LINE }
-- Which of them each Phantom Kin of a fight may bring: the first was the line in all three pulls and the fourth the one
-- round him; the second never the line. Any of them after that.
PHANTOM_TURNS = { { PHANTOM_LINE }, { PHANTOM_INNER, PHANTOM_OUTER }, PHANTOMS, { PHANTOM_INNER } }
ACTION_MIRAGE = 29290
ACTION_DISGUST = 29891
ACTION_DISGUST_LANDS = 29892
ACTION_ANTIPATHY = 29285
ACTION_RINGS = { { 0.0, 29286 }, { 2.05, 29287 }, { 4.05, 29288 } }
ACTION_ANIMADVERSION = 29281
ACTION_AKH_MORN = 29283
ACTION_AKH_MORN_AGAIN = 29284
ACTION_CONDESCENSION = 29602
LOCKON_SHARED = 305
WEST_MIRAGE = 9263941
EAST_MIRAGE = 9263942
WEST = { x = -60.78, y = 641.1, rotation = 1.5708, rows = { -92.26, -83.26 } }
EAST = { x = -20.78, y = 641.1, rotation = -1.5708, rows = { -64.26, -73.26 } }
-- Once of twelve the two stood the other way about, both lines in the south half; never with the attack round him,
-- which would leave nowhere to stand. How often is a guess.
SWAPPED_WEST = { x = -60.78, row = -73.26 }
SWAPPED_EAST = { x = -20.78, row = -64.26 }
SWAPPED_ONE_IN = 5
TIMELINE_MIRAGE = 4563
TIMELINE_MIRAGE_GOES = 4574
CONTROL_TETHER = 35
CONTROL_UNTETHER = 47
MIRAGE_TETHER = { 0, 198 }
TETHER_LAST = 15
TWO = { 9263943, 9263944 }
TWO_AFTER = 0.26
TWO_APPEAR_AFTER = 1.02
TWO_HIT_AFTER = 1.06
TWO_FIGHT_AFTER = 6.0
COMMAND_GAUGE = 0x8000000C
GAUGE = 59
GAUGE_STEP = 12
GAUGE_FULL = 10000
GAUGE_AWAY = 0xFFFFFFFF
-- Full, his Animadversion takes everyone (a guess, as the Praetorium's: no run let it fill, 5200 the most.)
GAUGE_FULL_TIMES = 20
BOSS3_NAME = 3374
-- His talks: InstanceContentTextData, and how long each shows (ms.)
TALK_PULL = { 7510, 3000 }
TALK_KIN = { { 31.7, 7511, 5000 }, { 37.74, 7512, 4000 } }
TALK_TWO = { { 0.0, 7513, 4000 }, { 5.01, 7514, 4000 } }
TWO_COME_AT = 9.02
TWO_TALKS_AT = 80.15
TALK_BACK = { { 2.04, 7516, 4000 }, { 11.28, 7515, 6000 } }
-- Duty Support's spots.
FRONT = { tank = { -41.8, -83.3 }, melee = { -36.8, -84.3 }, ranged = { -44.8, -84.3 }, healer = { -39.8, -83.3 } }
ASIDE = { tank = { -33.8, -83.8 }, melee = { -47.8, -81.7 }, ranged = { -33.8, -74.0 }, healer = { -47.8, -77.8 } }
FAR = { tank = { -30.8, -77.6 }, melee = { -49.7, -77.0 }, ranged = { -34.6, -72.3 }, healer = { -48.2, -76.5 } }
OUT_OF_THE_FIRST = {
    tank = { -44.8, -84.3 }, melee = { -34.8, -82.3 }, ranged = { -46.8, -82.3 }, healer = { -36.8, -84.3 },
}
IN_THE_MIDDLE = {
    tank = { -42.8, -81.3 }, melee = { -36.8, -77.3 }, ranged = { -44.8, -79.3 }, healer = { -38.8, -81.3 },
}
-- Round whom Akh Morn is for, a step from them.
TOGETHER = { tank = { 0.2, 1.0 }, melee = { 0.9, -0.3 }, ranged = { -0.9, -0.3 }, healer = { 0.0, -1.0 } }
-- Where they stand between the mirages' lines (`safeRow`): beside his own line, or across his room.
BESIDE_LINE = { tank = -47.8, melee = -31.8, ranged = -49.8, healer = -33.8 }
ACROSS = { tank = -41.8, melee = -36.8, ranged = -44.8, healer = -39.8 }

-- ---- Duty Support's story lines (NpcYell), when retail's said them ----
-- By the layout's ranges for them (GimmickRects of TriggerIn 13). The three runs had the healer, the tank and the melee
-- missing in turn, which gives the whole table, 15032 to 15062: who speaks, who answers, and who speaks up for whom.
LINES = {
    [9395803] = { { "tank", 15032, 0 }, { "melee", 15034, 3.0, with = "tank" },
                  { "healer", 15033, 0, without = "tank" } },
    [9395809] = { { "ranged", 15035, 0 }, { "healer", 15036, 3.0 } },
    [9395810] = { { "melee", 15037, 0 }, { "ranged", 15039, 3.0, with = "melee" },
                  { "healer", 15038, 0, without = "melee" } },
    [9395811] = { { "melee", 15043, 0 }, { "tank", 15045, 3.0, with = "melee" },
                  { "healer", 15044, 0, without = "melee" } },
    [9395812] = { { "healer", 15047, 0 }, { "ranged", 15048, 3.0, with = "healer" },
                  { "melee", 15046, 0, without = "healer" } },
    [9395813] = { { "tank", 15049, 0 }, { "healer", 15051, 3.0, with = "tank" },
                  { "ranged", 15050, 0, without = "tank" } },
    [9395814] = { { "ranged", 15055, 0 }, { "melee", 15056, 3.0 } },
    [9395828] = { { "healer", 15058, 0 }, { "melee", 15059, 3.0, with = "healer" },
                  { "tank", 15057, 0, without = "healer" } },
    [9395831] = { { "melee", 15061, 0 }, { "healer", 15062, 3.0, with = "melee" },
                  { "tank", 15060, 0, without = "melee" } },
}
LINE_BOSS1_FALLS = {
    { "healer", 15041, 0 }, { "tank", 15042, 3.0, with = "healer" }, { "ranged", 15040, 0, without = "healer" },
}
LINE_BOSS2_FALLS = {
    { "tank", 15052, 0 }, { "ranged", 15054, 3.0, with = "tank" }, { "healer", 15053, 0, without = "tank" },
}

DUNGEON = Dungeon.new()
D = DUNGEON

key = 0
bosses_down = 0
barriers_off = 0
boss3_came = false
-- The gunship over the stern: its helper (an actor ID), when it last began a bomb, and how many rounds of them began.
rounds = 0
bomber = nil
bombed_at = nil
-- The fights' own: forgotten by a wipe.
tanks = {}
birds = {}
looked = false
fires = 0
four_came = false
vanguard_came = false
long_runs = false
no_flames = false
two_stage = nil
kins = 0
gauge = nil

-- ---- Small things ----

local function sendVars(director)
    director:set_data(VAR_KEY, key)
    director:set_data(VAR_BOSSES, bosses_down)
    director:set_data(VAR_BARRIERS, barriers_off)
end

local function idOf(layout)
    local it = D.info and D.info[layout]
    return it and it.id
end

local function tankOf(boss)
    local it = D.info and D.info[boss]
    return it and it.target_id
end

-- Which way from one spot another is, as the game turns (0 is +z.)
local function facing(from, x, z)
    return math.atan(x - from.x, z - from.z)
end

local function opens(director, wall)
    director:eobj_timeline(wall, STATE_OPENS, true)
end

local function talk(director, row)
    director:battle_talk(BOSS3, BOSS3_NAME, row[1], 0, row[2])
end

-- An action on whoever a boss is fighting, with its marker.
local function onItsTarget(director, boss, action, marker)
    local id, tank = idOf(boss), tankOf(boss)
    if id == nil or tank == nil then
        return
    end
    director:actor_use_action(id, action, tank)
    D:lockon(director, tank, marker)
end

local function used(director, boss, action)
    local id = idOf(boss)
    if id ~= nil then
        director:actor_use_action(id, action)
    end
end

function dropKey(director, name, eobj, args, position)
    director:log_message(LOG_DROPPED, { name, KEY_ITEM })
    local where = { x = position.x, y = position.y, z = position.z }
    D:inSeconds(KEY_AFTER, function(d) d:spawn_eobj(eobj, where, args) end, true)
end

-- ---- The first and second decks ----

D:pack({ name = "first", layouts = FIRST_PACK, on_fall = function(director)
    opens(director, FIRST_WALL)
    D:inSeconds(SECOND_PACK_AFTER, function(d)
        for _, layout in ipairs(SECOND_PACK) do
            d:spawn_bnpc(layout)
        end
    end, true)
end })
D:pack({ name = "second", layouts = SECOND_PACK, on_fall = function(director) opens(director, SECOND_WALL) end })

for index, generator in ipairs(GENERATORS) do
    D:pack({ name = "generator" .. index, layouts = { generator.layout }, on_fall = function(director)
        for _, wall in ipairs(generator.opens) do
            opens(director, wall)
        end
        director:log_message(LOG_FIELD, {})
        director:set_targetable(generator.reaper, true)
        director:hold_attacks(generator.reaper, false)
        director:restart_timeline(generator.reaper, REAPER_LOOSE)
    end })
end

function furtherOn(director)
    for _, wall in ipairs(WAYS_FURTHER_ON) do
        opens(director, wall)
    end
    D:inSeconds(FURTHER_ON_AFTER, function(d)
        for _, layout in ipairs(FURTHER_ON) do
            d:spawn_bnpc(layout)
        end
        for _, generator in ipairs(GENERATORS) do
            d:hold_attacks(generator.reaper, true)
        end
    end, true)
end

-- A Reaper's generator is in the fight as the Reaper is (retail's took its target in the same moment), and the first
-- thing the party's damage dealers go for.
function generatorsJoin(director)
    for _, generator in ipairs(GENERATORS) do
        local reaper = D.info[generator.reaper]
        if reaper ~= nil and reaper.target_id ~= nil and D.info[generator.layout] ~= nil
            and D:once("joined" .. generator.layout) then
            director:join_fight(generator.layout, generator.reaper)
            director:focus_bnpc(generator.layout)
        end
    end
end

-- ---- The gunship over the stern ----

function flyTo(director, way)
    director:sweep_bnpc_path(GUNSHIP, way, GUNSHIP_SPEED)
end

-- A bomb at a spot: the gunship turns to it and uses its run, its helper's bomb comes down there.
function bombs(director, at)
    local ship = D.info and D.info[GUNSHIP]
    if bomber == nil or ship == nil then
        return
    end
    bombed_at = D.clock
    director:warp_bnpc(bomber, at.x, at.y, at.z, 0.0)
    director:move_bnpc(GUNSHIP, ship.x, ship.y, ship.z, facing(ship, at.x, at.z), 20)
    D:inSeconds(0.05, function(d)
        if bomber == nil then
            return
        end
        d:actor_use_action(ship.id, ACTION_BOMB_RUN)
        d:aim_action(bomber, ACTION_BOMB, at.x, at.y, at.z)
        d:actor_use_action(bomber, ACTION_BOMB)
    end, true)
end

-- A bomb every 11.3 s from `due` on, the next counted from when this one was to come, not from the update that saw it;
-- till another round begins or there's none (`rounds`).
function bombRound(director, due)
    rounds = rounds + 1
    local mine = rounds
    local function next(d)
        if rounds ~= mine then
            return
        end
        local under = D:someOf(1)[1]
        if under ~= nil then
            bombs(d, { x = under.x, y = under.y, z = under.z })
        end
        due = due + BOMB_EVERY
        D:inSeconds(due - D.clock, next, true)
    end
    D:inSeconds(due - D.clock, next, true)
end

function beginStretch(director, which)
    local one = STERN[which]
    bomber = director:spawn_bnpc(one.helper) or one.helper
    director:hold_bnpc(bomber)
    for _, layout in ipairs(one.packs) do
        director:spawn_bnpc(layout)
    end
    flyTo(director, one.way)
    local first = one.first
    if bombed_at ~= nil then
        first = math.max(first, bombed_at + NEXT_STRETCH_AFTER - D.clock)
    end
    bombRound(director, D.clock + first)
end

function dropBomber(director)
    local gone = bomber
    bomber = nil
    if gone ~= nil then
        director:fade_out_bnpc(gone)
        D:inSeconds(1.0, function(d) d:despawn_bnpc(gone) end, true)
    end
end

function wallOpens(director, which)
    if not D:once("stern_wall" .. which) then
        return
    end
    opens(director, STERN[which].opens)
    if which == 2 then
        rounds = rounds + 1
        dropBomber(director)
        director:log_message(LOG_RETREAT, {})
        D:inSeconds(GUNSHIP_AWAY_AFTER, function(d) flyTo(d, GUNSHIP_AWAY) end, true)
        D:inSeconds(GUNSHIP_FADES_AFTER, function(d) d:fade_out_bnpc(GUNSHIP) end, true)
        D:inSeconds(GUNSHIP_FADES_AFTER + 1.3, function(d) d:despawn_bnpc(GUNSHIP) end, true)
    end
end

for index, one in ipairs(STERN) do
    D:pack({ name = "stern" .. index, layouts = one.packs, on_fall = function(director)
        D:inSeconds(BOMB_WALL_AFTER, function(d) d:hold_bnpc(d:spawn_bnpc(one.wall) or one.wall) end, true)
        local bomb = math.max(BOMB_WALL_AFTER, (bombed_at or -BOMB_TAKES) + BOMB_TAKES - D.clock)
        rounds = rounds + 1
        D:inSeconds(bomb, function(d)
            bombs(d, one.wall_at)
            bombRound(d, D.clock + BOMB_EVERY)
        end, true)
        -- (The bomb takes it, `onActorDeath`; if it hasn't by then, it's taken all the same: the way on.)
        D:inSeconds(bomb + WALL_HIT_BY, function(d)
            if not D.dead[one.wall] then
                d:kill_bnpc(one.wall)
                wallOpens(d, index)
            end
        end, true)
    end })
end

-- ---- Einhander ----

function bringTanks(director)
    tanks, birds = {}, {}
    looked = false
    for index, at in ipairs(TANKS) do
        tanks[index] = director:spawn_bnpc(TANK, at.x, TANKS_Y, at.z, at.rotation) or TANK
        birds[index] = director:spawn_bnpc(BIRD, at.x, TANKS_Y, at.z, at.rotation) or BIRD
        director:hold_bnpc(tanks[index])
        director:hold_bnpc(birds[index])
    end
end

function takeTanksAway(director)
    for index, _ in ipairs(TANKS) do
        if tanks[index] ~= nil then
            director:despawn_bnpc(tanks[index])
            director:despawn_bnpc(birds[index])
        end
    end
    tanks, birds = {}, {}
end

-- Where the party goes: `yalms` out from the middle the way of `away`, each a step from the next.
function awayFromMiddle(away, yalms)
    local spots = {}
    for role, step in pairs(BESIDE) do
        spots[role] = { BOSS1_MIDDLE.x + away[1] * yalms + step[1], BOSS1_MIDDLE.z + away[2] * yalms + step[2] }
    end
    return spots
end

function goesOff(director, index)
    if tanks[index] ~= nil then
        director:bnpc_control(tanks[index], CONTROL_SHOWS, { 0, 1 })
        director:actor_use_action(tanks[index], ACTION_TANK)
    end
end

function leaps(director, to, turned)
    local boss = idOf(BOSS1)
    if boss == nil then
        return
    end
    director:aim_action(BOSS1, ACTION_LEAP, to.x, BOSS1_MIDDLE.y, to.z)
    director:actor_use_action(boss, ACTION_LEAP, NOBODY)
    D:after(1.25, function(d)
        d:jump_bnpc(BOSS1, to.x, BOSS1_MIDDLE.y, to.z, nil, nil, true)
    end)
    if turned then
        D:after(1.6, function(d)
            d:move_bnpc(BOSS1, to.x, BOSS1_MIDDLE.y, to.z, facing(to, BOSS1_MIDDLE.x, BOSS1_MIDDLE.z))
        end)
    end
end

-- `mini`: the cannon on the middle, one of the six with nothing; else his line, all six.
function screech(director, mini)
    used(director, BOSS1, ACTION_SCREECH)
    local by = math.random(#TANKS)
    local across = (by + 2) % #TANKS + 1
    local bare = mini and (by - 1 + math.random(#TANKS - 1)) % #TANKS + 1 or nil
    local brought = {}
    for index, _ in ipairs(TANKS) do
        if index ~= bare then
            table.insert(brought, index)
        end
    end
    local looks = looked and BIRD_LOOKS or BIRD_LOOKS_FIRST
    looked = true
    D:after(3.97, function(d)
        for _, index in ipairs(brought) do
            for _, look in ipairs(looks) do
                d:bnpc_control(birds[index], CONTROL_LOOK, { look })
            end
            d:play_action_timeline(birds[index], TIMELINE_BIRD)
        end
    end)
    D:after(5.0, function(d) d:busy_bnpc(BOSS1, 11.7) end)
    local edge = {
        x = BOSS1_MIDDLE.x + TANKS[by].away[1] * EDGE, z = BOSS1_MIDDLE.z + TANKS[by].away[2] * EDGE,
    }
    D:after(5.12, function(d) leaps(d, edge, true) end)
    D:after(8.02, function(d)
        for _, index in ipairs(brought) do
            d:bnpc_control(tanks[index], CONTROL_SHOWS, { 0, 0 })
            d:play_together({ { birds[index], TIMELINE_LETS_GO }, { tanks[index], TIMELINE_COMES_DOWN } })
        end
    end)
    D:after(8.3, function(d)
        if mini then
            local boss = idOf(BOSS1)
            if boss ~= nil then
                d:aim_action(BOSS1, ACTION_MINI_CANNON, BOSS1_MIDDLE.x, BOSS1_MIDDLE.y, BOSS1_MIDDLE.z)
                d:actor_use_action(boss, ACTION_MINI_CANNON, NOBODY)
            end
            d:party_positions(awayFromMiddle(TANKS[bare].away, OUT_THERE), 15.0, true)
        else
            used(d, BOSS1, ACTION_CANNON)
        end
    end)
    D:after(14.15, function(d)
        for _, index in ipairs(brought) do
            if mini or index == by or index == across then
                goesOff(d, index)
            end
        end
        if not mini then
            local away, side = TANKS[by].away, math.random(2) == 1 and 1 or -1
            d:party_positions(awayFromMiddle({ away[2] * side, -away[1] * side }, 9.0), 8.4, true)
        end
    end)
    D:after(15.35, function(d) leaps(d, BOSS1_MIDDLE, false) end)
    if not mini then
        D:after(22.65, function(d)
            for _, index in ipairs(brought) do
                if index ~= by and index ~= across then
                    goesOff(d, index)
                end
            end
            d:party_positions(awayFromMiddle(TANKS[by].away, OUT_THERE), 8.2, true)
        end)
    end
end

-- Whether a Screech past the second is the cannon's.
function usesCannon()
    return math.random(2) == 1
end

-- What he does before his `n`th Screech, the Screech, and on.
function einhanderGoes(director, n)
    local swing = n % 2 == 0
    if swing then
        onItsTarget(director, BOSS1, ACTION_SWING, LOCKON_BUSTER)
    else
        used(director, BOSS1, ACTION_BLAST)
    end
    local mini = n == 2 or (n > 2 and usesCannon())
    D:after(swing and SCREECH_AFTER_SWING or SCREECH_AFTER_BLAST, function(d)
        screech(d, mini)
        D:after(mini and NEXT_AFTER_CANNON or NEXT_AFTER_LINE, function(d2) einhanderGoes(d2, n + 1) end)
    end)
end

function endBoss1(director)
    takeTanksAway(director)
    director:party_positions(nil)
end

D:boss({ id = 1, layout = BOSS1, wall = BOSS1_WALL, line = BOSS1_LINE, place = BOSS1_PLACE, arena = BOSS1_FLOOR,
    middle = BOSS1_MIDDLE, bgm = BGM_BOSS, after_bgm = BGM,
    on_pull = function(director)
        D:newPart()
        director:update_shortcut(SHORTCUTS[1])
        D:after(EINHANDER_BEGINS, function(d) einhanderGoes(d, 1) end)
    end,
    on_death = function(director)
        endBoss1(director)
        bosses_down = bosses_down | BOSS_BITS[1]
        sendVars(director)
        director:hide_eobj(BOSS1_WAY_ON)
        director:spawn_treasure(COFFER_BOSS1)
        director:update_shortcut(SHORTCUTS_AFTER[1])
        D:says(director, LINE_BOSS1_FALLS)
        D:inSeconds(SECOND_DECK_AFTER, function(d)
            for _, layout in ipairs(SECOND_DECK) do
                d:spawn_bnpc(layout)
            end
        end, true)
    end,
    on_wipe = function(director)
        endBoss1(director)
        bringTanks(director)
    end })

-- ---- The Magitek Gunship ----

-- Where the party stands for the flames: round from where he faces.
function besideHim(it, rotation)
    local spots = {}
    for role, at in pairs(FLAMES_SPOTS) do
        local turn = rotation + math.rad(at[1])
        spots[role] = { it.x + math.sin(turn) * at[2], it.z + math.cos(turn) * at[2] }
    end
    return spots
end

function flames(director)
    local it = D.info and D.info[BOSS2]
    if it == nil then
        return
    end
    local rotation = it.rotation or 0.0
    local helper = D:helperAt(director, it.x, it.y, it.z, rotation)
    director:actor_use_action(it.id, ACTION_FLAMES)
    D:after(0.3, function(d) d:busy_bnpc(BOSS2, 9.3) end)
    D:after(1.0, function(d) d:party_positions(besideHim(it, rotation), 8.2, true) end)
    for i = 0, 4 do
        D:after(FLAMES_FIRST + i * FLAMES_EVERY, function(d)
            if helper ~= nil then
                d:actor_use_action(helper, ACTION_FLAMES_AGAIN)
            end
        end)
    end
end

-- One of the room's eight corners (0 is +z, 45 degrees on each.)
function corner(index)
    local turn = math.rad(45 * index)
    return { x = BOSS2_MIDDLE.x + math.sin(turn) * RUN_CORNER, y = BOSS2_MIDDLE.y,
             z = BOSS2_MIDDLE.z + math.cos(turn) * RUN_CORNER }
end

-- A fire under him: his helper put there, its 3411, and what it leaves.
function fire(director, at)
    local n = fires
    fires = fires + 1
    local helper = D:helperAt(director, at.x, at.y, at.z)
    if helper == nil then
        return
    end
    D:after(0.1, function(d)
        d:aim_action(helper, ACTION_FIRE, at.x, at.y, at.z)
        d:actor_use_action(helper, ACTION_FIRE)
    end)
    local where = { x = at.x, y = FIRE_Y, z = at.z }
    D:after(0.1 + FIRE_AFTER, function(d)
        d:spawn_eobj(EOBJ_FIRE, where, FIRE_ARGS + (n % 4) * FIRE_ARGS_NEXT, 0, FIRE_FLAGS)
    end)
    D:after(0.1 + FIRE_AFTER + FIRE_FOR, function(d)
        d:eobj_control(EOBJ_FIRE, CONTROL_STATE, { STATE_HIDDEN }, where)
    end)
    D:after(0.1 + FIRE_AFTER + FIRE_FOR + 0.6, function(d) d:delete_eobj(EOBJ_FIRE, where) end)
end

function overThe(director, from, to, fires_at)
    local dx, dz = to.x - from.x, to.z - from.z
    local length = math.sqrt(dx * dx + dz * dz)
    director:sweep_bnpc(BOSS2, to.x, to.y, to.z, RUN_SPEED)
    for _, row in ipairs(fires_at) do
        local at = { x = from.x + dx * row[2] / length, y = from.y, z = from.z + dz * row[2] / length }
        D:after(row[1], function(d) fire(d, at) end)
    end
end

-- The party keeps off the way he'll take, from `before` seconds ahead.
function keepOff(director, from, to, fires_at, before)
    local dx, dz = to.x - from.x, to.z - from.z
    local length = math.sqrt(dx * dx + dz * dz)
    for i, row in ipairs(fires_at) do
        director:hazard(i, from.x + dx * row[2] / length, from.y, from.z + dz * row[2] / length, FIRE_RADIUS,
            before + row[1] + 0.6)
    end
end

-- The run, from when he sets off for his corner; when its first fire comes is given back. `along`: on along the room's
-- side at its end.
function run(director, along)
    local first = math.random(0, 7)
    local from, to = corner(first), corner(first + 4)
    local it = D.info and D.info[BOSS2]
    local lead = RUN_STANDS
    if it ~= nil then
        lead = lead + math.sqrt((from.x - it.x) ^ 2 + (from.z - it.z) ^ 2) / RUN_SPEED
    end
    local keeps = lead + 4.2 + (along and RUN_ALONG_AFTER - 1.0 or 0.0)
    D:goesTo(director, BOSS2, from, facing(from, to.x, to.z), RUN_SPEED, keeps)
    D:after(lead - 3.4, function(d) keepOff(d, from, to, FIRES_ACROSS, 3.4) end)
    D:after(lead, function(d) overThe(d, from, to, FIRES_ACROSS) end)
    if along then
        local last = corner(first + 4 + (math.random(2) == 1 and 2 or -2))
        D:after(lead + 4.4, function(d)
            d:move_bnpc(BOSS2, to.x, to.y, to.z, facing(to, last.x, last.z))
            keepOff(d, to, last, FIRES_ALONG, RUN_ALONG_AFTER - 4.4)
        end)
        D:after(lead + RUN_ALONG_AFTER, function(d) overThe(d, to, last, FIRES_ALONG) end)
    end
    return lead
end

-- Under one of the party, not his tank.
function carpetBomb(director)
    local it, under = D.info and D.info[BOSS2], D:someOf(1, BOSS2)[1]
    if it == nil or under == nil then
        return
    end
    local at = { x = under.x, y = BOSS2_MIDDLE.y, z = under.z }
    local helper = D:helperAt(director, it.x, it.y, it.z)
    director:aim_action(BOSS2, ACTION_BOMB_AIMED, at.x, at.y, at.z)
    director:actor_use_action(it.id, ACTION_BOMB_AIMED, NOBODY)
    D:after(0.5, function(d)
        if helper ~= nil then
            d:aim_action(helper, ACTION_BOMB_FALLS, at.x, at.y, at.z)
            d:actor_use_action(helper, ACTION_BOMB_FALLS)
        end
    end)
end

function comeToFight(director, layouts)
    for _, layout in ipairs(layouts) do
        director:spawn_bnpc(layout)
        director:hold_bnpc(layout)
        D.dead[layout] = nil
        D:inSeconds(ADD_STANDS[layout], function(d)
            if D.fight == 2 and not D.dead[layout] then
                d:hold_bnpc(layout, false)
                d:join_fight(layout, BOSS2)
            end
        end)
    end
end

function gunshipFlames(director)
    flames(director)
    D:after(RUN_AFTER_FLAMES, gunshipRuns)
end

function gunshipRuns(director)
    no_flames = false
    local lead = run(director, long_runs)
    D:after(lead + (long_runs and BOMB_AFTER_LONG_RUN or BOMB_AFTER_RUN), function(d)
        carpetBomb(d)
        D:after(NEXT_AFTER_BOMB, function(d2)
            if no_flames then
                gunshipRuns(d2)
            else
                gunshipFlames(d2)
            end
        end)
    end)
end

function gunshipLooks(director)
    local health = D.health[BOSS2]
    if D.fight ~= 2 or health == nil then
        return
    end
    if health <= FOUR_BELOW and not four_came then
        four_came, no_flames = true, true
        comeToFight(director, FOUR)
    end
    if health <= LONG_RUN_BELOW and not long_runs then
        long_runs, no_flames = true, true
    end
    if health <= VANGUARD_BELOW and not vanguard_came then
        vanguard_came = true
        comeToFight(director, { VANGUARD })
    end
end

function endBoss2(director)
    for _, layout in ipairs(FOUR) do
        director:despawn_bnpc(layout)
    end
    director:despawn_bnpc(VANGUARD)
    for i = 1, 4 do
        director:clear_hazard(i)
    end
    director:delete_eobj(EOBJ_FIRE, true)
    director:party_positions(nil)
    fires = 0
    four_came, vanguard_came, long_runs, no_flames = false, false, false, false
end

D:boss({ id = 2, layout = BOSS2, wall = BOSS2_WALL, line = BOSS2_LINE, place = BOSS2_PLACE, arena = BOSS2_FLOOR,
    middle = { x = 5.78, y = 345.8, z = -147.92 }, helpers = { layout = BOSS2_HELPER, count = 1 }, comes_later = true,
    ready = function() return barriers_off == 2 end,
    bgm = BGM_BOSS, after_bgm = BGM,
    on_pull = function(director)
        D:newPart()
        director:update_shortcut(SHORTCUTS[2])
        D:after(5.2, gunshipFlames)
    end,
    on_death = function(director)
        endBoss2(director)
        bosses_down = bosses_down | BOSS_BITS[2]
        sendVars(director)
        director:hide_eobj(BOSS2_WAY_ON)
        director:spawn_treasure(COFFER_BOSS2)
        director:update_shortcut(SHORTCUTS_AFTER[2])
        D:says(director, LINE_BOSS2_FALLS)
    end,
    on_wipe = endBoss2 })

-- ---- Midgardsormr ----

-- The row between the mirages' lines (each 12 across) where the party's safe from this one of his three.
function safeRow(phantom, west, east)
    if phantom == PHANTOM_INNER then
        return east == EAST.rows[1] and -75.3 or -66.3
    elseif west == SWAPPED_WEST.row then
        return -83.3
    end
    return west == WEST.rows[1] and -83.3 or -90.3
end

function phantomSpots(phantom, row)
    local spots = {}
    for role, x in pairs(phantom == PHANTOM_LINE and BESIDE_LINE or ACROSS) do
        spots[role] = { x, row }
    end
    return spots
end

-- Phantom Kin, and his Phantom attack `after` seconds from its start.
function phantomKin(director, after)
    used(director, BOSS3, ACTION_KIN)
    local boss = idOf(BOSS3)
    local west, east = WEST.rows[math.random(2)], EAST.rows[math.random(2)]
    kins = kins + 1
    local may_be = PHANTOM_TURNS[kins] or PHANTOMS
    local phantom = may_be[math.random(#may_be)]
    local swapped = phantom ~= PHANTOM_INNER and math.random(SWAPPED_ONE_IN) == 1
    if swapped then
        west, east = SWAPPED_WEST.row, SWAPPED_EAST.row
    end
    D:after(3.99, function(d)
        d:warp_bnpc(swapped and EAST_MIRAGE or WEST_MIRAGE, WEST.x, WEST.y, west, WEST.rotation)
        d:warp_bnpc(swapped and WEST_MIRAGE or EAST_MIRAGE, EAST.x, EAST.y, east, EAST.rotation)
        D:after(0.1, function(d2)
            d2:play_action_timeline(WEST_MIRAGE, TIMELINE_MIRAGE)
            d2:play_action_timeline(EAST_MIRAGE, TIMELINE_MIRAGE)
        end)
    end)
    D:after(6.04, function(d)
        for _, mirage in ipairs({ WEST_MIRAGE, EAST_MIRAGE }) do
            d:bnpc_control(mirage, CONTROL_TETHER, { MIRAGE_TETHER[1], MIRAGE_TETHER[2], boss, TETHER_LAST })
        end
    end)
    D:after(after, function(d) used(d, BOSS3, phantom) end)
    D:after(after + 1.0, function(d)
        d:party_positions(phantomSpots(phantom, safeRow(phantom, west, east)), 9.0, true)
    end)
    D:after(after + 7.0, function(d)
        for _, mirage in ipairs({ WEST_MIRAGE, EAST_MIRAGE }) do
            local id = idOf(mirage)
            if id ~= nil then
                d:actor_use_action(id, ACTION_MIRAGE)
            end
        end
    end)
    D:after(after + 11.1, function(d)
        for _, mirage in ipairs({ WEST_MIRAGE, EAST_MIRAGE }) do
            d:bnpc_control(mirage, CONTROL_UNTETHER, { 0 })
            d:play_action_timeline(mirage, TIMELINE_MIRAGE_GOES)
        end
    end)
end

function disgust(director)
    used(director, BOSS3, ACTION_DISGUST)
    D:after(4.45, function(d)
        local helper = D:helperAt(d, BOSS3_MIDDLE.x, BOSS3_MIDDLE.y, BOSS3_MIDDLE.z, 0.0)
        if helper ~= nil then
            D:after(0.08, function(d2) d2:actor_use_action(helper, ACTION_DISGUST_LANDS) end)
        end
    end)
end

function antipathy(director)
    used(director, BOSS3, ACTION_ANTIPATHY)
    director:party_positions(OUT_OF_THE_FIRST, 4.3, true)
    for _, ring in ipairs(ACTION_RINGS) do
        D:after(ring[1], function(d)
            local helper = D:helperAt(d, BOSS3_MIDDLE.x, BOSS3_MIDDLE.y, BOSS3_MIDDLE.z, 0.0)
            if helper ~= nil then
                d:actor_use_action(helper, ring[2])
            end
        end)
    end
    D:after(4.3, function(d) d:party_positions(IN_THE_MIDDLE, 4.5, true) end)
end

-- On one of the party, whoever it is (a tank twice, the Conjurer, the Thaumaturge and a Summoner once each); the rest
-- come to them.
function akhMorn(director)
    local boss, on = idOf(BOSS3), D:someOf(1)[1]
    if boss == nil or on == nil then
        return
    end
    director:actor_use_action(boss, ACTION_AKH_MORN, on.id)
    D:lockon(director, on.id, LOCKON_SHARED)
    local spots = {}
    for role, step in pairs(TOGETHER) do
        local there = not on.player and D:isA(on, role)
        spots[role] = there and { on.x, on.z } or { on.x + step[1], on.z + step[2] }
    end
    director:party_positions(spots, 10.0, true)
    for _, at in ipairs({ 7.1, 8.17, 9.23 }) do
        D:after(at, function(d) d:actor_use_action(boss, ACTION_AKH_MORN_AGAIN, on.id) end)
    end
end

function setGauge(director, value)
    gauge = value
    director:command(COMMAND_GAUGE, { GAUGE, value })
end

-- 12 more every tenth of a second while the two stand.
function gaugeFills(director)
    if two_stage ~= "out" or gauge == nil or gauge >= GAUGE_FULL then
        return
    end
    setGauge(director, math.min(gauge + GAUGE_STEP, GAUGE_FULL))
    D:after(0.1, gaugeFills)
end

function theTwo(director)
    two_stage = "out"
    D:newPart()
    director:set_targetable(BOSS3, false)
    setGauge(director, 0)
    D:after(0.13, gaugeFills)
    D:after(TWO_AFTER, function(d)
        for _, layout in ipairs(TWO) do
            D.dead[layout] = nil
            d:spawn_bnpc(layout)
            d:hold_bnpc(layout)
        end
    end)
    D:after(TWO_APPEAR_AFTER, function(d)
        for _, layout in ipairs(TWO) do
            d:bnpc_control(layout, CONTROL_APPEARS, { 1, TIMELINE_MIRAGE })
        end
    end)
    D:after(TWO_HIT_AFTER, function(d)
        for _, layout in ipairs(TWO) do
            d:set_targetable(layout, true)
        end
    end)
    D:after(TWO_FIGHT_AFTER, function(d)
        for _, layout in ipairs(TWO) do
            if not D.dead[layout] then
                d:hold_bnpc(layout, false)
                d:join_fight(layout, BOSS3)
            end
        end
    end)
    D:after(13.1, antipathy)
end

function heIsBack(director)
    two_stage = "over"
    D:newPart()
    director:set_targetable(BOSS3, true)
    for _, row in ipairs(TALK_BACK) do
        D:after(row[1], function(d) talk(d, { row[2], row[3] }) end)
    end
    D:plays(director, {
        { 2.1, function(d)
            if gauge ~= nil and gauge >= GAUGE_FULL then
                d:scale_action(ACTION_ANIMADVERSION, GAUGE_FULL_TIMES)
            end
            used(d, BOSS3, ACTION_ANIMADVERSION)
            D:after(1.0, function(d2) d2:party_positions(FRONT, 13.0) end)
            D:after(7.0, function(d2)
                setGauge(d2, GAUGE_AWAY)
                gauge = nil
                D:after(1.0, function(d3) d3:scale_action(ACTION_ANIMADVERSION) end)
            end)
        end },
        { 17.34, akhMorn },
        { 28.7, function(d)
            D:plays(d, {
                { 0.0, function(d2) phantomKin(d2, 7.17) end },
                { 21.28, antipathy },
                { 28.43, function(d2) onItsTarget(d2, BOSS3, ACTION_CONDESCENSION, LOCKON_BUSTER) end },
                { 40.58, disgust },
                { 51.75, function(d2) phantomKin(d2, 7.17) end },
                { 73.03, antipathy },
                { 80.18, function(d2) onItsTarget(d2, BOSS3, ACTION_CONDESCENSION, LOCKON_BUSTER) end },
                { 92.3, akhMorn },
                { 107.62, disgust },
            }, 118.8)
        end },
    })
end

-- His second Phantom Kin over, the two are on their way, whatever his health.
function theTwoCome(director)
    two_stage = "coming"
    D:newPart()
    for _, row in ipairs(TALK_TWO) do
        D:after(row[1], function(d) talk(d, { row[2], row[3] }) end)
    end
    D:after(TWO_COME_AT, theTwo)
end

function endBoss3(director)
    for _, layout in ipairs(TWO) do
        director:despawn_bnpc(layout)
    end
    if gauge ~= nil then
        setGauge(director, GAUGE_AWAY)
        gauge = nil
    end
    director:scale_action(ACTION_ANIMADVERSION)
    director:party_positions(nil)
    two_stage = nil
    kins = 0
end

function takeMirages(director)
    director:despawn_bnpc(WEST_MIRAGE)
    director:despawn_bnpc(EAST_MIRAGE)
end

function bringMirages(director)
    for _, mirage in ipairs({ EAST_MIRAGE, WEST_MIRAGE }) do
        director:spawn_bnpc(mirage)
        director:hold_bnpc(mirage)
    end
end

D:boss({ id = 3, layout = BOSS3, wall = BOSS3_WALL, line = BOSS3_LINE, place = BOSS3_PLACE, arena = BOSS3_FLOOR,
    middle = BOSS3_AT, helpers = { layout = HELPER, count = 4, release = true }, comes_later = true, last = true,
    bgm = false,
    ready = function() return boss3_came end,
    on_pull = function(director)
        D:newPart()
        director:update_shortcut(SHORTCUTS[3])
        talk(director, TALK_PULL)
        for _, row in ipairs(TALK_KIN) do
            D:after(row[1], function(d) talk(d, { row[2], row[3] }) end)
        end
        D:plays(director, {
            { 6.2, function(d)
                used(d, BOSS3, ACTION_ADMONISHMENT)
                D:after(0.9, function(d2) d2:party_positions(ASIDE, 7.0, true) end)
            end },
            { 14.4, function(d)
                used(d, BOSS3, ACTION_INNER)
                D:after(0.9, function(d2) d2:party_positions(FAR, 3.6, true) end)
            end },
            { 25.6, function(d) phantomKin(d, 16.2) end },
            { 55.9, disgust },
            { 62.0, function(d) phantomKin(d, 7.17) end },
            { TWO_TALKS_AT, theTwoCome },
        })
    end,
    on_death = function(director)
        endBoss3(director)
        takeMirages(director)
        bosses_down = bosses_down | BOSS_BITS[3]
        sendVars(director)
        director:spawn_treasure(COFFER_CLEAR)
        director:play_cutscene(CUTSCENE_CLEAR, CUTSCENE_CLEAR_PARAMS)
        director:complete_duty()
        if D.duty_support then
            D:inSeconds(AFTER_CLEAR_AFTER, function(d)
                for role, layout in pairs(AFTER_CLEAR) do
                    if D:hasMember(role) then
                        d:spawn_bnpc(layout)
                    end
                end
            end)
        end
    end,
    on_wipe = function(director)
        endBoss3(director)
        takeMirages(director)
        bringMirages(director)
        director:set_targetable(BOSS3, true)
    end })

-- ---- What the server calls ----

function onSetup(director)
    director:set_sequence(1)
    sendVars(director)
    D:setup(director)
    bringTanks(director)
    -- The ways on stand shut.
    for _, door in ipairs({ BOSS1_WAY_ON, BOSS2_WAY_ON }) do
        director:show_eobj(door)
    end
    for coffer, openings in pairs(LOOT) do
        director:treasure_loot(coffer, openings)
    end
end

function onCommence(director)
end

local function between(director)
    generatorsJoin(director)
    gunshipLooks(director)
end

function onUpdate(director, health, player_health, info)
    D:update(director, health, player_health, info, between)
end

function onActorCast(director, layout_id, action_id, actor_id, x, y, z, target_id)
    D:cast(director, layout_id, action_id, actor_id, x, y, z, target_id)
end

function onActorDeath(director, layout_id, position)
    D:died(director, layout_id, position)
    if layout_id == KEY1_BEARER and D:once("key1") then
        dropKey(director, KEY1_NAME, EOBJ_KEY1, KEY1_ARGS, position)
    elseif layout_id == KEY2_BEARER and D:once("key2") then
        dropKey(director, KEY2_NAME, EOBJ_KEY2, KEY2_ARGS, position)
    end
    for index, one in ipairs(STERN) do
        if layout_id == one.wall then
            wallOpens(director, index)
        end
    end
    if two_stage == "out" and D:allDead(TWO) then
        -- (They fall 2.0 s after their own last action: retail had him back 2.09 s after the second had no health.)
        D:after(2.05, heIsBack)
    end
end

function onPartyWipe(director)
    D:wipe(director)
end

-- The zone's ranges as a player is in one (every look: each once.)
function onGimmickRect(director, range)
    if LINES[range] ~= nil then
        if D:once("line" .. range) then
            D:says(director, LINES[range])
        end
    elseif range == RANGE_BARRIER and D.dead[BOSS1] and D:once("further_on") then
        furtherOn(director)
    elseif range == RANGE_STERN and D.dead[BOSS2] and D:once("stern") then
        director:log_message(LOG_ASSAULT, {})
        director:spawn_bnpc(GUNSHIP)
        director:hold_bnpc(GUNSHIP)
        beginStretch(director, 1)
    elseif range == RANGE_PAST_WALL and D.done["stern_wall1"] and D:once("past_wall") then
        dropBomber(director)
        beginStretch(director, 2)
    elseif range == RANGE_BOSS3 and D.done["stern_wall2"] and D:once("last_room") then
        director:play_cutscene(CUTSCENE_BOSS3, CUTSCENE_BOSS3_PARAMS)
        D:inSeconds(BOSS3_COMES_AFTER, function(d)
            boss3_came = true
            bringMirages(d)
            D:bringBoss(d, D:bossById(3))
        end, true)
    end
end

function onGimmickAccessor(director, actor_id, id, params)
    if id == EOBJ_KEY1 or id == EOBJ_KEY2 then
        director:event_action(EVENT_ACTION_PICK_UP, actor_id, id)
    elseif id == EOBJ_TERMINAL1 or id == EOBJ_TERMINAL2 then
        director:event_action(EVENT_ACTION_OPEN, actor_id, id)
    else
        director:finish_gimmick(actor_id)
    end
end

function isGimmickFunctional(id)
    if id == EOBJ_TERMINAL1 then
        return key == 1 and barriers_off == 0
    elseif id == EOBJ_TERMINAL2 then
        return key == 1 and barriers_off == 1
    elseif id == EOBJ_KEY1 or id == EOBJ_KEY2 then
        return not D.done["picked_up" .. id]
    end
    return true
end

-- A key picked up or a barrier taken off: its line, the object gone, the variables.
function onEventActionCast(director, actor_id, target)
    director:finish_gimmick(actor_id)
    if (target == EOBJ_KEY1 or target == EOBJ_KEY2) and D:once("picked_up" .. target) then
        key = 1
        director:log_message(LOG_OBTAINED, { KEY_ITEM })
    elseif target == EOBJ_TERMINAL1 and key == 1 and barriers_off == 0 then
        key, barriers_off = 0, 1
        director:log_message(LOG_BARRIER, { 0 })
        opens(director, BARRIER1)
    elseif target == EOBJ_TERMINAL2 and key == 1 and barriers_off == 1 then
        key, barriers_off = 0, 2
        director:log_message(LOG_BARRIER, { 0 })
        for _, wall in ipairs(WAYS_FURTHER_ON) do
            director:eobj_timeline(wall, STATE_SHUTS, false)
        end
        opens(director, BARRIER2)
        D:inSeconds(BOSS2_COMES_AFTER, function(d) D:bringBoss(d, D:bossById(2)) end, true)
    else
        return
    end
    director:hide_eobj(target)
    sendVars(director)
end

function getDebugShortcut(id)
    return SHORTCUTS[id + 1] or 0
end

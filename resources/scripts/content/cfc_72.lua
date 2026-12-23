-- The Whorleater (Hard) (ContentFinderCondition 72, InstanceContent 20017, territory 281, director 0x80034E31): a trial
-- for a full party of eight, level 50, on a barge with Leviathan.
--
-- Three retail runs: Bob's Chronofoil captures 1890bb0c (battle 2.1: three wipes, then a clear), 2f153964 (1.1: a
-- clear in one go) and a992d4c2 (0.1: a wipe, then a clear) of 2026-12-09, seven pulls in all; `questkit chronofoil
-- --battle` and the visits' packets. Numbers only. Checked against The Scrub's guide (Bob's transcript of 2026-12-09),
-- the Console Games Wiki's and Gamer Escape's pages and thonky.com's guide, and the game's Action, Status, Knockback,
-- GimmickAccessor, BNpcName and EObj sheets (read through the ControlPanel's harness, 2026-12-09): they name what no
-- run reached, the wavetooth Sahagin's Dreadstorm and its Hysteria (`known-issues.md`.)
--
-- Who's there (drop-in `territory_281.json`, all the director's): Leviathan's head (base 2663, 258511 HP) at the
-- north end from the start, his tail (2694) from his first dive, one health between them (`director:share_health`:
-- the captures' samples of the two agreed whenever both were seen); fourteen helpers (2696) and four that knock the
-- party about (2765) where nobody sees them; the converter's actor (2948), what the Gyre Spumes draw on; the adds
-- (wavespine Sahagin 2692, gyre spumes 2693, the wavetooth Sahagin 2691); the dive across the barge (2695), once.
--
-- The fight, from the pull (talk 5200 as the head first has someone, in all seven):
--   * Below 90 % his first dive: the head under (54 `[0]`, ActionTimeline 2703), up at the barge's west side 7.17 s
--     later (414 `[1]`, the barge's 410 `[3]`, 1860; a knocker's 1938 on all 2.27 s after), 2165 (5.2 s after 1860:
--     he turns shots back, status 478) and his tail out on the east side 0.85 s after that (Appear 142), 2164 2.86 s
--     on (it turns spells back, 477: `server/reflect.rs`.)
--   * At 80 % and 72 % two wavespine Sahagin each, at 60 % talk 5201 and the four Gyre Spumes, which draw on the
--     converter's power (the director's variable 0, 100 at the start) till they fall; the converter can be used once
--     all four have (54 `[1]` on it, log message 2247), and the ultimate comes in place of his next special (Tidal
--     Wave, 1872: lethal unless the converter was used with 30 or more power and its barrier is up; used before the
--     ultimate began and its barrier gone, he dives across the barge first, 2695's 1869 and a helper's 1861.) A
--     regular dive comes instead 36 s after the Gyre Spumes if they're still up (one pull of seven.)
--   * After the ultimate he comes up elsewhere, talk 5203 and music 204, and the Wavetooth with his first 1855 (all
--     four pulls that had one: within a second of it, at 23 to 41 % health.)
--   * Both parts fall together: talk 5204, the closing scene 525 (flags 0x8502403), the duty complete.
-- What each NPC does by itself is its timeline's (`WhorleaterHard*_<base>.json`): the head and the tail never move or
-- turn but as the director puts them (`fixed`; retail's sent no ActorMove in seven pulls), and swing on retail's clock
-- (`auto_attack`); the head's specials are on the director's clock (`ROTATION`), each with the helpers' part in it,
-- and his auto-attacks fall round them as retail's did (`autosBefore`.)

ENTRANCE_ROTATION = -3.1416 -- south, at the head (all eight spawned at z 14.6 facing -3.142 in the three captures)

HEAD = 4600253
TAIL = 4600281
HELPER = 4600362
HELPER_COUNT = 14
KNOCKER = 4619402
KNOCKER_COUNT = 4
CONVERTER_ACTOR = 4634284
WAVESPINE = 4600387
GYRE_SPUME = 4600453
WAVETOOTH = 4600398
DIVE = 4600405 -- base 2695 (`spinningDive`)

NAME_HEAD = 2550

-- The barge's event objects (their base IDs.)
EOBJ_CONVERTER = 2003498 -- layout 4600284, at (-0.07, 18.83)
EOBJ_GAUGE = 2003496 -- 4600282
EOBJ_BARRIER = 2003497 -- 4600283
EOBJ_BARGE = 2003503 -- 4600361: 410 `[3]` as he comes up, `[5]` with his 1867 (0.09 s before it, nine times of nine)

FLOOR = 0.03

-- Talk (DirectorPopupMessage, name 2550, 3000 ms each.)
TALK_PULL = 5200
TALK_GYRE = 5201
TALK_ULTIMATE = 5202
TALK_AFTER_ULTIMATE = 5203
TALK_DEATH = 5204

-- Music and weather: 204 and weather 24 (forced) with 5203, 1.1 and 2.1's; 203 and 23 again after a wipe.
music_changed = false
BGM_AFTER_ULTIMATE = 204
WEATHER_AFTER_ULTIMATE = 24
BGM_DUTY = 203
WEATHER_DUTY = 23

CONTROL_TARGETABLE = 54
CONTROL_SHOWN = 414 -- `[0]` under the water, `[1]` up
CONTROL_BARGE = 410
CONTROL_STATE = 413
CONTROL_OWNER = 417

TIMELINE_DIVE_HEAD = 2703
TIMELINE_DIVE_TAIL = 2704
TIMELINE_ULTIMATE_HEAD = 2727
TIMELINE_TAIL_BACK = 2735
APPEAR = 142

-- His own actions.
ACTION_EMERGE = 1860
ACTION_SHOTS_BACK = 2165 -- the head's: status 478
ACTION_SPELLS_BACK = 2164 -- the tail's: status 477
ACTION_TIDAL_WAVE = 1872
-- The head's specials: 1876 with a helper's 1877 on his target, 1855 round him, 1858 with two helpers' 1859 on the
-- party's two healers (all sixteen times; the guides' Waterspout "on a random healer"), 1867 with a helper's 1868 on
-- everyone (and the barge's 410 `[5]`); all with no cast bar, the helpers' at the same moment as his (every one of 41),
-- each helper put on its spot 0.09 s before (ActorSetPos facing 0, `HELPER_PUT_BEFORE`.) Retail named no one with the
-- helpers (no 417 or name control from them but 417 with no one as he fell) and used the same two of its fourteen:
-- the last spawned for 1877 and the first 1859, the one before it for the second 1859, 1868, 1873 and 1861
-- (`HELPER_FIRST`, `HELPER_SECOND`; 1890bb0c, 2f153964, a992d4c2.)
ACTION_TARGET_CALL, ACTION_TARGET = 1876, 1877
ACTION_ROUND = 1855
ACTION_TWO_CALL, ACTION_TWO = 1858, 1859
ACTION_SLAM_CALL, ACTION_SLAM = 1867, 1868
HELPER_PUT_BEFORE = 0.09
HELPER_FIRST, HELPER_SECOND = HELPER_COUNT, HELPER_COUNT - 1
-- A helper's 1873 with the ultimate (Grand Fall: 3.0 s cast by the sheet, 2.7 shown; Heavy), facing -3.142, where one
-- of the party stands (the guides': "an AoE on a player that stays where they stood"; retail's at (0.66, 12.5),
-- (12.04, -7.71), (4.5, 7.16), (-0.32, 13.9), (2.64, 9.6), (5.42, 16.34) in six pulls). The sheet's circle: 8 yalms.
ACTION_HEAVY = 1873
HEAVY_CAST = 3.0
HEAVY_FACING = -3.142
HEAVY_RADIUS = 8.0
HEAVY_HAZARD = 1873
-- The knockers': 1938 as he comes up on the north side, 1937 on the south (`EMERGE`), 2.27 s after he's up (2.27 to
-- 2.28, fourteen times), always the last of the four.
ACTION_KNOCK_NORTH, ACTION_KNOCK_SOUTH = 1938, 1937
KNOCK_AFTER = 2.27
-- The Gyre Spumes': 1870 on the converter's actor (7 off its power), and 1871 (Splash) on everyone the moment one
-- falls, from the spume itself (28 of 28: its timeline's `dying_action`, its death 3.02 s after.) The converter can be
-- used 3.08 s after the last falls (3.06 to 3.09, seven times: its 54 `[1]` and log message 2247 2.0 s before that
-- one's Defeated.)
ACTION_DRAW = 1870
READY_AFTER_FALL = 3.08

-- Where he comes up, in turn: his first dive to the first, each after to the next (seen: first; second after the
-- ultimate and after a regular dive; third after the ultimate that followed a regular dive.) { head, tail, knock }.
EMERGE = {
    { head = { -14.59, -13.00, 1.570 }, tail = { 14.60, -13.00, 1.571 }, knock = ACTION_KNOCK_NORTH },
    { head = { 14.60, -13.00, -1.570 }, tail = { -14.42, -13.00, -1.571 }, knock = ACTION_KNOCK_NORTH },
    { head = { -14.57, 13.00, 1.570 }, tail = { 14.61, 13.00, 1.571 }, knock = ACTION_KNOCK_SOUTH },
}
-- Where he is for the ultimate (all five.)
ULTIMATE_HEAD = { 14.00, 0.00, -1.571 }
ULTIMATE_TAIL = { 14.61, 13.00, 1.571 }

-- The first dive, from his going under (54 `[0]`): hidden and put at the west spot 4.65 s on (4.63 to 4.68), up 7.17
-- (7.14 to 7.22), 1860 0.09 s after (seven pulls.)
FIRST_DIVE_UNDER = 4.65
FIRST_DIVE_UP = 7.17
EMERGE_ACTION_AFTER = 0.09
SHOTS_BACK_AFTER = 5.2 -- from 1860 (5.19 to 5.22)
-- His tail, from 2165: spawned unseen 0.22 s on (median of seven), Appear 142 and targetable 0.85 (0.84 to 0.89);
-- 2164 2.86 s after it appeared (median; 1.74 to 4.11.)
TAIL_SPAWNS_AFTER = 0.22
TAIL_APPEARS_AFTER = 0.85
SPELLS_BACK_AFTER = 2.86
-- A regular dive, both parts (pull 2.1c): the tail hidden 3.97 s in, the head 4.64 and both put at the next spot
-- 0.14 s after, the head up 7.32 and the tail 12.45.
DIVE_TAIL_UNDER = 3.97
DIVE_HEAD_UNDER = 4.64
DIVE_HEAD_UP = 7.32
DIVE_TAIL_UP = 12.45
DIVE_PUT_AFTER = 0.14
-- The ultimate, from the tail's going (its 54 `[0]`, nine pulls): the head untargetable 1.02 s on (a helper put where
-- one of the party stands then, its 1873 begun 0.09 s after with the head's ActionTimeline 2727), the tail hidden at
-- 3.97, the head at 5.69 and both put where `ULTIMATE_*` says 0.09 s after that, the head up with 5202 at 8.29 and his
-- 1872 0.09 s after (12.28 in the one with his dive across the barge: `spinningDive`.)
ULTIMATE_HEAD_GOES = 1.02
ULTIMATE_TAIL_UNDER = 3.97
ULTIMATE_HEAD_UNDER = 5.69
ULTIMATE_PUT_AFTER = 0.09
ULTIMATE_WAVE = 8.29
WAVE_AFTER_UP = 0.09
-- Pull 2.1c, the one ultimate whose converter had been used and its barrier gone again as he went under (used 15 s
-- before it began; 2.1e's, used 1.1 s before, held, and had no dive; Gamer Escape's "being able to activate the
-- converter doesn't mean you should ... wait until Leviathan jumps away"), and with no 1873: from the head's going
-- under (414 `[0]`), the director's 0x40000007 `[0, 1]` 0.31 s before and the helper put there 0.09 s before, base
-- 2695 (Leviathan's body) spawned unseen at (-7, -19.7) facing south 0.18 s after; Appear `[0, 0]` (no fade, no
-- timeline) and its 1869 (Spinning Dive: the sheet's line of 46 by 16) 0.76 s after it spawned and SetTargetable `[0]`
-- 0.04 s after them, the helper's 1861 there 0.76 s after 1869 (1669 and 877 and a knockback of 10 yalms), 2695 let go
-- (417 with no one) 3.80 s after it spawned and both parts put where `ULTIMATE_*` says 0.13 s after that; his 414 `[1]`
-- and 1872 3.96 s later than without it.
DIVE_AT = { -7.0, -19.7, 0.0 }
DIVE_COMMAND = 0x40000007
DIVE_COMMAND_BEFORE = 0.31
DIVE_COMES = 0.18
DIVE_ACTION = 1869
DIVE_HIT = 1861
DIVE_HIT_AFTER = 0.76
DIVE_UNTARGETABLE_AFTER = 0.04
DIVE_GONE = 3.80
DIVE_PUT_AFTER_GONE = 0.13
DIVE_DELAYS_WAVE = 3.96
-- From 1872: music 204 and weather 24 at 10.03, talk 5203 0.04 s after, the head up at its next spot at 12.70 (put
-- there 2.54 s before; 1860 12.79 to 12.80 after 1872 in six pulls), the tail 5.11 s after him.
AFTER_WAVE_MUSIC = 10.03
AFTER_WAVE_TALK = 10.07
AFTER_WAVE_UP = 12.70
WARP_BEFORE_UP = 2.54
TAIL_UP_AFTER_HEAD = 5.11
-- The ultimate takes the place of what would come next after his last special, once the converter can be used: 4.2
-- to 4.3 s after 1876 (three times), 4.2 and 6.0 after 1867, 8.31 after 1858 (twice); 1.1 to 5.2 s after it could be
-- used (six pulls.) After 1855 it wasn't seen: when 1858 would have come. Ready while he was under (2.1c), 14.2 s
-- after he came up.
ULTIMATE_SLOT = { [ACTION_TARGET_CALL] = 4.25, [ACTION_SLAM_CALL] = 5.1, [ACTION_TWO_CALL] = 8.31,
                  [ACTION_ROUND] = 7.2 }
ULTIMATE_LEAST_WAIT = 1.0
ULTIMATE_AFTER_UP = 14.2
-- Pull 2.1c: the Gyre Spumes still up 35.7 s after they came, 1867 (4.1 s after 1876, where 1855 would have come),
-- and he went under 5.22 s after it.
REGULAR_DIVE_AFTER_GYRE = 35.7
REGULAR_DIVE_AFTER_SLAM = 5.22
SLAM_AFTER_SPECIAL = 4.1

-- The head's specials, { seconds after the last, action }. Up from his first dive: 1876 at 16.0 s (six of seven;
-- 25.9 in 1.1), then by turns 1876, 1855 4.1 s on, 1858 7.2 after that, 1876 13.4 after that (and from time to time
-- 1876 13.3 after 1855 with no 1858), 1876 8.2 s after 1858 once the Gyre Spumes are out (the third number: five
-- times of eight); up after the ultimate: 1867 at 16.1 s (three of five; 1855 at 18.3 to 20.4 in two) and every 8.2 s
-- after.
ROTATION = {
    before = { first = { { 16.0, ACTION_TARGET_CALL }, { 4.1, ACTION_ROUND }, { 13.3, ACTION_TARGET_CALL } },
               loop = { { 4.1, ACTION_ROUND }, { 7.2, ACTION_TWO_CALL }, { 13.4, ACTION_TARGET_CALL, 8.2 } } },
    after = { first = { { 16.1, ACTION_SLAM_CALL }, { 12.0, ACTION_ROUND } },
              loop = { { 8.2, ACTION_TARGET_CALL }, { 8.2, ACTION_TWO_CALL }, { 8.2, ACTION_SLAM_CALL },
                       { 8.2, ACTION_ROUND } } },
    -- (Three of six began with 1855 at 18.3 to 20.4 s after his 1860 instead: `firstAfterUltimate`.)
    after_round = { first = { { 19.4, ACTION_ROUND } },
                    loop = { { 8.2, ACTION_TARGET_CALL }, { 8.2, ACTION_TWO_CALL }, { 8.2, ACTION_SLAM_CALL },
                             { 8.2, ACTION_ROUND } } },
}

-- His auto-attacks (1853 on whom he fights, every 5.08 s on his timeline's clock: `auto_attack`) fall round his
-- specials as retail's did (107 in seven pulls): the last before each 3.1 s ahead of it (3.07 to 3.15), those before
-- it 5.08 apart, none sooner than 3.2 s after the special before (3.20 to 3.21 after 1867, 4.1 after 1855, 5.1 after
-- 1858 and 1876); with no room for one (1876 to 1855, 4.1 s) the special comes in its place, as 1867 did 5.08 s after
-- his last swing coming up from the ultimate (three of three.) His timeline's clock has the rest: his first 2.1 s
-- after the pull (2.09 to 2.13), 2.54 after 2165, 3.21 after 1867 (three of three) and 11.0 after 1860 (11.01 to
-- 11.06.) None while he's under. His tail's first after it comes back up: 6.13 s after (6.09 and 6.17.)
AUTO_EVERY = 5.08
AUTO_BEFORE_SPECIAL = 3.1
AUTO_AFTER_SPECIAL = 3.2
NO_AUTO = 1000.0
TAIL_FIRST_AUTO = 6.13

-- When his next auto-attack comes, his next special `gap` seconds from now (`AUTO_*`.)
function autosBefore(director, gap)
    local at = gap - AUTO_BEFORE_SPECIAL
    if at < AUTO_AFTER_SPECIAL then
        director:auto_attack_in(head, gap + AUTO_AFTER_SPECIAL)
        return
    end
    while at - AUTO_EVERY >= AUTO_AFTER_SPECIAL do
        at = at - AUTO_EVERY
    end
    director:auto_attack_in(head, at)
end

-- What he begins with after the ultimate: "slam" (2.1a, d, e) or "round" (0.1b, 1.1, 2.1c); nothing seen says why.
function firstAfterUltimate()
    return math.random(2) == 1 and "slam" or "round"
end
-- Where 1868 comes from: (0, -19) facing north with the head on the west, (0, 19) facing south on the east (three
-- of three.)
SLAM_WEST = { 0.0, -19.0, 0.0 }
SLAM_EAST = { 0.0, 19.0, 3.141 }

-- The adds, by the head's health. The wavespine Sahagin (name 2553, Appear 142 0.8 s after; each yelled one of
-- NpcYell 2104 to 2106 as it came half the time, 14 of 28 in fourteen waves, the wavetooth every time, four of four):
-- two at 80 % and two at 72 % (73.x % in 0.1a, a known problem); the Gyre Spumes at 60 %, 0.35 s after 5201 (median
-- of seven, 0.09 to 0.44). The wavetooth Sahagin (2552, the same lines) as he first uses 1855 after the ultimate
-- (`WAVETOOTH_AT`.)
LINES = { 2104, 2105, 2106 }
YELLS = { [WAVESPINE] = 0.5, [WAVETOOTH] = 1.0 }
APPEAR_AFTER = 0.8
WAVES = {
    { under = 80, layout = WAVESPINE, at = { { -7.0, -18.0, 0.0 }, { 7.0, -18.0, 0.0 } } },
    { under = 72, layout = WAVESPINE, at = { { 14.0, 0.0, -1.571 }, { 7.0, 18.0, 3.141 } } },
}
WAVETOOTH_AT = { layout = WAVETOOTH, at = { { -7.0, 18.0, 3.141 } } }
GYRE_UNDER = 60
GYRE_AFTER_TALK = 0.35
GYRE_AT = { { -8.0, -13.0, 0.551 }, { -8.0, 13.0, 2.591 }, { 8.0, 13.0, -2.616 }, { 8.0, -13.0, -0.547 } }
-- Never seen (no pull lasted 45 s after the ultimate): the Gyre Spumes again a minute after he came up, the guide's
-- "this continues as they repeat until he dies".
GYRE_AGAIN_AFTER = 60.0

-- The converter's power: 100 at the start and after a wipe; each 1870 takes 7, first 5.0 to 6.5 s after a spume
-- came and every 5.1 to 7.0 s after (median 6.0; 28 spumes, 88 draws: `DRAW_*`; the Console Games Wiki's "8 points
-- every 4 seconds" isn't what retail did); 3 back every 3 s from 2.9 s after the first draw, up to 100, not while the
-- barrier is up; all of it at once when the converter is used.
POWER_FULL = 100
POWER_DRAW = 7
DRAW_FIRST = { 4.9, 6.8 }
DRAW_EVERY = { 5.1, 7.0 }
POWER_BACK = 3
POWER_BACK_EVERY = 3.0
POWER_BACK_FIRST = 2.9
POWER_NEEDED = 30
-- The gauge (413 on 2003496): shown with the first draw, low below 30, back at 30.
GAUGE_SHOWN = { 4, 2 }
GAUGE_LOW = { 16, 8 }
GAUGE_OK = { 4, 512 }
-- The barrier (413 on 2003497): up as the converter is used, down 15.0 s later (five times.)
BARRIER_UP = { 4, 8 }
BARRIER_DOWN = { 1, 2 }
BARRIER_FOR = 15.0
-- 1872 under the barrier: 1060, 1390 and 600 (medians) of 10320 in the three pulls that had it.
WAVE_UNDER_BARRIER = 0.1
LOG_CONVERTER_READY = 2247
EVENT_ACTION_CONVERTER = 15 -- retail's bar, 1.96 s
CONVERTER = { x = -0.07, z = 18.83 }

-- A bot uses the converter when no player has: sent there as it can be used, and on it as the ultimate begins
-- (`BOT_USES_AFTER`) once there's power enough, by `BOT_LAST_CHANCE` at the latest (its bar done before 1872.)
CONVERTER_SPOT = { 0.0, 16.6 }
BOT_USES_AFTER = 1.0
BOT_LAST_CHANCE = 5.5

-- Puddles. A wavespine Sahagin's Hydro Shot (1864) leaves one where it lands: event object 2003504 (the director's,
-- SpawnObject flags 5, its args 0x00500003 counting up by 0x10000 with each puddle of a pull), 4.06 to 4.24 s after
-- the cast began, there 32.9 s (twelve in 2.1); whoever steps in it gets Dropsy (the Console Games Wiki's "anyone who
-- touches the puddle gets Dropsy"; nobody did in the three runs, so which of the Status sheet's three Dropsies (272,
-- 283, 289), for how long and how much it takes are guesses: 272, the one Esuna takes, 15 s, 150 every 3 s.) A
-- wavetooth Sahagin's Dreadstorm (1865, never seen) leaves one that gives Hysteria (296) for 10 s, again each time
-- someone steps back in (Gamer Escape's); its own object isn't known, so 2003504's stands in for it. The bots keep out
-- of both (`hazard`); the sheet's circles, 5 and 6 yalms.
ACTION_HYDRO_SHOT = 1864
ACTION_DREADSTORM = 1865
EOBJ_PUDDLE = 2003504
PUDDLE_ARGS = 0x00500003
PUDDLE_ARGS_NEXT = 0x10000
PUDDLE_FLAGS = 5
PUDDLE_AFTER = 4.2
PUDDLE_FOR = 32.9
PUDDLES = {
    [ACTION_HYDRO_SHOT] = { radius = 5.0, status = 272, param = 0, seconds = 15.0, tick = 150 },
    [ACTION_DREADSTORM] = { radius = 6.0, status = 296, param = 0, seconds = 10.0 },
}
HAZARD_PUDDLE = 30000

-- The closing scene.
CUTSCENE_END = 525
CUTSCENE_END_PARAMS = { 1, 18, 0, 0 }

DUNGEON = Dungeon.new()
D = DUNGEON

-- "wait" (before the pull), "fight", "gone" (after a wipe, till he's back), "over".
part = "wait"

-- The party is whoever is on the barge.
D.in_the_party = function(actor)
    return actor.x * actor.x + actor.z * actor.z <= 30.0 * 30.0
end

function talk(director, text)
    director:battle_talk(head or HEAD, NAME_HEAD, text, 0, 3000)
end

function reset()
    part = "wait"
    -- "first" (before his first dive), "before" (up to the ultimate), "after".
    stage = "first"
    up = true
    up_at = 0
    spot = 0
    turn = 0 -- the rotation's: a new one drops the old's steps
    last_special, last_special_at = nil, -100
    waves = {}
    wavetooth = false
    gyre = nil
    gyres = {}
    gyre_round = 0
    power = POWER_FULL
    gauge = nil
    barrier = false
    shielded = false
    ready = false
    used = false
    diving = false
    committed = false
    ultimate_at = nil
    using = nil
    bot = nil
    adds = {}
    puddles = {}
    puddle_count = 0
end

function bringAll(director)
    reset()
    head = director:spawn_bnpc(HEAD) or HEAD
    tail = nil
    director:set_notice(HEAD, false)
    helpers = {}
    for i = 1, HELPER_COUNT do
        helpers[i] = director:spawn_bnpc(HELPER) or HELPER
        director:hold_bnpc(helpers[i])
    end
    knockers = {}
    for i = 1, KNOCKER_COUNT do
        knockers[i] = director:spawn_bnpc(KNOCKER) or KNOCKER
        director:hold_bnpc(knockers[i])
    end
    converter_actor = director:spawn_bnpc(CONVERTER_ACTOR) or CONVERTER_ACTOR
    director:hold_bnpc(converter_actor)
    director:set_data(0, power)
end

-- ---- The pull and the specials ----

-- The pull: the head has someone, or someone of the party is within 15 yalms of him (retail's 5200 came 2.1 s
-- before his first auto-attack, with the nearest of the party 11 to 17 yalms off in six pulls of seven.)
PULL_RANGE = 15.0
function pulled(health)
    local him = D.info[HEAD]
    if him == nil then
        return false
    end
    if him.target_id ~= nil then
        return true
    end
    return D:anyone(function(member) return Dungeon.within(member, him, PULL_RANGE) end)
end

function pull(director)
    part = "fight"
    talk(director, TALK_PULL)
    director:set_notice(HEAD, true)
end

-- The head's specials from now, by the rotation of this `stage`.
function rotate(director, which)
    turn = turn + 1
    local mine = turn
    local rows = ROTATION[which]
    local steps = {}
    for _, row in ipairs(rows.first) do
        steps[#steps + 1] = row
    end
    local function step(d, n)
        if mine ~= turn or part ~= "fight" then
            return
        end
        local row = steps[n] or rows.loop[(n - #steps - 1) % #rows.loop + 1]
        local wait = row[1]
        if row[3] ~= nil and gyre_round > 0 then
            wait = row[3]
        end
        -- (From the special just used, as it's used; the first's are his timeline's, from his coming up.)
        if n > 1 then
            -- (After 1867 his timeline's own 3.21 s: `auto_attack.after`.)
            D:after(HELPER_PUT_BEFORE, function(d3)
                if mine == turn and part == "fight" and up and last_special ~= ACTION_SLAM_CALL then
                    autosBefore(d3, wait)
                end
            end)
        end
        D:after(wait, function(d2)
            if mine ~= turn or part ~= "fight" or not up then
                return
            end
            -- (Nobody standing: nothing to use it on.)
            if someone() ~= nil then
                special(d2, row[2])
            end
            if ready and ultimate_at == nil then
                ultimateWhenItMay(d2)
                if ultimate_at ~= nil then
                    return
                end
            end
            step(d2, n + 1)
        end)
    end
    step(director, 1)
end

function stopRotating()
    turn = turn + 1
end

-- One of the party who's standing (not `but`.)
function someone(but)
    local standing = {}
    for _, member in ipairs(D.party) do
        if (member.hp == nil or member.hp > 0) and member.id ~= but then
            standing[#standing + 1] = member
        end
    end
    if #standing == 0 then
        return nil
    end
    return standing[math.random(#standing)]
end

-- The party's two healers (Conjurer, White Mage, Scholar, Astrologian, Sage), any two of the party where there aren't
-- (or the details don't say: duty-sim's.)
HEALERS = { [6] = true, [24] = true, [28] = true, [33] = true, [40] = true }
function theHealers()
    local found = {}
    for _, member in ipairs(D.party) do
        if (member.hp == nil or member.hp > 0) and HEALERS[member.class_job or 0] then
            found[#found + 1] = member
        end
    end
    while #found < 2 do
        local but = found[1] and found[1].id
        local other = someone(but)
        if other == nil or (found[1] and other.id == found[1].id) then
            break
        end
        found[#found + 1] = other
    end
    return found[1], found[2]
end

function memberById(id)
    for _, member in ipairs(D.party) do
        if member.id == id then
            return member
        end
    end
    return nil
end

-- One of the helpers (`HELPER_FIRST`, `HELPER_SECOND`) put at (x, z), facing `facing` (0 unless given.)
function helperPut(director, which, x, z, facing)
    local helper = helpers and helpers[which]
    if helper ~= nil then
        director:warp_bnpc(helper, x, FLOOR, z, facing or 0.0)
    end
    return helper
end

-- His special `action`: the helpers put on their spots now, and it with their parts `HELPER_PUT_BEFORE` later.
function special(director, action)
    last_special, last_special_at = action, (D.now or 0) + HELPER_PUT_BEFORE
    -- (The barge's 410 `[5]` as the helper's put, 0.09 s before his 1867.)
    if action == ACTION_SLAM_CALL then
        director:eobj_control(EOBJ_BARGE, CONTROL_BARGE, { 5 })
    end
    local uses = {}
    if action == ACTION_TARGET_CALL then
        local him = D.info and D.info[HEAD]
        local target = him and him.target_id
        local member = target and memberById(target) or someone()
        if member ~= nil then
            uses[#uses + 1] = { helperPut(director, HELPER_FIRST, member.x, member.z), ACTION_TARGET, member.id }
        end
    elseif action == ACTION_TWO_CALL then
        local first, second = theHealers()
        for i, member in ipairs({ first, second }) do
            local which = i == 1 and HELPER_FIRST or HELPER_SECOND
            uses[#uses + 1] = { helperPut(director, which, member.x, member.z), ACTION_TWO, member.id }
        end
    elseif action == ACTION_SLAM_CALL then
        local at = headX() < 0 and SLAM_WEST or SLAM_EAST
        uses[#uses + 1] = { helperPut(director, HELPER_SECOND, at[1], at[2], at[3]), ACTION_SLAM }
    end
    D:after(HELPER_PUT_BEFORE, function(d)
        if part ~= "fight" or not up then
            return
        end
        d:actor_use_action(head, action)
        for _, use in ipairs(uses) do
            if use[1] ~= nil then
                d:actor_use_action(use[1], use[2], use[3])
            end
        end
        if action == ACTION_ROUND and stage == "after" and not wavetooth then
            wavetooth = true
            bringAdds(d, WAVETOOTH_AT)
        end
    end)
end

function headX()
    local him = D.info and D.info[HEAD]
    if him ~= nil and him.x ~= nil then
        return him.x
    end
    return spot > 0 and EMERGE[spot].head[1] or 0.0
end

-- ---- Dives ----

-- He comes up at the next spot (`EMERGE`): shown, targetable, the barge rocked, 1860, the knockers' 2.18 s after.
function emerge(director, with_tail_after)
    up = true
    up_at = D.now or 0
    local here = EMERGE[spot]
    director:bnpc_control(head, CONTROL_SHOWN, { 1 })
    director:set_targetable(head, true)
    director:eobj_control(EOBJ_BARGE, CONTROL_BARGE, { 3 })
    -- (1860 puts his next auto-attack off: his timeline's `auto_attack`.)
    D:after(EMERGE_ACTION_AFTER, function(d)
        if part == "fight" then
            d:actor_use_action(head, ACTION_EMERGE)
        end
    end)
    local knocker = knockers[KNOCKER_COUNT]
    D:after(KNOCK_AFTER, function(d)
        if part == "fight" and knocker ~= nil then
            d:actor_use_action(knocker, here.knock)
        end
    end)
    if with_tail_after ~= nil and tail ~= nil then
        D:after(with_tail_after, function(d)
            if part ~= "fight" then
                return
            end
            d:bnpc_control(tail, CONTROL_SHOWN, { 1 })
            d:set_targetable(tail, true)
            d:auto_attack_in(tail, TAIL_FIRST_AUTO)
            D:after(0.09, function(d2)
                if part == "fight" then
                    d2:play_action_timeline(TAIL, TIMELINE_TAIL_BACK)
                end
            end)
        end)
    end
end

function nextSpot()
    spot = spot % #EMERGE + 1
    return EMERGE[spot]
end

-- Where 1860 lands as he comes up: a line of 30 by 10 from him the way he faces, along that end of the barge (the
-- sheet's; in the three captures it hit whoever was within 5.3 yalms of his line, as far as 24.4 along it, and no one
-- 6.5 or more off it: 17 hits in 14 uses, none at all in six of them, for retail's parties had left that end.) The
-- party's bots stood in it both times in Bob's run of 2026-12-12 (seven and eight hit, 764 to 2080 each), so from his
-- being put there (2.5 s before he's up) till it has landed it's ground for them to be out of (`director:hazard`,
-- circles: five of 7 yalms along the line cover it.)
SLAM_HAZARD = 18600
SLAM_HAZARD_COUNT = 5
SLAM_HAZARD_STEP = 6.5
SLAM_HAZARD_RADIUS = 7.0
SLAM_HAZARD_FOR = 2.54 + 0.09 + 0.3 -- put to up, to 1860, and a moment

-- Both put at the next spot while under.
function putAtNextSpot(director)
    local here = nextSpot()
    director:warp_bnpc(head, here.head[1], FLOOR, here.head[2], here.head[3])
    if tail ~= nil then
        director:warp_bnpc(tail, here.tail[1], FLOOR, here.tail[2], here.tail[3])
    end
    local x, z, facing = here.head[1], here.head[2], here.head[3]
    for i = 1, SLAM_HAZARD_COUNT do
        local along = (i - 0.5) * SLAM_HAZARD_STEP
        director:hazard(SLAM_HAZARD + i, x + math.sin(facing) * along, FLOOR, z + math.cos(facing) * along,
            SLAM_HAZARD_RADIUS, SLAM_HAZARD_FOR)
    end
end

function firstDive(director)
    stage = "before"
    up = false
    diving = true
    director:set_targetable(head, false)
    director:auto_attack_in(head, NO_AUTO)
    D:after(0.09, function(d) d:play_action_timeline(HEAD, TIMELINE_DIVE_HEAD) end)
    D:after(FIRST_DIVE_UNDER, function(d)
        if part ~= "fight" then
            return
        end
        d:bnpc_control(head, CONTROL_SHOWN, { 0 })
        putAtNextSpot(d)
    end)
    D:after(FIRST_DIVE_UP, function(d)
        if part ~= "fight" then
            return
        end
        diving = false
        emerge(d)
        rotate(d, "before")
        D:after(EMERGE_ACTION_AFTER + SHOTS_BACK_AFTER, function(d2)
            if part == "fight" then
                d2:actor_use_action(head, ACTION_SHOTS_BACK)
            end
        end)
        D:after(EMERGE_ACTION_AFTER + SHOTS_BACK_AFTER + TAIL_SPAWNS_AFTER, bringTail)
    end)
end

-- His tail out of the water on the far side: spawned unseen, it appears (Appear 142 and targetable together) and
-- turns spells back (2164), which puts its first auto-attack off 2.63 s (its timeline's `auto_attack`.)
function bringTail(director)
    if part ~= "fight" or tail ~= nil then
        return
    end
    local at = EMERGE[spot].tail
    tail = director:spawn_bnpc(TAIL, at[1], FLOOR, at[2], at[3]) or TAIL
    director:share_health(head, tail)
    director:set_targetable(tail, false, true)
    director:appear_bnpc(tail, APPEAR, TAIL_APPEARS_AFTER - TAIL_SPAWNS_AFTER)
    D:after(TAIL_APPEARS_AFTER - TAIL_SPAWNS_AFTER + SPELLS_BACK_AFTER, function(d)
        if part == "fight" then
            d:actor_use_action(tail, ACTION_SPELLS_BACK)
        end
    end)
end

-- Both parts under and up at the next spot (the Gyre Spumes outlasting `REGULAR_DIVE_AFTER_GYRE`.)
function regularDive(director)
    committed = false
    if diving or not up then
        return
    end
    stopRotating()
    up = false
    diving = true
    director:set_targetable(head, false)
    director:auto_attack_in(head, NO_AUTO)
    if tail ~= nil then
        director:set_targetable(tail, false)
        director:auto_attack_in(tail, NO_AUTO)
    end
    D:after(0.09, function(d)
        d:play_action_timeline(HEAD, TIMELINE_DIVE_HEAD)
        d:play_action_timeline(TAIL, TIMELINE_DIVE_TAIL)
    end)
    D:after(DIVE_TAIL_UNDER, function(d)
        if part == "fight" and tail ~= nil then
            d:bnpc_control(tail, CONTROL_SHOWN, { 0 })
        end
    end)
    D:after(DIVE_HEAD_UNDER, function(d)
        if part == "fight" then
            d:bnpc_control(head, CONTROL_SHOWN, { 0 })
        end
    end)
    D:after(DIVE_HEAD_UNDER + DIVE_PUT_AFTER, function(d)
        if part == "fight" then
            putAtNextSpot(d)
        end
    end)
    D:after(DIVE_HEAD_UP, function(d)
        if part ~= "fight" then
            return
        end
        diving = false
        emerge(d, DIVE_TAIL_UP - DIVE_HEAD_UP)
        rotate(d, stage == "after" and "after" or stage)
        -- (Ready while he was under: the ultimate when it may come.)
        if ready and not ultimate_at then
            ultimateWhenItMay(d)
        end
    end)
end

-- 1867 (no sooner than 4.1 s after his last special), and under 5.22 s after it.
function slamThenDive(director)
    if diving or not up or ultimate_at ~= nil or ready or part ~= "fight" then
        return
    end
    stopRotating()
    -- (No auto-attack from here to his dive: 1867 4.1 s after his last special, under 5.22 s after it.)
    director:auto_attack_in(head, NO_AUTO)
    local wait = math.max(0, last_special_at + SLAM_AFTER_SPECIAL - HELPER_PUT_BEFORE - (D.now or 0))
    D:after(wait, function(d)
        if part ~= "fight" or not up or diving then
            return
        end
        -- (Under he goes, whatever: the converter ready now waits for him to come up again, as in 2.1c.)
        committed = true
        special(d, ACTION_SLAM_CALL)
        D:after(HELPER_PUT_BEFORE + REGULAR_DIVE_AFTER_SLAM, function(d2)
            if part == "fight" then
                regularDive(d2)
            end
        end)
    end)
end

-- ---- The converter ----

function setPower(director, value)
    value = math.max(0, math.min(POWER_FULL, value))
    if value == power then
        return
    end
    local was = power
    power = value
    director:set_data(0, power)
    if gauge ~= nil then
        if was >= POWER_NEEDED and power < POWER_NEEDED then
            gaugeShows(director, GAUGE_LOW)
        elseif was < POWER_NEEDED and power >= POWER_NEEDED then
            gaugeShows(director, GAUGE_OK)
        end
    end
end

function gaugeShows(director, state)
    gauge = state
    director:eobj_control(EOBJ_GAUGE, CONTROL_STATE, state)
end

function bringGyres(director)
    gyre_round = gyre_round + 1
    local round = gyre_round
    talk(director, TALK_GYRE)
    ready = false
    used = false
    D:after(GYRE_AFTER_TALK, function(d)
        if part ~= "fight" then
            return
        end
        gyres = {}
        for i, at in ipairs(GYRE_AT) do
            -- (Seen and targetable as they spawn: retail sent no Appear for them, 28 of 28.)
            local id = d:spawn_bnpc(GYRE_SPUME, at[1], FLOOR, at[2], at[3]) or GYRE_SPUME
            gyres[i] = id
            d:focus_bnpc(id)
            drawLater(d, id, round, between(DRAW_FIRST))
        end
        gyre = { left = #GYRE_AT, at = D.now or 0, fallen = {} }
        D:after(REGULAR_DIVE_AFTER_GYRE, function(d2)
            if part == "fight" and gyre_round == round and gyre ~= nil and gyre.left > 0 then
                slamThenDive(d2)
            end
        end)
    end)
end

-- A time from `range` ({ least, most }), at random.
function between(range)
    return range[1] + math.random() * (range[2] - range[1])
end

-- (The server's details have every living NPC by its actor ID.)
function alive(id)
    local it = D.info and D.info["actor" .. id]
    return it ~= nil and (it.hp == nil or it.hp > 0)
end

-- One spume's draws on the converter while it stands.
function drawLater(director, id, round, seconds)
    D:after(seconds, function(d)
        if part ~= "fight" or gyre_round ~= round or gyre == nil or not alive(id) then
            return
        end
        d:actor_use_action(id, ACTION_DRAW, converter_actor)
        if gauge == nil then
            gaugeShows(d, GAUGE_SHOWN)
            powerBackLater(d, POWER_BACK_FIRST)
        end
        setPower(d, power - POWER_DRAW)
        drawLater(d, id, round, between(DRAW_EVERY))
    end)
end

function powerBackLater(director, seconds)
    D:after(seconds, function(d)
        if part ~= "fight" then
            return
        end
        if not barrier then
            setPower(d, power + POWER_BACK)
        end
        powerBackLater(d, POWER_BACK_EVERY)
    end)
end

-- One fell (its Splash, 1871, is its own: its timeline's `dying_action`.)
function gyreFell(director)
    if gyre == nil then
        return
    end
    gyre.left = gyre.left - 1
    if gyre.left > 0 then
        return
    end
    gyre = nil
    local round = gyre_round
    D:after(READY_AFTER_FALL, function(d)
        if part == "fight" and gyre_round == round and not ready and not used then
            converterReady(d)
        end
    end)
end

function converterReady(director)
    ready = true
    used = false
    director:eobj_control(EOBJ_CONVERTER, CONTROL_TARGETABLE, { 1 })
    director:log_message(LOG_CONVERTER_READY, {})
    sendBot(director)
    if up and not diving and ultimate_at == nil then
        ultimateWhenItMay(director)
    end
end

-- Someone used it (`onEventActionCast`): the barrier up for 15 s, and holding off 1872 if there was power enough.
function useConverter(director)
    if not ready or used then
        return
    end
    used = true
    using = nil
    local enough = power >= POWER_NEEDED
    director:eobj_control(EOBJ_CONVERTER, CONTROL_TARGETABLE, { 0 })
    gaugeShows(director, GAUGE_LOW)
    director:eobj_control(EOBJ_BARRIER, CONTROL_STATE, BARRIER_UP)
    power = 0
    director:set_data(0, power)
    barrier = true
    shielded = enough
    if enough then
        director:scale_action(ACTION_TIDAL_WAVE, WAVE_UNDER_BARRIER)
    end
    if bot ~= nil then
        director:member_position(bot)
        bot = nil
    end
    D:after(BARRIER_FOR, function(d)
        if part ~= "fight" then
            return
        end
        barrier = false
        shielded = false
        d:scale_action(ACTION_TIDAL_WAVE)
        d:eobj_control(EOBJ_BARRIER, CONTROL_STATE, BARRIER_DOWN)
    end)
end

-- The bot that uses the converter if no player does: whoever of the party's bots is nearest it and isn't what
-- either part is after, sent there now.
function sendBot(director)
    local targets = {}
    for _, layout in ipairs({ HEAD, TAIL }) do
        local it = D.info and D.info[layout]
        if it ~= nil and it.target_id ~= nil then
            targets[it.target_id] = true
        end
    end
    local best, least
    for _, member in ipairs(D.party) do
        if not member.player and (member.hp == nil or member.hp > 0) and not targets[member.id] then
            local away = (member.x - CONVERTER.x) ^ 2 + (member.z - CONVERTER.z) ^ 2
            if least == nil or away < least then
                best, least = member, away
            end
        end
    end
    if best == nil then
        return
    end
    bot = best.id
    director:member_position(bot, CONVERTER_SPOT[1], CONVERTER_SPOT[2], 60.0)
end

-- The ultimate begins: the bot uses the converter from 1.0 s in, once the power is 30, and at 5.5 s whatever it is.
function botUses(director, since)
    if bot == nil or used or using ~= nil or part ~= "fight" then
        return
    end
    if power >= POWER_NEEDED or since >= BOT_LAST_CHANCE then
        using = bot
        director:event_action(EVENT_ACTION_CONVERTER, bot, EOBJ_CONVERTER)
        return
    end
    D:after(0.5, function(d) botUses(d, since + 0.5) end)
end

-- ---- The ultimate ----

-- At the slot after his last special (`ULTIMATE_SLOT`), if it's far enough off; if not, after the next.
function ultimateWhenItMay(director)
    if ultimate_at ~= nil or part ~= "fight" or diving or not up or committed then
        return
    end
    local now = D.now or 0
    local at
    if last_special_at < up_at then
        at = up_at + ULTIMATE_AFTER_UP
    else
        at = last_special_at + (ULTIMATE_SLOT[last_special] or 4.25)
    end
    if at < now + ULTIMATE_LEAST_WAIT then
        return -- (the rotation goes on: from its next special)
    end
    ultimate_at = at
    stopRotating()
    D:after(at - now, ultimate)
end

function ultimate(director)
    if part ~= "fight" or diving or not up then
        ultimate_at = nil
        return
    end
    up = false
    diving = true
    stopRotating()
    -- (His dive across the barge first when the converter was used and its barrier is down again as it begins.)
    local dives = used and not barrier
    director:auto_attack_in(head, NO_AUTO)
    if tail ~= nil then
        director:set_targetable(tail, false)
        director:auto_attack_in(tail, NO_AUTO)
    end
    D:after(0.09, function(d) d:play_action_timeline(TAIL, TIMELINE_DIVE_TAIL) end)
    D:after(BOT_USES_AFTER, function(d) botUses(d, BOT_USES_AFTER) end)
    D:after(ULTIMATE_HEAD_GOES, function(d)
        if part ~= "fight" then
            return
        end
        d:set_targetable(head, false)
        local heavy_at = (not dives) and heavyPut(d) or nil
        D:after(0.09, function(d2)
            if part ~= "fight" then
                return
            end
            d2:play_action_timeline(HEAD, TIMELINE_ULTIMATE_HEAD)
            heavy(d2, heavy_at)
        end)
    end)
    D:after(ULTIMATE_TAIL_UNDER, function(d)
        if part == "fight" and tail ~= nil then
            d:bnpc_control(tail, CONTROL_SHOWN, { 0 })
        end
    end)
    D:after(ULTIMATE_HEAD_UNDER, function(d)
        if part == "fight" then
            d:bnpc_control(head, CONTROL_SHOWN, { 0 })
        end
    end)
    if dives then
        D:after(ULTIMATE_HEAD_UNDER - DIVE_COMMAND_BEFORE, function(d)
            if part == "fight" then
                d:command(DIVE_COMMAND, { 0, 1 })
            end
        end)
        D:after(ULTIMATE_HEAD_UNDER - HELPER_PUT_BEFORE, function(d)
            if part == "fight" then
                helperPut(d, HELPER_SECOND, DIVE_AT[1], DIVE_AT[2], DIVE_AT[3])
            end
        end)
        D:after(ULTIMATE_HEAD_UNDER + DIVE_COMES, spinningDive)
        D:after(ULTIMATE_HEAD_UNDER + DIVE_COMES + DIVE_GONE + DIVE_PUT_AFTER_GONE, putForTheWave)
        D:after(ULTIMATE_WAVE + DIVE_DELAYS_WAVE, tidalWave)
    else
        D:after(ULTIMATE_HEAD_UNDER + ULTIMATE_PUT_AFTER, putForTheWave)
        D:after(ULTIMATE_WAVE, tidalWave)
    end
end

-- Both parts where they are for 1872 (`ULTIMATE_*`.)
function putForTheWave(director)
    if part ~= "fight" then
        return
    end
    director:warp_bnpc(head, ULTIMATE_HEAD[1], FLOOR, ULTIMATE_HEAD[2], ULTIMATE_HEAD[3])
    if tail ~= nil then
        director:warp_bnpc(tail, ULTIMATE_TAIL[1], FLOOR, ULTIMATE_TAIL[2], ULTIMATE_TAIL[3])
    end
end

-- Leviathan's dive across the barge (`DIVE_*`): his body out of the water, its line, a helper's hit along it.
function spinningDive(director)
    if part ~= "fight" then
        return
    end
    local dive = director:spawn_bnpc(DIVE, DIVE_AT[1], FLOOR, DIVE_AT[2], DIVE_AT[3]) or DIVE
    director:hold_bnpc(dive)
    director:set_targetable(dive, false, true)
    -- (The bots out of its line: the west half of the barge, 46 yalms south from it and 8 either side.)
    director:hazard(DIVE_ACTION, DIVE_AT[1], FLOOR, 0.0, 12.0, DIVE_HIT_AFTER * 2 + 0.3)
    director:appear_bnpc(dive, 0, DIVE_HIT_AFTER, false, false)
    D:after(DIVE_HIT_AFTER, function(d)
        if part == "fight" then
            d:actor_use_action(dive, DIVE_ACTION)
        end
    end)
    D:after(DIVE_HIT_AFTER + DIVE_UNTARGETABLE_AFTER, function(d)
        if part == "fight" then
            d:set_targetable(dive, false)
        end
    end)
    D:after(DIVE_HIT_AFTER * 2, function(d)
        local helper = helpers and helpers[HELPER_SECOND]
        if part == "fight" and helper ~= nil then
            d:actor_use_action(helper, DIVE_HIT)
        end
    end)
    D:after(DIVE_GONE, function(d)
        d:bnpc_control(dive, CONTROL_OWNER, { Dungeon.NO_ONE })
        d:despawn_bnpc(dive)
    end)
end

-- A helper put where one of the party stands for 1873 (as he goes); where, or nil.
function heavyPut(director)
    local whom = someone()
    if whom == nil then
        return nil
    end
    helperPut(director, HELPER_SECOND, whom.x, whom.z, HEAVY_FACING)
    return { x = whom.x, z = whom.z }
end

-- Its 1873 (0.09 s after it was put, with his 2727); the bots keep out of it.
function heavy(director, at)
    local helper = helpers and helpers[HELPER_SECOND]
    if at == nil or helper == nil then
        return
    end
    director:actor_use_action(helper, ACTION_HEAVY)
    director:hazard(HEAVY_HAZARD, at.x, FLOOR, at.z, HEAVY_RADIUS, HEAVY_CAST + 0.3)
end

-- He's up with 5202, and 1872 0.09 s after.
function tidalWave(director)
    if part ~= "fight" then
        return
    end
    director:bnpc_control(head, CONTROL_SHOWN, { 1 })
    talk(director, TALK_ULTIMATE)
    D:after(WAVE_AFTER_UP, function(d)
        if part == "fight" then
            d:actor_use_action(head, ACTION_TIDAL_WAVE)
            afterTheWave(d)
        end
    end)
end

function afterTheWave(director)
    stage = "after"
    ready = false
    if bot ~= nil then
        director:member_position(bot)
        bot = nil
    end
    D:after(AFTER_WAVE_MUSIC, function(d)
        if part ~= "fight" then
            return
        end
        music_changed = true
        D:music(d, BGM_AFTER_ULTIMATE)
        d:set_weather(WEATHER_AFTER_ULTIMATE, 0.0, true)
    end)
    D:after(AFTER_WAVE_TALK, function(d)
        if part == "fight" then
            talk(d, TALK_AFTER_ULTIMATE)
        end
    end)
    D:after(AFTER_WAVE_UP - WARP_BEFORE_UP, function(d)
        if part == "fight" then
            putAtNextSpot(d)
        end
    end)
    D:after(AFTER_WAVE_UP, function(d)
        if part ~= "fight" then
            return
        end
        diving = false
        ultimate_at = nil
        emerge(d, TAIL_UP_AFTER_HEAD)
        rotate(d, firstAfterUltimate() == "slam" and "after" or "after_round")
        local round = gyre_round
        D:after(GYRE_AGAIN_AFTER, function(d2)
            if part == "fight" and gyre_round == round and gyre == nil then
                bringGyres(d2)
            end
        end)
    end)
end

-- ---- Puddles ----

-- A Hydro Shot or Dreadstorm begins at (x, z): its puddle there `PUDDLE_AFTER` on, and the bots out of it from now.
function puddleLater(director, action, x, z)
    local kind = PUDDLES[action]
    local n = puddle_count
    puddle_count = puddle_count + 1
    director:hazard(HAZARD_PUDDLE + n, x, FLOOR, z, kind.radius, PUDDLE_AFTER + PUDDLE_FOR)
    D:after(PUDDLE_AFTER, function(d)
        if part ~= "fight" then
            return
        end
        local at = { x = x, y = FLOOR, z = z }
        d:spawn_eobj(EOBJ_PUDDLE, at, PUDDLE_ARGS + n * PUDDLE_ARGS_NEXT, 0, PUDDLE_FLAGS)
        local puddle = { x = x, z = z, kind = kind, inside = {}, given = {} }
        puddles[#puddles + 1] = puddle
        D:after(PUDDLE_FOR, function(d2)
            for i, other in ipairs(puddles) do
                if other == puddle then
                    table.remove(puddles, i)
                    break
                end
            end
            d2:delete_eobj(EOBJ_PUDDLE, at)
        end)
    end)
end

-- Whoever steps into a puddle: its status (Dropsy again every 3 s they stay, Hysteria again as they step back in.)
function puddlesHarm(director)
    local now = D.now or 0
    for _, puddle in ipairs(puddles) do
        for _, member in ipairs(D.party) do
            local alive_ = member.hp == nil or member.hp > 0
            local inside = alive_ and Dungeon.within(member, puddle, puddle.kind.radius)
            local last = puddle.given[member.id]
            local again = puddle.kind.tick ~= nil and last ~= nil and now - last >= 3.0
            if inside and (not puddle.inside[member.id] or again) then
                puddle.given[member.id] = now
                director:gain_effect(member.id, puddle.kind.status, puddle.kind.param, puddle.kind.seconds,
                    puddle.kind.tick)
            end
            puddle.inside[member.id] = inside
        end
    end
end

-- ---- Adds ----

function bringAdds(director, wave)
    for _, at in ipairs(wave.at) do
        local id = director:spawn_bnpc(wave.layout, at[1], FLOOR, at[2], at[3]) or wave.layout
        director:appear_bnpc(id, APPEAR, APPEAR_AFTER)
        director:focus_bnpc(id)
        adds[#adds + 1] = id
        if math.random() < (YELLS[wave.layout] or 0) then
            director:yell(id, LINES[math.random(#LINES)])
        end
    end
end

function byHealth(director, health)
    local its = health[HEAD]
    if its == nil or its <= 0 then
        return
    end
    if stage == "first" and its < 90 then
        firstDive(director)
    end
    for i, wave in ipairs(WAVES) do
        if not waves[i] and its < wave.under and stage ~= "first" then
            waves[i] = true
            bringAdds(director, wave)
        end
    end
    if gyre_round == 0 and its < GYRE_UNDER and stage == "before" then
        bringGyres(director)
    end
end

-- ---- What the server calls ----

function onSetup(director)
    director:set_sequence(1)
    bringAll(director)
end

function onCommence(director)
end

function onDutyRecommence(director)
end

function onUpdate(director, health, player_health, info)
    D:update(director, health, player_health, info, function(d)
        if part == "wait" and pulled(health) then
            pull(d)
        end
        if part == "fight" then
            byHealth(d, health)
            puddlesHarm(d)
        end
    end)
end

function onActorCast(director, layout_id, action_id, actor_id, x, y, z)
    if part == "fight" and PUDDLES[action_id] ~= nil and x ~= nil then
        puddleLater(director, action_id, x, z)
    end
end

function onGimmickAccessor(director, actor_id, id, params)
    if id == EOBJ_CONVERTER and ready and not used and using == nil and part == "fight" then
        using = actor_id
        -- A player's: the bot is let go.
        if bot ~= nil and bot ~= actor_id then
            director:member_position(bot)
            bot = nil
        end
        director:event_action(EVENT_ACTION_CONVERTER, actor_id, EOBJ_CONVERTER)
        return
    end
    director:finish_gimmick(actor_id)
end

function isGimmickFunctional(id)
    if id == EOBJ_CONVERTER then
        return ready and not used and using == nil
    end
    return true
end

function onEventActionCast(director, actor_id, target)
    director:finish_gimmick(actor_id)
    if using == actor_id then
        useConverter(director)
    end
end

function onActorDeath(director, layout_id, position)
    if part ~= "fight" then
        return
    end
    if layout_id == GYRE_SPUME then
        gyreFell(director)
    elseif layout_id == HEAD or layout_id == TAIL then
        theEnd(director)
    end
end

-- Both parts fall together: talk 5204, the helpers let go (417 with no one), the closing scene, done.
function theEnd(director)
    part = "over"
    stopRotating()
    D.later = {}
    D.timed = {}
    talk(director, TALK_DEATH)
    for _, helper in ipairs(helpers) do
        director:bnpc_control(helper, CONTROL_OWNER, { Dungeon.NO_ONE })
    end
    director:party_positions(nil)
    if bot ~= nil then
        director:member_position(bot)
    end
    director:play_cutscene(CUTSCENE_END, CUTSCENE_END_PARAMS)
    director:complete_duty()
end

function clear(director)
    director:despawn_bnpc(HEAD)
    director:despawn_bnpc(TAIL)
    director:despawn_bnpc(WAVESPINE)
    director:despawn_bnpc(GYRE_SPUME)
    director:despawn_bnpc(WAVETOOTH)
    director:despawn_bnpc(DIVE)
    director:despawn_bnpc(HELPER)
    director:despawn_bnpc(KNOCKER)
    director:despawn_bnpc(CONVERTER_ACTOR)
    director:clear_hazard(HEAVY_HAZARD)
    for n = 0, (puddle_count or 0) - 1 do
        director:clear_hazard(HAZARD_PUDDLE + n)
    end
    director:delete_eobj(EOBJ_PUDDLE, true)
    director:scale_action(ACTION_TIDAL_WAVE)
    director:party_positions(nil)
    if bot ~= nil then
        director:member_position(bot)
    end
    if ready and not used then
        director:eobj_control(EOBJ_CONVERTER, CONTROL_TARGETABLE, { 0 })
    end
    if barrier then
        director:eobj_control(EOBJ_BARRIER, CONTROL_STATE, BARRIER_DOWN)
    end
end

-- Everyone down: everything as at the start, Leviathan back 3.5 s after the wipe (0x40000005: 3.7, 3.4 and 3.3 s in
-- 2.1's three, 6.5 s or so before the duty began again), which the server tells the script 3.1 s after it
-- (`wipe.rs`); talk 5200 again at the next pull, power 100.
BACK_AFTER_WIPE = 0.4
function onPartyWipe(director)
    if part == "over" then
        return
    end
    D:wipe(director)
    D.timed = {}
    stopRotating()
    clear(director)
    -- The duty's music and weather back with it, if the ultimate had changed them (3.2 s after the wipe in 2.1's
    -- three; none in 0.1's, which wiped to the ultimate before 5203.)
    if music_changed then
        music_changed = false
        D:music(director, BGM_DUTY)
        director:set_weather(WEATHER_DUTY, 0.0, false)
    end
    part = "gone"
    D:after(BACK_AFTER_WIPE, function(d)
        if part == "gone" then
            bringAll(d)
        end
    end)
end

-- No shortcuts in a trial.
function getDebugShortcut(id)
    return 0
end

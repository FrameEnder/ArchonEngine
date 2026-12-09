-- The Whorleater (Hard) (ContentFinderCondition 72, InstanceContent 20017, territory 281, director 0x80034E31): a trial
-- for a full party of eight, level 50, on a barge with Leviathan.
--
-- Three retail runs: Bob's Chronofoil captures 1890bb0c (battle 2.1: three wipes, then a clear), 2f153964 (1.1: a
-- clear in one go) and a992d4c2 (0.1: a wipe, then a clear) of 2026-12-09, seven pulls in all; `questkit chronofoil
-- --battle` and the visits' packets. Numbers only. Checked against The Scrub's guide (Bob's transcript of 2026-12-09),
-- which names what no run reached: the Wavetooth's Dreadstorm, its dark puddle and Hysteria (`known-issues.md`.)
--
-- Who's there (drop-in `territory_281.json`, all the director's): Leviathan's head (base 2663, 258511 HP) at the
-- north end from the start, his tail (2694) from his first dive, one health between them (`director:share_health`:
-- the captures' samples of the two agreed whenever both were seen); fourteen helpers (2696) and four that knock the
-- party about (2765) where nobody sees them; the converter's actor (2948), what the Gyre Spumes draw on; the adds
-- (Wave Spumes 2692, Gyre Spumes 2693, the Wavetooth Sahagin 2691.)
--
-- The fight, from the pull (talk 5200 as the head first has someone, in all seven):
--   * Below 90 % his first dive: the head under (54 `[0]`, ActionTimeline 2703), up at the barge's west side 7.05 s
--     later (414 `[1]`, the barge's 410 `[3]`, 1860; a knocker's 1938 on all 2.18 s after), 2165 (5.2 s after 1860:
--     he turns shots back, status 478) and his tail out on the east side 0.84 s after that (Appear 142), 2164 2.5 s
--     on (it turns spells back, 477: `server/reflect.rs`.)
--   * At 80 % and 72 % two Wave Spumes each, at 60 % talk 5201 and the four Gyre Spumes, which draw on the converter's
--     power (the director's variable 0, 100 at the start) till they fall; the converter can be used once all four
--     have (54 `[1]` on it, log message 2247), and the ultimate comes 3.0 s after (Tidal Wave, 1872: lethal unless
--     the converter was used with 30 or more power and its barrier is up.) A regular dive comes instead 41 s after the
--     Gyre Spumes if they're still up (one pull of seven.)
--   * After the ultimate he comes up elsewhere, talk 5203 and music 204, and the Wavetooth with his first 1855 (all
--     four pulls that had one: within a second of it, at 23 to 41 % health.)
--   * Both parts fall together: talk 5204, the closing scene 525 (flags 0x8502403), the duty complete.
-- What each NPC does by itself is its timeline's (`WhorleaterHard*_<base>.json`); the head's specials are on the
-- director's clock (`ROTATION`), each with the helpers' part in it.

ENTRANCE_ROTATION = -3.1416 -- south, at the head (all eight spawned at z 14.6 facing -3.142 in the three captures)

HEAD = 4600253
TAIL = 4600281
HELPER = 4600362
HELPER_COUNT = 14
KNOCKER = 4619402
KNOCKER_COUNT = 4
CONVERTER_ACTOR = 4634284
WAVE_SPUME = 4600387
GYRE_SPUME = 4600453
WAVETOOTH = 4600398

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
-- The head's specials: 1876 with a helper's 1877 on his target, 1855 round him, 1858 with two helpers' 1859 on two of
-- the party, 1867 with a helper's 1868 on everyone (and the barge's 410 `[5]`); all with no cast bar, the helpers' at
-- the same moment as his (every one of 41.)
ACTION_TARGET_CALL, ACTION_TARGET = 1876, 1877
ACTION_ROUND = 1855
ACTION_TWO_CALL, ACTION_TWO = 1858, 1859
ACTION_SLAM_CALL, ACTION_SLAM = 1867, 1868
-- A helper's 1873 at a spot on the barge with the ultimate (2.7 s cast; Heavy), facing -3.142: (0.66, 12.5),
-- (12.04, -7.71), (4.5, 7.16), (-0.32, 13.9), (2.64, 9.6), (5.42, 16.34) in six pulls. Its area isn't known here: 8
-- yalms, as nobody it hit stood further than that from it.
ACTION_HEAVY = 1873
HEAVY_CAST = 2.7
HEAVY_RADIUS = 8.0
HEAVY_HAZARD = 1873
-- The knockers': 1938 as he comes up on the north side, 1937 on the south (`EMERGE`.)
ACTION_KNOCK_NORTH, ACTION_KNOCK_SOUTH = 1938, 1937
KNOCK_AFTER = 2.18
-- The Gyre Spumes': 1870 on the converter's actor (7 off its power), 1871 on everyone as one falls (their action
-- script and timeline.)
ACTION_DRAW = 1870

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

-- The first dive, from his going under (seven pulls, to 0.1 s.)
FIRST_DIVE_UNDER = 4.55
FIRST_DIVE_UP = 7.05
SHOTS_BACK_AFTER = 5.2 -- from 1860
TAIL_COMES_AFTER = 0.84 -- from 2165
SPELLS_BACK_AFTER = 2.5 -- from the tail's coming (2.0 to 4.1)
-- A regular dive, both parts (pull 2.1c): the tail hidden 3.97 s in, the head 4.64, the head up 7.32 and the tail
-- 12.45.
DIVE_TAIL_UNDER = 3.97
DIVE_HEAD_UNDER = 4.64
DIVE_HEAD_UP = 7.32
DIVE_TAIL_UP = 12.45
-- The ultimate, from the tail's going (five pulls): the head's 2727 and the helper's 1873 at 0.93, the tail hidden
-- at 3.97, the head at 5.69 (both put where `ULTIMATE_*` says), up with 5202 and 1872 at 8.31 (8.21 to 8.32 in four;
-- 12.28 in the fifth, with a 2695 seen.)
ULTIMATE_HEAD_GOES = 0.93
ULTIMATE_TAIL_UNDER = 3.97
ULTIMATE_HEAD_UNDER = 5.69
ULTIMATE_WAVE = 8.31
-- From 1872: talk 5203 at 10.1, the head up at its next spot at 12.8 (put there 2.5 s before), the tail 5.1 s after.
AFTER_WAVE_TALK = 10.1
AFTER_WAVE_UP = 12.8
WARP_BEFORE_UP = 2.5
TAIL_UP_AFTER_HEAD = 5.1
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
    -- (Three of six began with 1855 at 18.3 to 20.4 s instead: `firstAfterUltimate`.)
    after_round = { first = { { 19.4, ACTION_ROUND } },
                    loop = { { 8.2, ACTION_TARGET_CALL }, { 8.2, ACTION_TWO_CALL }, { 8.2, ACTION_SLAM_CALL },
                             { 8.2, ACTION_ROUND } } },
}

-- What he begins with after the ultimate: "slam" (2.1a, d, e) or "round" (0.1b, 1.1, 2.1c); nothing seen says why.
function firstAfterUltimate()
    return math.random(2) == 1 and "slam" or "round"
end
-- Where 1868 comes from: (0, -19) facing north with the head on the west, (0, 19) facing south on the east (three
-- of three.)
SLAM_WEST = { 0.0, -19.0, 0.0 }
SLAM_EAST = { 0.0, 19.0, 3.141 }

-- The adds, by the head's health. Wave Spumes (name 2553, NpcYell 2104 to 2106, Appear 142 0.8 s after): two at
-- 80 % and two at 72 % (73.x % in 0.1a, a known problem); the Gyre Spumes at 60 %, 0.3 s after 5201. The
-- Wavetooth (2552, the same lines) as he first uses 1855 after the ultimate (`WAVETOOTH_AT`.)
LINES = { 2104, 2105, 2106 }
APPEAR_AFTER = 0.8
WAVES = {
    { under = 80, layout = WAVE_SPUME, at = { { -7.0, -18.0, 0.0 }, { 7.0, -18.0, 0.0 } } },
    { under = 72, layout = WAVE_SPUME, at = { { 14.0, 0.0, -1.571 }, { 7.0, 18.0, 3.141 } } },
}
WAVETOOTH_AT = { layout = WAVETOOTH, at = { { -7.0, 18.0, 3.141 } } }
GYRE_UNDER = 60
GYRE_AFTER_TALK = 0.3
GYRE_AT = { { -8.0, -13.0, 0.551 }, { -8.0, 13.0, 2.591 }, { 8.0, 13.0, -2.616 }, { 8.0, -13.0, -0.547 } }
-- Never seen (no pull lasted 45 s after the ultimate): the Gyre Spumes again a minute after he came up, the guide's
-- "this continues as they repeat until he dies".
GYRE_AGAIN_AFTER = 60.0

-- The converter's power: 100 at the start and after a wipe; each 1870 takes 7, first 5.0 to 6.5 s after a spume
-- came and every 5.8 s after (`DRAW_*`); 3 back every 3 s from 2.9 s after the first draw, up to 100, not while the
-- barrier is up; all of it at once when the converter is used.
POWER_FULL = 100
POWER_DRAW = 7
DRAW_FIRST = 5.0
DRAW_STAGGER = 0.5
DRAW_EVERY = 5.8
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
    D.helpers = helpers
    D.next_helper = 0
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
        D:after(wait, function(d2)
            if mine ~= turn or part ~= "fight" or not up then
                return
            end
            special(d2, row[2])
            if ready and ultimate_at == nil then
                ultimateWhenItMay(d2)
                return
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

function memberById(id)
    for _, member in ipairs(D.party) do
        if member.id == id then
            return member
        end
    end
    return nil
end

function whose()
    return { id = head, name = NAME_HEAD }
end

function helperOn(director, action, member)
    if member == nil then
        return
    end
    local helper = D:helperAt(director, member.x, FLOOR, member.z)
    if helper ~= nil then
        D:castsFor(director, helper, whose())
        director:actor_use_action(helper, action, member.id)
    end
end

function special(director, action)
    last_special, last_special_at = action, D.now or 0
    if action == ACTION_SLAM_CALL then
        director:eobj_control(EOBJ_BARGE, CONTROL_BARGE, { 5 })
    end
    director:actor_use_action(head, action)
    if action == ACTION_ROUND and stage == "after" and not wavetooth then
        wavetooth = true
        bringAdds(director, WAVETOOTH_AT)
    end
    if action == ACTION_TARGET_CALL then
        local him = D.info and D.info[HEAD]
        local target = him and him.target_id
        helperOn(director, ACTION_TARGET, target and memberById(target) or someone())
    elseif action == ACTION_TWO_CALL then
        local first = someone()
        helperOn(director, ACTION_TWO, first)
        helperOn(director, ACTION_TWO, someone(first and first.id))
    elseif action == ACTION_SLAM_CALL then
        local at = headX() < 0 and SLAM_WEST or SLAM_EAST
        local helper = D:helperAt(director, at[1], FLOOR, at[2], at[3])
        if helper ~= nil then
            D:castsFor(director, helper, whose())
            director:actor_use_action(helper, ACTION_SLAM)
        end
    end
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
    D:after(0.09, function(d)
        if part == "fight" then
            d:actor_use_action(head, ACTION_EMERGE)
        end
    end)
    D:after(KNOCK_AFTER, function(d)
        if part == "fight" and knockers[1] ~= nil then
            d:actor_use_action(knockers[1], here.knock)
        end
    end)
    if with_tail_after ~= nil and tail ~= nil then
        D:after(with_tail_after, function(d)
            if part ~= "fight" then
                return
            end
            d:bnpc_control(tail, CONTROL_SHOWN, { 1 })
            d:set_targetable(tail, true)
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

-- Both put at the next spot while under.
function putAtNextSpot(director)
    local here = nextSpot()
    director:warp_bnpc(head, here.head[1], FLOOR, here.head[2], here.head[3])
    if tail ~= nil then
        director:warp_bnpc(tail, here.tail[1], FLOOR, here.tail[2], here.tail[3])
    end
end

function firstDive(director)
    stage = "before"
    up = false
    diving = true
    director:set_targetable(head, false)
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
        D:after(0.09 + SHOTS_BACK_AFTER, function(d2)
            if part == "fight" then
                d2:actor_use_action(head, ACTION_SHOTS_BACK)
            end
        end)
        D:after(0.09 + SHOTS_BACK_AFTER + TAIL_COMES_AFTER, bringTail)
    end)
end

function bringTail(director)
    if part ~= "fight" or tail ~= nil then
        return
    end
    local at = EMERGE[spot].tail
    tail = director:spawn_bnpc(TAIL, at[1], FLOOR, at[2], at[3]) or TAIL
    director:share_health(head, tail)
    director:set_targetable(tail, false, true)
    director:appear_bnpc(tail, APPEAR, 0.0)
    D:after(0.04, function(d)
        if part == "fight" then
            d:set_targetable(tail, true)
        end
    end)
    D:after(SPELLS_BACK_AFTER, function(d)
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
    if tail ~= nil then
        director:set_targetable(tail, false)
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
        if part ~= "fight" then
            return
        end
        d:bnpc_control(head, CONTROL_SHOWN, { 0 })
        putAtNextSpot(d)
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
    local wait = math.max(0, last_special_at + SLAM_AFTER_SPECIAL - (D.now or 0))
    D:after(wait, function(d)
        if part ~= "fight" or not up or diving then
            return
        end
        -- (Under he goes, whatever: the converter ready now waits for him to come up again, as in 2.1c.)
        committed = true
        special(d, ACTION_SLAM_CALL)
        D:after(REGULAR_DIVE_AFTER_SLAM, function(d2)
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
            local id = d:spawn_bnpc(GYRE_SPUME, at[1], FLOOR, at[2], at[3]) or GYRE_SPUME
            gyres[i] = id
            d:appear_bnpc(id, APPEAR, APPEAR_AFTER)
            d:focus_bnpc(id)
            drawLater(d, id, round, DRAW_FIRST + (i - 1) * DRAW_STAGGER)
        end
        gyre = { left = #GYRE_AT, at = D.now or 0 }
        D:after(REGULAR_DIVE_AFTER_GYRE, function(d2)
            if part == "fight" and gyre_round == round and gyre ~= nil and gyre.left > 0 then
                slamThenDive(d2)
            end
        end)
    end)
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
        drawLater(d, id, round, DRAW_EVERY)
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

function gyreFell(director)
    if gyre == nil then
        return
    end
    gyre.left = gyre.left - 1
    if gyre.left > 0 then
        return
    end
    gyre = nil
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
    if tail ~= nil then
        director:set_targetable(tail, false)
    end
    D:after(0.09, function(d) d:play_action_timeline(TAIL, TIMELINE_DIVE_TAIL) end)
    D:after(BOT_USES_AFTER, function(d) botUses(d, BOT_USES_AFTER) end)
    D:after(ULTIMATE_HEAD_GOES, function(d)
        if part ~= "fight" then
            return
        end
        d:set_targetable(head, false)
        d:play_action_timeline(HEAD, TIMELINE_ULTIMATE_HEAD)
        heavy(d)
    end)
    D:after(ULTIMATE_TAIL_UNDER, function(d)
        if part == "fight" and tail ~= nil then
            d:bnpc_control(tail, CONTROL_SHOWN, { 0 })
        end
    end)
    D:after(ULTIMATE_HEAD_UNDER, function(d)
        if part ~= "fight" then
            return
        end
        d:bnpc_control(head, CONTROL_SHOWN, { 0 })
        d:warp_bnpc(head, ULTIMATE_HEAD[1], FLOOR, ULTIMATE_HEAD[2], ULTIMATE_HEAD[3])
        if tail ~= nil then
            d:warp_bnpc(tail, ULTIMATE_TAIL[1], FLOOR, ULTIMATE_TAIL[2], ULTIMATE_TAIL[3])
        end
    end)
    D:after(ULTIMATE_WAVE, tidalWave)
end

-- A helper's 1873 at a spot on the barge; the bots keep out of it.
function heavy(director)
    local x, z = math.random() * 16.0 - 4.0, math.random() * 26.0 - 10.0
    local helper = D:helperAt(director, x, FLOOR, z, -3.142)
    if helper ~= nil then
        D:castsFor(director, helper, whose())
        director:actor_use_action(helper, ACTION_HEAVY)
        director:hazard(HEAVY_HAZARD, x, FLOOR, z, HEAVY_RADIUS, HEAVY_CAST + 0.3)
    end
end

function tidalWave(director)
    if part ~= "fight" then
        return
    end
    director:bnpc_control(head, CONTROL_SHOWN, { 1 })
    talk(director, TALK_ULTIMATE)
    director:actor_use_action(head, ACTION_TIDAL_WAVE)
    stage = "after"
    ready = false
    if bot ~= nil then
        director:member_position(bot)
        bot = nil
    end
    D:after(AFTER_WAVE_TALK, function(d)
        if part ~= "fight" then
            return
        end
        talk(d, TALK_AFTER_ULTIMATE)
        music_changed = true
        d:set_bgm(BGM_AFTER_ULTIMATE)
        d:set_weather(WEATHER_AFTER_ULTIMATE, 0.0, true)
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

-- ---- Adds ----

function bringAdds(director, wave)
    local first
    for _, at in ipairs(wave.at) do
        local id = director:spawn_bnpc(wave.layout, at[1], FLOOR, at[2], at[3]) or wave.layout
        first = first or id
        director:appear_bnpc(id, APPEAR, APPEAR_AFTER)
        director:focus_bnpc(id)
        adds[#adds + 1] = id
    end
    director:yell(first, LINES[math.random(#LINES)])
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
        end
    end)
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
    director:despawn_bnpc(WAVE_SPUME)
    director:despawn_bnpc(GYRE_SPUME)
    director:despawn_bnpc(WAVETOOTH)
    director:despawn_bnpc(HELPER)
    director:despawn_bnpc(KNOCKER)
    director:despawn_bnpc(CONVERTER_ACTOR)
    director:clear_hazard(HEAVY_HAZARD)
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
        director:set_bgm(BGM_DUTY)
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

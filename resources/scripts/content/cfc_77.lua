-- The Striking Tree (Hard) (ContentFinderCondition 77, InstanceContent 20022, territory 374, director 0x80034E36): a
-- trial for a full party of eight, level 50, with Ramuh.
--
-- Three retail runs, four pulls (Bob's Chronofoil captures of 2026-12-15): a36714ff (a wipe after 196 s, then a
-- clear in 273 s), 13db7328 (a clear in 200 s) and c121cda7 (a clear in 201 s); `questkit chronofoil --battle`, the
-- ledger and the visits' packets. Numbers only. The game's Action, Status, EObj, BNpcBase and InstanceContent sheets
-- were read through the ControlPanel's harness the same day for what the actions and statuses are. Connor's twelve
-- captures (his CaptureState.json's list, the two unfinished ones read too) end in the East Shroud with quest 3885
-- at sequence 5: none goes in.
--
-- Who's there (drop-in `territory_374.json`, all the director's): Ramuh (base 2987, 439482 HP) in the middle from the
-- start; twelve helpers (2988) that nobody sees, where they spawned; the Grey Arbiters (2989), three at 60 % and one
-- at 30 %.
--
-- The fight, from the pull (talk 6200 as he first has someone, both pulls). His own rounds are his timeline's
-- (`StrikingTreeHardRamuh_2987.json`), each begun here once his health is there and he's free of his cast and its
-- lock (retail's 60 % came 2.7 s late in the pull where he was casting, and its 85 % round 3.4 s late in the other):
--   * Below 85 % a second round, with 2280: Terror (66) on one of the party for 40 s, ended by his lightning landing
--     on them (`hit_ends`.)
--   * With each 2276 his helpers cast 2278 on three of the party (Lockon 21) and 2277 on two of the arena's spots;
--     each 2277 leaves an orb (EObj 2004106) that lies there till someone walks over it: Electroconductivity (512)
--     for 10 s, a second within them makes it 2, a third Surge Protection (517) for 55 s.
--   * Below 60 % talk 6201 and three arbiters, casting 2282 at the party and 2283 on him in turn. While they stand
--     he can't be brought below 50 %: there he's invulnerable (775, his helpers too; two pulls of four). As the
--     last falls talk 6205 and his judgment (2279) on everyone. With the ninth 2283 landed on him, and the
--     thirteenth, a helper's 2614 on him makes it worse: about 1000 with none, 1600 with one, 32000 with two (the
--     wipe.) 775 goes 2.84 s after it lands.
--   * 10.0 s after the judgment talk 6202 and his last round, with 2281: Causality (514) on two of the party and a
--     line between them; each action either uses costs them 600 (`action_toll`), until one of the two has Surge
--     Protection. One of them fallen, another of the party takes their place.
--   * Below 30 % talk 6203, one more arbiter, and the same round from its start.
--   * As he falls: talk 6204, the closing scene 562 (flags 0x8502403), the duty complete.

ENTRANCE_ROTATION = -3.1416 -- north, at him (the client's first position update, at (-1.67, 74.7, 16.82))

RAMUH = 4712010
HELPER = 4724036
HELPER_COUNT = 12
ARBITER = 4712011

NAME_RAMUH = 2832
TALK_MS = 3000
TALK_PULL = 6200
TALK_ARBITERS = 6201
TALK_AFTER_JUDGMENT = 6202
TALK_LAST_ARBITER = 6203
TALK_DEATH = 6204
TALK_JUDGMENT = 6205

-- His rounds: the timeline's points `after` these (`restart_timeline`.)
ROUND_85 = 85
ROUND_ARBITERS = TALK_ARBITERS
ROUND_JUDGMENT = TALK_JUDGMENT
ROUND_LAST = TALK_AFTER_JUDGMENT
ROUND_LAST_AGAIN = TALK_LAST_ARBITER

-- Below these (retail's began at 84.88 and 84.79 %, 59.91 %, 49.86 % and 29.89 %.)
AT_85 = 85
AT_ARBITERS = 60
AT_INVULNERABLE = 50
AT_LAST_ARBITER = 30

-- His actions. From a cast's start to its landing, and the lock its ActionEffect carried (2.1 but where given): he
-- is free once both are over.
ACTION_SHOCK = 2274
ACTION_SPARK = 2275
ACTION_STORM = 2276
ACTION_JUDGMENT = 2279
ACTION_TERROR = 2280
ACTION_TIE = 2281
CAST = { [ACTION_SPARK] = 2.99, [ACTION_STORM] = 3.97, [ACTION_JUDGMENT] = 2.99, [ACTION_TERROR] = 2.99,
         [ACTION_TIE] = 1.97 }
LOCK = { [ACTION_JUDGMENT] = 5.1, [ACTION_TIE] = 0.1 }
LOCK_ELSE = 2.1

-- His helpers', with each 2276: 2278 on three of the party from the eighth, ninth and twelfth helper, 2277 on the
-- ground from the tenth and eleventh (the same five every time, 19 of 19; one volley of the 19 had one 2277 only.)
-- Lockon 21 over each of the three 0.09 s before.
ACTION_STORM_ON = 2278
ACTION_STORM_GROUND = 2277
STORM_ON_HELPERS = { 8, 9, 12 }
STORM_GROUND_HELPERS = { 10, 11 }
LOCKON_STORM = 21
-- Where the helpers stand (their spawn's place.)
HELPER_AT = { x = 4.95, y = 75.0, z = 3.83 }
-- The spots 2277 was cast on: 21 different ones in 37 casts, all on three rings round the middle: 7 yalms out at
-- every quarter turn, 13 at every eighth from 22.5 degrees, 17 at every sixteenth. { yalms, how many, the first's
-- degrees, the height an orb lay at there }. The cast's own height was 74.94 everywhere but on the inner ring (75.0.)
RINGS = { { 7.0, 4, 0.0, 75.0 }, { 13.0, 8, 22.5, 74.71 }, { 17.0, 16, 0.0, 74.7 } }
STORM_GROUND_Y = 74.94
STORM_GROUND_Y_INNER = 75.0

-- The orbs: SpawnObject 0.29 to 0.45 s after the 2277 landed (0.37), flags 5, args 0x00500003 with the lowest free
-- number from 0x10000 up in its third byte; hidden (ActorControl 106 `[7]`) as someone comes within reach and gone
-- 3.1 to 3.4 s after. Whoever took one stood 0.3 to 2.4 yalms from it by their last position (29 of 31.)
EOBJ_ORB = 2004106
ORB_ARGS = 0x00500003
ORB_ARGS_NEXT = 0x10000
ORB_FLAGS = 5
ORB_AFTER = 0.37
ORB_REACH = 2.0
ORB_GONE_AFTER = 3.25
-- An orb lying there is ground the party's members keep off and walk round (`director:hazard`, its key this and the
-- orb's number), all but the one a tied pair's runner is sent for: retail's party left them lying (three to nine
-- untaken at each of his seven 2281 in the three captures, one for 162 s), where Kawari's bots took each as they
-- crossed it and a pair's runner the two of each storm as they came, never a third within the ten seconds (Bob's
-- run of 2026-12-22: four lying at the first 2281, two or fewer at the eleven after; 19 tied, two pairs freed by
-- an orb; all eight of the party tied at once, none of the bots acting).
ORB_HAZARD = 0x00770000
ORB_KEEP_OFF = ORB_REACH + 0.5
CONTROL_STATE = 106
STATE_HIDDEN = 7
STATUS_CONDUCTIVE = 512
CONDUCTIVE_SECONDS = 10.0
STATUS_SURGE = 517
-- An orb taken under Surge Protection: Static Condensation (513), param 1 (once, c121cda7: ActorControl 20
-- [513, 1], which names no duration, and its bearer died 5.6 s later.) The Scrub's guide of the trial has "either
-- debuff" last a minute; Surge Protection's measured 55 s is used for both until a capture times this one. The
-- Status sheet stacks it to 3, "the fewer the HP recovered via healing magic", which the server doesn't do.
STATUS_STATIC = 513
STATIC_MOST = 3
STATIC_SECONDS = 55.0
SURGE_SECONDS = 55.0 -- 54.97 and 54.96
SURGE_AT = 3

-- Terror (2280's): gone as his 2274 or his helpers' 2277 or 2278 lands on its bearer (seven of seven; the four that
-- none landed on kept it its 40 s.)
STATUS_TERROR = 66
TERROR_SECONDS = 40.0
TERROR_ENDED_BY = { ACTION_SHOCK, ACTION_STORM_GROUND, ACTION_STORM_ON }

-- The arbiters: three 0.27 to 0.45 s after talk 6201, one 0.14 to 0.44 s after 6203; seen and targetable as they
-- spawn (no Appear), facing the middle. Where: the three stood on one of two sets of spots, the first in three
-- pulls and the second in one; the one at 30 % on the second set's western or southern spot, or a seventh (once
-- each.) Which is at random here.
-- The three, each: 2282 at one of the party 5.4 s after it came (5.27 to 5.86, twelve), 2283 on Ramuh 5.3 s after
-- that cast began, 2282 again 6.4 s after, and so on while it stands (17.2, 22.5, 28.9, 34.1, 40.6, 46.0, 52.2 s.)
-- The one at 30 %: 2282 only, 5.3 s after it came and every 12.25 s (three of them: no 2283 in ten casts.)
ARBITER_SETS = {
    { { 15.48, 74.96, 9.03 }, { 0.76, 74.95, -16.38 }, { -13.94, 74.95, 8.98 } },
    { { 14.12, 74.95, 7.82 }, { -0.57, 74.93, -17.62 }, { -15.29, 74.96, 7.75 } },
}
LAST_ARBITER_AT = { { -15.29, 74.96, 7.75 }, { -0.57, 74.93, -17.62 }, { -14.86, 74.96, 9.14 } }
ARBITERS_AFTER_TALK = 0.4
ACTION_BOLT = 2282
ACTION_SENTENCE = 2283
ARBITER_FIRST = 5.4
ARBITER_SENTENCE_AFTER = 5.3
ARBITER_BOLT_AFTER = 6.4
LAST_ARBITER_FIRST = 5.3
LAST_ARBITER_EVERY = 12.25
SENTENCE_CAST = 2.99

-- Invulnerable at half his health while an arbiter stands: status 775 on him and his twelve helpers at 49.86 %, gone
-- 2.84 s after his judgment landed (the Extreme's: 2.86.)
STATUS_INVULNERABLE = 775
INVULNERABLE_OFF_AFTER = 2.84
-- His judgment's size. 3.13 to 3.17 s after the ninth 2283 landed on him, and after the thirteenth, his eleventh
-- helper used 2614 on him (no cast, no effect in its packets; three of three.) The four pulls:
--   2283 landed: 5 and 8, no 2614: 926 to 1054 to the damage dealers and healers (997; tanks 509 to 602);
--   9, one 2614: 1518 to 1719 (1616; tanks 976 and 1043);
--   15, two 2614: 31449 to 33573 (32752; tanks 17385 and 21046), and everyone fell.
-- Not his being invulnerable (he was in the pull of 8 as in the pull of 15), nor the most one arbiter landed (four in
-- the pull of 8 and in the pull of 9.) Past the second (a seventeenth 2283) nothing was seen: it stays the second's.
ACTION_SENTENCED = 2614
SENTENCED_AT = { 9, 13 }
SENTENCED_AFTER = 3.15
SENTENCED_HELPER = 11
JUDGMENT_TIMES = { 1616 / 997, 32752 / 997 }
LAST_ROUND_AFTER = 10.02 -- talk 6202, from the judgment's landing

-- 2281: Causality on two of the party 0.04 s after it landed, a line from the first to the second (ActorControl 35
-- `[0, 21, the second, 15]` from the first; 47 takes it away), 600 with each action of either (ActorControl 1541
-- `[514, 600]`, 69 of them.) It ended, for both, the moment one of the two had Surge Protection (twice; the third
-- pair fell with him.) One of the two fallen: 47, and another of the party has the status and the line in their
-- place (twice.)
STATUS_CAUSALITY = 514
CAUSALITY_COST = 600
CONTROL_TIE = 35
CONTROL_UNTIE = 47
TIE_ARGS = { 0, 21, 0, 15 }
TIE_AFTER = 0.04

CAST_CUT_AT_DEATH = 541

-- The closing cutscene (scene 3: 562, then 1, 18, 0, 0, as retail sent it.)
CUTSCENE_END = 562
CUTSCENE_END_PARAMS = { 1, 18, 0, 0 }

ramuh = nil
round = 1
busy_until = 0
attempt = 1
waiting_for_new_ramuh = false
arbiters_left = 0
arbiters_out = false
invulnerable = false
sentences = 0
judgment_level = 0
orbs = {}
taken_spots = {}
conductive = {}
surged = {}
pairs_tied = {}

DUNGEON = Dungeon.new()
D = DUNGEON

-- Ramuh (`D`): brought by the script (at the start and after a wipe), with no room of his own; pulled with his line;
-- his helpers held where they stand; his fall ends the duty.
RAMUH_BOSS = D:boss({ id = 1, layout = RAMUH, middle = HELPER_AT,
    helpers = { layout = HELPER, count = HELPER_COUNT, release = true }, comes_later = true, eobjs_at_setup = false,
    bgm = false, last = true, talker = { name = NAME_RAMUH, pull = TALK_PULL, ms = TALK_MS },
    on_cast = function(d, action_id) ramuhCasts(d, action_id) end,
    on_death = function(d) theEnd(d) end })

function bringRamuh(director)
    ramuh = director:spawn_bnpc(RAMUH) or RAMUH
    D:bringHelpers(director, RAMUH_BOSS)
end

function reset()
    round = 1
    busy_until = 0
    arbiters_left = 0
    arbiters_out = false
    invulnerable = false
    sentences = 0
    judgment_level = 0
    orbs = {}
    taken_spots = {}
    conductive = {}
    surged = {}
    pairs_tied = {}
end

function onSetup(director)
    director:set_sequence(1)
    director:hit_ends(STATUS_TERROR, TERROR_ENDED_BY)
    reset()
    bringRamuh(director)
end

function talk(director, text)
    director:battle_talk(RAMUH, NAME_RAMUH, text, 0, TALK_MS)
end

function now()
    return D.now or 0
end

-- (The server's details have every living NPC by its actor ID.)
function alive(id)
    local it = D.info and D.info["actor" .. id]
    return it ~= nil and (it.hp == nil or it.hp > 0)
end

-- Those of the party still standing, but for `but` (a set of actor IDs.)
function standing(but)
    local list = {}
    for _, member in ipairs(D.party) do
        if member.id ~= nil and (member.hp == nil or member.hp > 0) and not (but and but[member.id]) then
            table.insert(list, member)
        end
    end
    return list
end

function member(id)
    for _, one in ipairs(D.party) do
        if one.id == id then
            return one
        end
    end
    return nil
end

-- `count` of `list`, at random, each once.
function some(list, count)
    local left, picked = {}, {}
    for _, one in ipairs(list) do
        table.insert(left, one)
    end
    while #picked < count and #left > 0 do
        table.insert(picked, table.remove(left, math.random(#left)))
    end
    return picked
end

-- ---- His casts ----

function ramuhCasts(director, action)
    -- (His judgment keeps nothing waiting: what follows it is timed from its cast, `afterJudgment`.)
    if action ~= ACTION_JUDGMENT then
        busy_until = now() + (CAST[action] or 0) + (LOCK[action] or LOCK_ELSE)
    end
    if action == ACTION_STORM then
        storm(director)
    elseif action == ACTION_TIE then
        local this = attempt
        D:after(CAST[ACTION_TIE] + TIE_AFTER, function(d)
            if attempt == this then
                tieTwo(d)
            end
        end)
    elseif action == ACTION_JUDGMENT then
        afterJudgment(director)
    end
end

function free()
    return now() >= busy_until
end

-- Every spot of the three rings: { x, y, z, the cast's height }.
function allSpots()
    local spots = {}
    for _, ring in ipairs(RINGS) do
        for n = 0, ring[2] - 1 do
            local angle = math.rad(ring[3] + n * 360 / ring[2])
            local cast_y = ring[1] < 10 and STORM_GROUND_Y_INNER or STORM_GROUND_Y
            table.insert(spots, { x = ring[1] * math.sin(angle), y = ring[4], z = ring[1] * math.cos(angle),
                                  cast_y = cast_y })
        end
    end
    return spots
end

-- 2276: three of the party marked and struck where they stand, two spots struck and an orb left on each. A marked
-- bot is sent beside whoever is under Terror, as retail's players went: the hit ends it.
function storm(director)
    local helpers = D.helpers_of[RAMUH_BOSS.id] or {}
    local marked = some(standing(), #STORM_ON_HELPERS)
    for i, one in ipairs(marked) do
        local helper = helpers[STORM_ON_HELPERS[i]]
        if helper ~= nil then
            D:lockon(director, one.id, LOCKON_STORM)
            director:actor_use_action(helper, ACTION_STORM_ON, one.id)
        end
    end
    freeTheFrightened(director, marked)

    local open = {}
    for i, spot in ipairs(allSpots()) do
        if not taken_spots[i] then
            spot.index = i
            table.insert(open, spot)
        end
    end
    local this = attempt
    for i, spot in ipairs(some(open, #STORM_GROUND_HELPERS)) do
        local helper = helpers[STORM_GROUND_HELPERS[i]]
        if helper ~= nil then
            taken_spots[spot.index] = true
            director:aim_action(helper, ACTION_STORM_GROUND, spot.x, spot.cast_y, spot.z)
            director:actor_use_action(helper, ACTION_STORM_GROUND)
            D:after(CAST[ACTION_STORM] + ORB_AFTER, function(d)
                if attempt == this then
                    leaveOrb(d, spot)
                end
            end)
        end
    end
end

-- Who has Terror, as far as this script can tell: from his 2280's landing for its 40 s (what his lightning ended
-- sooner it isn't told of, so a bot may still be sent beside one already freed.)
frightened = {}
function hasTerror(one)
    local until_then = frightened[one.id]
    return until_then ~= nil and now() < until_then
end

function freeTheFrightened(director, marked)
    local is_marked = {}
    for _, one in ipairs(marked) do
        is_marked[one.id] = true
    end
    local sent = {}
    for _, feared in ipairs(standing()) do
        if hasTerror(feared) and not is_marked[feared.id] then
            for _, one in ipairs(marked) do
                if not one.player and not sent[one.id] and not hasTerror(one) then
                    sent[one.id] = true
                    director:member_position(one.id, feared.x, feared.z, CAST[ACTION_STORM] + 0.5)
                    break
                end
            end
        end
    end
end

-- ---- The orbs ----

function leaveOrb(director, spot)
    local number = 0
    local used = {}
    for _, orb in ipairs(orbs) do
        used[orb.number] = true
    end
    while used[number] do
        number = number + 1
    end
    local at = { x = spot.x, y = spot.y, z = spot.z }
    director:spawn_eobj(EOBJ_ORB, at, ORB_ARGS + number * ORB_ARGS_NEXT, 0, ORB_FLAGS)
    table.insert(orbs, { at = at, number = number, spot = spot.index, fenced = true })
    director:hazard(ORB_HAZARD + number, at.x, at.y, at.z, ORB_KEEP_OFF)
end

function orbsTaken(director)
    for _, orb in ipairs(orbs) do
        if not orb.taken then
            for _, one in ipairs(standing()) do
                if Dungeon.within(one, orb.at, ORB_REACH) then
                    takeOrb(director, orb, one)
                    break
                end
            end
        end
    end
end

function takeOrb(director, orb, one)
    orb.taken = true
    orb.fenced = false
    director:clear_hazard(ORB_HAZARD + orb.number)
    director:eobj_control(EOBJ_ORB, CONTROL_STATE, { STATE_HIDDEN }, orb.at)
    local this = attempt
    D:after(ORB_GONE_AFTER, function(d)
        if attempt ~= this then
            return
        end
        d:delete_eobj(EOBJ_ORB, orb.at)
        taken_spots[orb.spot] = nil
        for i, other in ipairs(orbs) do
            if other == orb then
                table.remove(orbs, i)
                break
            end
        end
    end)

    -- Under Surge Protection an orb is Static Condensation instead, one more of it each time.
    local surge = surged[one.id]
    if surge ~= nil and now() < surge.till then
        surge.static = math.min((surge.static or 0) + 1, STATIC_MOST)
        director:gain_effect(one.id, STATUS_STATIC, surge.static, STATIC_SECONDS)
        return
    end

    local had = conductive[one.id]
    local stack = ((had ~= nil and now() < had.till) and had.stack or 0) + 1
    if stack >= SURGE_AT then
        conductive[one.id] = nil
        surged[one.id] = { till = now() + SURGE_SECONDS }
        for i = #pairs_tied, 1, -1 do
            local tied = pairs_tied[i]
            if tied.first == one.id or tied.second == one.id then
                untie(director, tied)
                table.remove(pairs_tied, i)
            end
        end
        director:lose_effect(one.id, STATUS_CONDUCTIVE)
        director:gain_effect(one.id, STATUS_SURGE, 0, SURGE_SECONDS)
    else
        conductive[one.id] = { stack = stack, till = now() + CONDUCTIVE_SECONDS }
        director:gain_effect(one.id, STATUS_CONDUCTIVE, stack, CONDUCTIVE_SECONDS)
    end
end

-- ---- Causality ----

function tieTwo(director)
    local tied_already = {}
    for _, tied in ipairs(pairs_tied) do
        tied_already[tied.first] = true
        tied_already[tied.second] = true
    end
    local two = some(standing(tied_already), 2)
    if #two < 2 then
        return
    end
    local tied = { first = two[1].id, second = two[2].id }
    table.insert(pairs_tied, tied)
    burden(director, tied.first)
    burden(director, tied.second)
    line(director, tied)
end

function burden(director, id)
    director:gain_effect(id, STATUS_CAUSALITY, 0, 0)
    director:action_toll(id, STATUS_CAUSALITY, CAUSALITY_COST)
end

function line(director, tied)
    director:actor_control(tied.first, CONTROL_TIE, { TIE_ARGS[1], TIE_ARGS[2], tied.second, TIE_ARGS[4] })
end

function untie(director, tied)
    director:actor_control(tied.first, CONTROL_UNTIE, { 0, 0, 0, 0 })
    for _, id in ipairs({ tied.first, tied.second }) do
        director:lose_effect(id, STATUS_CAUSALITY)
        director:action_toll(id, STATUS_CAUSALITY, 0)
    end
end

-- Which bot of a pair goes for the orbs: one of the two is enough (its third frees both), and two after the same
-- orbs leave each short of three. The same one until it falls; a tank only when there's no one else (it stays where
-- it holds him, his 2446 and 2274 landing round it). Tied to a player, the bot goes. The Scrub's guide of the trial:
-- "one person of the two that are tethered will need to run through three of the small white orbs". The ClassJob
-- sheet's rows of the tanks.
TANKS = { [1] = true, [3] = true, [19] = true, [21] = true, [32] = true, [37] = true }
-- Not one still under Surge Protection while the other isn't: its orbs would be Static Condensation, and free no one.
function surgedStill(id)
    local surge = surged[id]
    return surge ~= nil and now() < surge.till
end

function orbRunner(tied)
    local bots = {}
    for _, id in ipairs({ tied.first, tied.second }) do
        local one = member(id)
        if one ~= nil and not one.player then
            if id == tied.runner and not surgedStill(id) then
                return one
            end
            table.insert(bots, one)
        end
    end
    local runner = bots[1]
    if #bots == 2 and (surgedStill(runner.id) or (TANKS[runner.class_job or 0] and not surgedStill(bots[2].id))) then
        runner = bots[2]
    end
    tied.runner = runner and runner.id or nil
    return runner
end

-- One of a pair fallen: another takes their place. A bot of a pair goes for the nearest orb, till its third.
function pairsHeld(director)
    for i = #pairs_tied, 1, -1 do
        local tied = pairs_tied[i]
        local both = { [tied.first] = true, [tied.second] = true }
        for _, which in ipairs({ "first", "second" }) do
            local one = member(tied[which])
            if one == nil or (one.hp ~= nil and one.hp <= 0) then
                director:actor_control(tied.first, CONTROL_UNTIE, { 0, 0, 0, 0 })
                director:action_toll(tied[which], STATUS_CAUSALITY, 0)
                local others = some(standing(both), 1)
                if #others == 0 then
                    untie(director, tied)
                    table.remove(pairs_tied, i)
                    tied = nil
                    break
                end
                tied[which] = others[1].id
                both[others[1].id] = true
                burden(director, others[1].id)
                line(director, tied)
            end
        end
    end
    -- The pairs' runners, the longest tied first; each has its own orbs (`claimed`), so two don't go for the same.
    local claimed = {}
    for _, tied in ipairs(pairs_tied) do
        local runner = orbRunner(tied)
        if runner ~= nil then
            toTheNearestOrb(director, runner, claimed)
        end
    end
    for _, orb in ipairs(orbs) do
        if not orb.taken and not orb.wanted and not orb.fenced then
            orb.fenced = true
            director:hazard(ORB_HAZARD + orb.number, orb.at.x, orb.at.y, orb.at.z, ORB_KEEP_OFF)
        end
        orb.wanted = nil
    end
end

-- A runner sets off only with enough orbs lying to make its three (those it still needs, counting the ones it has
-- while they last): fewer, and what it took would run out after ten seconds with the pair still tied. It goes for
-- the nearest, which is no longer ground to keep off for as long as it's wanted.
function toTheNearestOrb(director, one, claimed)
    if surgedStill(one.id) then
        return
    end
    local had = conductive[one.id]
    local need = SURGE_AT - ((had ~= nil and now() < had.till) and had.stack or 0)
    local free = {}
    for _, orb in ipairs(orbs) do
        if not orb.taken and not claimed[orb] then
            local dx, dz = orb.at.x - one.x, orb.at.z - one.z
            table.insert(free, { orb = orb, away = dx * dx + dz * dz })
        end
    end
    if #free < need then
        return
    end
    table.sort(free, function(a, b)
        return a.away < b.away
    end)
    for i = 1, need do
        claimed[free[i].orb] = true
    end
    local nearest = free[1].orb
    nearest.wanted = true
    if nearest.fenced then
        nearest.fenced = false
        director:clear_hazard(ORB_HAZARD + nearest.number)
    end
    director:member_position(one.id, nearest.at.x, nearest.at.z, 1.5)
end

-- ---- The arbiters ----

function bringArbiters(director, spots, last)
    arbiters_out = true
    for _, at in ipairs(spots) do
        local facing = math.atan(-at[1], -at[3])
        local id = director:spawn_bnpc(ARBITER, at[1], at[2], at[3], facing) or ARBITER
        director:hold_bnpc(id)
        director:focus_bnpc(id)
        arbiters_left = arbiters_left + 1
        arbiterCasts(director, id, attempt, last and LAST_ARBITER_FIRST or ARBITER_FIRST, true, last)
    end
end

function arbiterCasts(director, id, this, seconds, bolt, last)
    D:after(seconds, function(d)
        if attempt ~= this or not alive(id) then
            return
        end
        if bolt then
            local at = some(standing(), 1)[1]
            if at ~= nil then
                d:actor_use_action(id, ACTION_BOLT, at.id)
            end
            if last then
                arbiterCasts(d, id, this, LAST_ARBITER_EVERY, true, true)
            else
                arbiterCasts(d, id, this, ARBITER_SENTENCE_AFTER, false)
            end
        else
            d:actor_use_action(id, ACTION_SENTENCE, ramuh)
            -- (Landed, if the arbiter still stands then: `sentenced`.)
            D:after(SENTENCE_CAST, function(d2)
                if attempt == this and alive(id) then
                    sentenced(d2)
                end
            end)
            arbiterCasts(d, id, this, ARBITER_BOLT_AFTER, true)
        end
    end)
end

-- One more 2283 landed on him: with the ninth and the thirteenth his helper's 2614, and his judgment the worse.
function sentenced(director)
    sentences = sentences + 1
    for _, count in ipairs(SENTENCED_AT) do
        if sentences == count then
            local this = attempt
            D:after(SENTENCED_AFTER, function(d)
                local helper = (D.helpers_of[RAMUH_BOSS.id] or {})[SENTENCED_HELPER]
                if attempt ~= this or round ~= 3 or helper == nil then
                    return
                end
                d:actor_use_action(helper, ACTION_SENTENCED, ramuh)
                judgment_level = judgment_level + 1
            end)
        end
    end
end

function shield(director, on)
    invulnerable = on
    director:set_invulnerable(RAMUH, on)
    local all = { ramuh }
    for _, helper in ipairs(D.helpers_of[RAMUH_BOSS.id] or {}) do
        table.insert(all, helper)
    end
    for _, id in ipairs(all) do
        if on then
            director:gain_effect(id, STATUS_INVULNERABLE, 0, 0)
        else
            director:lose_effect(id, STATUS_INVULNERABLE)
        end
    end
end

-- How much of his judgment's recorded amount it does now (`JUDGMENT_TIMES`.)
function judgmentScale()
    return JUDGMENT_TIMES[math.min(judgment_level, #JUDGMENT_TIMES)] or 1
end

-- His judgment begun: his shield goes after it lands, and his last round begins with his line.
function afterJudgment(director)
    local this = attempt
    if invulnerable then
        D:after(CAST[ACTION_JUDGMENT] + INVULNERABLE_OFF_AFTER, function(d)
            if attempt == this then
                shield(d, false)
            end
        end)
    end
    D:after(CAST[ACTION_JUDGMENT] + LAST_ROUND_AFTER, function(d)
        if attempt == this and round == 4 then
            round = 5
            d:scale_action(ACTION_JUDGMENT)
            talk(d, TALK_AFTER_JUDGMENT)
            d:restart_timeline(RAMUH, ROUND_LAST)
        end
    end)
end

-- ---- His rounds, by his health ----

function rounds(director)
    local it = D.info and D.info[RAMUH]
    if it == nil or it.hp == nil or it.max_hp == nil or it.max_hp == 0 then
        return
    end
    local hp = it.hp / it.max_hp * 100
    -- (Just after a wipe the old one's health is still there for an update: the new one comes whole.)
    if waiting_for_new_ramuh then
        if hp < 100 then
            return
        end
        waiting_for_new_ramuh = false
    end
    if D.fight ~= RAMUH_BOSS.id then
        return
    end
    if round == 1 and hp < AT_85 and free() then
        round = 2
        director:restart_timeline(RAMUH, ROUND_85)
    end
    if round <= 2 and hp < AT_ARBITERS and free() then
        round = 3
        talk(director, TALK_ARBITERS)
        director:restart_timeline(RAMUH, ROUND_ARBITERS)
        local this = attempt
        D:after(ARBITERS_AFTER_TALK, function(d)
            if attempt == this then
                bringArbiters(d, ARBITER_SETS[math.random(#ARBITER_SETS)])
            end
        end)
    end
    if round == 3 and arbiters_out then
        if not invulnerable and arbiters_left > 0 and hp < AT_INVULNERABLE then
            shield(director, true)
        end
        if arbiters_left <= 0 and free() then
            round = 4
            talk(director, TALK_JUDGMENT)
            director:scale_action(ACTION_JUDGMENT, judgmentScale())
            director:restart_timeline(RAMUH, ROUND_JUDGMENT)
        end
    end
    if round == 5 and hp < AT_LAST_ARBITER and free() then
        round = 6
        talk(director, TALK_LAST_ARBITER)
        director:restart_timeline(RAMUH, ROUND_LAST_AGAIN)
        local this = attempt
        D:after(ARBITERS_AFTER_TALK, function(d)
            if attempt == this then
                bringArbiters(d, { LAST_ARBITER_AT[math.random(#LAST_ARBITER_AT)] }, true)
            end
        end)
    end
end

function onActorCast(director, layout_id, action_id, actor_id, x, y, z, target_id)
    D:cast(director, layout_id, action_id, actor_id, x, y, z, target_id)
    -- (Whom his 2280 is for has Terror from its landing, unless his lightning ends it: `freeTheFrightened`.)
    if layout_id == RAMUH and action_id == ACTION_TERROR and target_id ~= nil then
        frightened[target_id] = now() + CAST[ACTION_TERROR] + TERROR_SECONDS
    end
end

function onUpdate(director, health, player_health, info)
    D:update(director, health, player_health, info, function(d)
        rounds(d)
        orbsTaken(d)
        pairsHeld(d)
    end)
end

function onActorDeath(director, layout_id, position)
    if layout_id == ARBITER then
        arbiters_left = arbiters_left - 1
    else
        -- He fell mid-storm once (c121cda7): his helpers' five casts were cut with his own (ActorControl 15
        -- `[541, 1, the action, 1]` from each, 0.05 s after his), before they were let go.
        if layout_id == RAMUH then
            for _, helper in ipairs(D.helpers_of[RAMUH_BOSS.id] or {}) do
                director:stop_cast(helper, CAST_CUT_AT_DEATH)
            end
        end
        D:died(director, layout_id, position)
    end
end

-- He falls (three clears): talk 6204 in the same instant; 0.05 s after, his helpers let go (the framework's), the
-- orbs still lying hidden (106 `[7]`; three, none and one of them), a tied pair's line and Causality gone and Terror
-- off whoever had it (a36714ff's last pair and its last 2280); the arbiter of 30 % still standing went with the
-- helpers (twice). Surge Protection stays its time. Then the closing scene, done.
function theEnd(director)
    talk(director, TALK_DEATH)
    director:eobj_control(EOBJ_ORB, CONTROL_STATE, { STATE_HIDDEN }, true)
    director:delete_eobj(EOBJ_ORB, true)
    orbs = {}
    for _, tied in ipairs(pairs_tied) do
        untie(director, tied)
    end
    pairs_tied = {}
    for id, till in pairs(frightened) do
        if now() < till then
            director:lose_effect(id, STATUS_TERROR)
        end
    end
    frightened = {}
    director:despawn_bnpc(ARBITER)
    director:scale_action(ACTION_JUDGMENT)
    ramuh = nil
    director:play_cutscene(CUTSCENE_END, CUTSCENE_END_PARAMS)
    director:complete_duty()
end

-- Everyone down: as they're sent back the orbs go (106 `[7]`, then gone), his helpers are let go, and he, they and
-- the arbiters go and come back as at the start (retail spawned him and the twelve again 0.4 s after.) His fight is
-- forgotten (`D`), and the new one isn't pulled till he's there whole and after nobody.
function onPartyWipe(director)
    director:eobj_control(EOBJ_ORB, CONTROL_STATE, { STATE_HIDDEN }, true)
    director:delete_eobj(EOBJ_ORB, true)
    for _, tied in ipairs(pairs_tied) do
        untie(director, tied)
    end
    for _, helper in ipairs(D.helpers_of[RAMUH_BOSS.id] or {}) do
        director:release_bnpc(helper)
        director:despawn_bnpc(helper)
    end
    director:despawn_bnpc(RAMUH)
    director:despawn_bnpc(ARBITER)
    director:scale_action(ACTION_JUDGMENT)
    D:wipe(director)
    attempt = attempt + 1
    frightened = {}
    reset()
    waiting_for_new_ramuh = true
    bringRamuh(director)
end

-- No shortcuts in a trial.
function getDebugShortcut(id)
    return 0
end

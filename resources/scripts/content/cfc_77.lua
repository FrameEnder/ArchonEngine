-- The Striking Tree (Hard) (ContentFinderCondition 77, InstanceContent 20022, territory 374, director 0x80034E36): a
-- trial for a full party of eight, level 50, with Ramuh.
--
-- One retail run: Bob's Chronofoil capture a36714ff of 2026-12-15 (visit 0.3: a wipe, then a clear; two pulls of 196
-- and 273 s), `questkit chronofoil --battle` and the visit's packets. Numbers only. The game's Action, Status, EObj,
-- BNpcBase and InstanceContent sheets were read through the ControlPanel's harness the same day for what the
-- actions and statuses are. Connor's twelve captures (his CaptureState.json's list, the two unfinished ones read
-- too) end in the East Shroud with quest 3885 at sequence 5: none goes in. The one other capture of Ramuh is Bob's
-- 61a9a4f3 of the Extreme (duty 78, alone at level 87): other actions and numbers, the same talk, the same
-- arbiters' 2283, and what settles how his judgment grows (`JUDGMENT_*`.)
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
--     he can't be brought below 50 %: there he's invulnerable (775, his helpers too). As the last falls talk 6205
--     and his judgment (2279) on everyone: 1518 to 1719 where the longest-lived arbiter had landed four 2283 on
--     him, 31449 to 33573 where one had landed seven (the wipe.) 775 goes 2.84 s after it lands.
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
CONTROL_STATE = 106
STATE_HIDDEN = 7
STATUS_CONDUCTIVE = 512
CONDUCTIVE_SECONDS = 10.0
STATUS_SURGE = 517
SURGE_SECONDS = 55.0 -- 54.97 and 54.96
SURGE_AT = 3

-- Terror (2280's): gone as his 2274 or his helpers' 2277 or 2278 lands on its bearer (seven of seven; the four that
-- none landed on kept it its 40 s.)
STATUS_TERROR = 66
TERROR_SECONDS = 40.0
TERROR_ENDED_BY = { ACTION_SHOCK, ACTION_STORM_GROUND, ACTION_STORM_ON }

-- The arbiters: 0.26 and 0.40 s after talk 6201 (three), 0.44 after 6203 (one, the western); seen and targetable as
-- they spawn (no Appear), facing the middle. Where: the two pulls' three, each pull's 0.9 yalms off these the same
-- way (why isn't known.) Each: 2282 5.4 s after it came (5.27 to 5.75), 2283 on Ramuh 5.5 s after that cast began
-- (5.18 to 5.71), 2282 again 6.3 s after (6.29 to 6.84), and so on while it stands.
ARBITER_AT = { { 14.80, 74.95, 8.43 }, { 0.10, 74.95, -17.00 }, { -14.62, 74.95, 8.37 } }
ARBITERS_AFTER_TALK = 0.3
LAST_ARBITER_AFTER_TALK = 0.44
LAST_ARBITER_SPOT = 3
ACTION_BOLT = 2282
ACTION_SENTENCE = 2283
ARBITER_FIRST = 5.4
ARBITER_SENTENCE_AFTER = 5.5
ARBITER_BOLT_AFTER = 6.3
SENTENCE_CAST = 2.99

-- Invulnerable at half his health while an arbiter stands: status 775 on him and his twelve helpers at 49.86 %, gone
-- 2.84 s after his judgment landed (the Extreme's: 2.86.)
STATUS_INVULNERABLE = 775
INVULNERABLE_OFF_AFTER = 2.84
-- How much his judgment does goes by how many 2283 one arbiter has landed on him, the most of any (the rounds of
-- them, each arbiter's 11.8 s apart). Three fights: four rounds and nine 2283 in all, he never invulnerable: 1616
-- (his auto-attack did 1599); seven rounds and fifteen, he invulnerable from 50 %: 32752, 20.4 times that; the
-- Extreme's four rounds and seventeen from six arbiters, he invulnerable throughout: 982, less than his auto-attack
-- there (1690). So not how many in all, nor his being invulnerable. Between four rounds and seven nothing was seen:
-- the curve through the two (2.73 times a round) stands in, and four or fewer do the least seen.
JUDGMENT_ROUNDS_LEAST = 4
JUDGMENT_ROUNDS_MOST = 7
JUDGMENT_AT_MOST = 20.4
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
sentences = {}
orbs = {}
taken_spots = {}
conductive = {}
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
    sentences = {}
    orbs = {}
    taken_spots = {}
    conductive = {}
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
    table.insert(orbs, { at = at, number = number, spot = spot.index })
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

    local had = conductive[one.id]
    local stack = ((had ~= nil and now() < had.till) and had.stack or 0) + 1
    if stack >= SURGE_AT then
        conductive[one.id] = nil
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
        if tied ~= nil then
            for _, id in ipairs({ tied.first, tied.second }) do
                local one = member(id)
                if one ~= nil and not one.player then
                    toTheNearestOrb(director, one)
                end
            end
        end
    end
end

function toTheNearestOrb(director, one)
    local nearest, least = nil, nil
    for _, orb in ipairs(orbs) do
        if not orb.taken then
            local dx, dz = orb.at.x - one.x, orb.at.z - one.z
            local away = dx * dx + dz * dz
            if least == nil or away < least then
                nearest, least = orb, away
            end
        end
    end
    if nearest ~= nil then
        director:member_position(one.id, nearest.at.x, nearest.at.z, 1.5)
    end
end

-- ---- The arbiters ----

function bringArbiters(director, spots)
    arbiters_out = true
    for _, n in ipairs(spots) do
        local at = ARBITER_AT[n]
        local facing = math.atan(-at[1], -at[3])
        local id = director:spawn_bnpc(ARBITER, at[1], at[2], at[3], facing) or ARBITER
        director:hold_bnpc(id)
        director:focus_bnpc(id)
        arbiters_left = arbiters_left + 1
        arbiterCasts(director, id, attempt, ARBITER_FIRST, true)
    end
end

function arbiterCasts(director, id, this, seconds, bolt)
    D:after(seconds, function(d)
        if attempt ~= this or not alive(id) then
            return
        end
        if bolt then
            local at = some(standing(), 1)[1]
            if at ~= nil then
                d:actor_use_action(id, ACTION_BOLT, at.id)
            end
            arbiterCasts(d, id, this, ARBITER_SENTENCE_AFTER, false)
        else
            d:actor_use_action(id, ACTION_SENTENCE, ramuh)
            -- (Landed, if the arbiter still stands then, it's one more of its rounds: `judgmentScale`.)
            D:after(SENTENCE_CAST, function(d2)
                if attempt == this and alive(id) then
                    sentences[id] = (sentences[id] or 0) + 1
                end
            end)
            arbiterCasts(d, id, this, ARBITER_BOLT_AFTER, true)
        end
    end)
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

-- How much of his judgment's recorded amount it does now (`JUDGMENT_*`.)
function judgmentScale()
    local rounds = 0
    for _, landed in pairs(sentences) do
        rounds = math.max(rounds, landed)
    end
    if rounds <= JUDGMENT_ROUNDS_LEAST then
        return 1
    end
    local a_round = JUDGMENT_AT_MOST ^ (1 / (JUDGMENT_ROUNDS_MOST - JUDGMENT_ROUNDS_LEAST))
    return a_round ^ (rounds - JUDGMENT_ROUNDS_LEAST)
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
                bringArbiters(d, { 1, 2, 3 })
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
        D:after(LAST_ARBITER_AFTER_TALK, function(d)
            if attempt == this then
                bringArbiters(d, { LAST_ARBITER_SPOT })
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
        D:died(director, layout_id, position)
    end
end

-- He falls: talk 6204, the lines between the party gone, the closing scene, done.
function theEnd(director)
    talk(director, TALK_DEATH)
    for _, tied in ipairs(pairs_tied) do
        untie(director, tied)
    end
    pairs_tied = {}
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

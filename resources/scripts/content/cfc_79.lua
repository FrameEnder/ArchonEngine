-- The Akh Afah Amphitheatre (Hard) (ContentFinderCondition 79, InstanceContent 20024, territory 377, director
-- 0x80034E38): a trial for a full party of eight, level 50, with Shiva.
--
-- Three retail runs, one pull each, all clears (Bob's Chronofoil captures of 2026-12-24: d47efb6a, 159 s; 0053823a,
-- 136 s; 6064cd09, 158 s), read side by side with her health (`questkit chronofoil --battle`, the ledgers and the
-- visits' packets), and The Scrub's guide of the trial (his transcript, the same day) for what they didn't show.
-- Numbers only. "Three of three" and the like are of those pulls. What's a guess says so, and is listed in
-- docs/src/fork/known-issues.md. The game's sheets were read through the ControlPanel's harness for what the actions,
-- statuses and NPCs are.
--
-- Who's there (drop-in `territory_377.json`, all the director's): Shiva (base 3100, 305372 HP); nine helpers (3105),
-- eight (3106) and eight more that did nothing (3107), nobody seeing any; her four soldiers of ice (3104).
--
-- Her health moves her on, asked at each move she'd make next (`HEALTH`):
--   * Auto-attacks till 95 %, then a weapon till 85 %. Her staff (2453, status 527): Lockon 29 on four of the party and
--     6 yalms round each (2456). Her sword (2451, status 526): a cone at her tank (2454). Which is first is at random
--     (the guide's; the staff three times of three.)
--   * Five circles (2462), unless she's at 75 % already (one of three went without), and at 75 % the other weapon, till
--     65 %.
--   * Talk 7101: her four soldiers, 2461 (one more of status 443, for good), five auto-attacks and either weapon, kept
--     till 40 %.
--   * She vanishes; from the middle 2466 freezes everyone, and 4.93 s after, 2442 breaks it: the end if a soldier still
--     stood as she went (the guide's.) The edge of the floor is ice from then on: whoever touches it is held in it till
--     the ice is broken (the guide's.)
--   * 2461 again, eight circles one after another round the floor and a ninth in the middle, and the weapon she didn't
--     have with the soldiers. She fell there; it goes round again from 2461 (a guess: "before she repeats mechanics".)
-- A weapon is the same list of moves however long she keeps it (`MOVES`.) Each of her lines comes once a pull, with the
-- first of its action.

ENTRANCE_ROTATION = -3.1416 -- north, at her (the client's first position update, at (-0.257, 0, 17.605))

SHIVA = 4738615
SOLDIER = 4738618
CIRCLE_HELPER = 4738621
CIRCLE_HELPERS = 9
MARK_HELPER = 4772231
MARK_HELPERS = 8
IDLE_HELPER = 4772232
IDLE_HELPERS = 8
PRISON = 99377001 -- (no capture has it: a layout ID of our own)

NAME_SHIVA = 2994
TALK_MS = 3000
TALK_PULL = 7100
TALK_SOLDIERS = 7101
TALK_FREEZE = 7102
TALK_SHATTER = 7103
TALK_DEATH = 7104
YELL_SWORD = 2295
YELL_STAFF = 2296
YELL_CIRCLES = 2297
YELL_MIGHT = 2299

FLOOR = 0.0

-- ---- Her actions ----

ACTION_STAFF = 2453
ACTION_SWORD = 2451
ACTION_STAFF_MELTS = 3199
ACTION_SWORD_MELTS = 2452
ACTION_MARKS = 2455
ACTION_MARK = 2456
ACTION_CONE = 2454
ACTION_KNOCK = 2464
ACTION_BASH = 2465
ACTION_MIGHT = 2461
ACTION_CIRCLE = 2462
ACTION_FREEZE = 2466
ACTION_FREEZE_SHOWN = 3094
ACTION_SHATTER = 2442
ACTION_BURST = 2460

STATUS_STAFF = 527
STATUS_SWORD = 526
STATUS_FROZEN = 487

-- A weapon taken: ActorControl 31 with its model's numbers so long after. Melted: her status gone 1.02 s after and 31
-- `[0, 0, 112]` at 1.16 (three of three.)
CONTROL_MODEL = 31
WEAPONS = {
    staff = { take = ACTION_STAFF, yell = YELL_STAFF, model = { 5, 0, 116, 0 }, model_after = 3.1,
              melt = ACTION_STAFF_MELTS, status = STATUS_STAFF },
    sword = { take = ACTION_SWORD, yell = YELL_SWORD, model = { 4, 0, 113, 0 }, model_after = 2.81,
              melt = ACTION_SWORD_MELTS, status = STATUS_SWORD },
}
MODEL_BARE = { 0, 0, 112, 0 }
STATUS_GONE_AFTER = 1.02
MODEL_BARE_AFTER = 1.16

-- Lockon 29 over four of the party, never her tank (two of two); her 2455 0.09 s after; her helpers' 2456, the fifth to
-- the eighth, 0.18 to 0.76 s after, each put beside her (0.8 to 2.2 yalms off) as the markers come.
LOCKON_MARK = 29
MARKS_AFTER = 0.09
MARK_BY = { { 5, 0.6 }, { 6, 0.4 }, { 7, 0.2 }, { 8, 0.3 } }
MARK_BESIDE = 1.5

-- ---- Her health ----

-- Where each part ends, in percent. Seen: 95.4 to 96.4 one more auto-attack, 91.7 to 93.4 her first weapon; 81.4, 78.9
-- the circles, 76.3 to 74.4 none; 75.5 one more auto-attack, 72.5 to 74.4 her second weapon; 65.6 one more move, 65.0
-- to 62.5 her soldiers; 41.3, 40.6 and 40.1 one more auto-attack, 40.0 to 38.6 the freeze. The first weapon's 85 is a
-- guess from the others: it ended at 82.6, 76.3 and 81.4, each at the first chance.
HEALTH = { first = 95, first_ends = 85, second = 75, second_ends = 65, freeze = 40 }

NO_AUTO = 600.0
-- How long an auto-attack may wait for its target to be in reach before the next move.
SWING_WAITS = 1.5
AUTO_FIRST = 1.16
AUTO_EVERY = 3.13
LINE_BEFORE = 0.09
-- How fast she runs (ActorMove's 120), how far off her tank she stops, and how far from the middle she strays (6.4 at
-- the most in the three pulls) before her tank, a bot, brings her back.
RUNS_AT = 12.0
STOPS_AT = 4.5
STRAYS = 6.5
MIDDLE = { x = 0.0, z = 0.0 }

-- What she does with a weapon: { seconds since the move before (the first since she took it), the move, seconds till
-- the weapon melts if it goes after this one }. The same in every pull, whatever part it's in, to a few hundredths
-- where she needn't walk.
MOVES = {
    staff = {
        { 5.01, "marks", 7.34 }, { 6.22, "swing", 2.14 }, { 2.11, "swing", 2.14 }, { 2.1, "swing", 2.14 },
        { 3.14, "swing", 2.14 }, { 3.17, "burst", 3.17 }, { 3.13, "swing", 2.14 },
    },
    sword = {
        { 5.1, "cone", 3.17 }, { 3.12, "swing", 2.14 }, { 3.17, "knock", 3.17 }, { 3.12, "swing", 2.14 },
        { 2.1, "swing", 2.14 }, { 2.1, "swing", 2.14 }, { 2.14, "bash", 6.08 },
    },
}

-- From the first weapon's melting: whether the circles come; their line and her helpers put there; her timeline; their
-- casts; her next move.
CIRCLES_OR_NOT = 2.19
CIRCLES_LINE = 3.08
CIRCLES_TIMELINE = 3.17
CIRCLES_CAST = 4.2
CIRCLES_NEXT = 7.87
TIMELINE_CIRCLES = 3219
CIRCLE_LANDS = 4.98
CIRCLE_FROM_MIDDLE = 15.0
-- The middle's helper and the four round it, a quarter apart: north, south, east and west, or between them (one each.)
CIRCLE_MIDDLE_HELPER = 5
CIRCLE_ROUND_HELPERS = { 6, 7, 8, 9 }

-- The soldiers, from talk 7101, 1.07 s after the second weapon melts: she runs to the middle, turns south and calls
-- them from there (1.16 to 1.21 s after the melting, there within 0.9, 3211 at 2.10 to 2.19), and keeps so till they
-- come, 4.6 to 4.7 s after 3211; then she's after her tank again (three of three.) Each comes out of a crystal in its
-- corner:
-- { the crystal's EObj, x, z }.
SOLDIERS_AFTER = 1.07
SOLDIERS_FROM = { x = 0.0, y = 0.0, z = 0.0 }
SOLDIERS_FACING = 0.0
SOLDIERS_KEPT = 5.75
-- What of her run fits before her timeline; one from further off (not seen) puts everything after it back.
SOLDIERS_RUN = 0.55
SOLDIERS_TIMELINE = 1.08
TIMELINE_SOLDIERS = 3211
CRYSTALS_UP = 5.6
SOLDIERS_COME = 6.0
SOLDIERS_MIGHT = 6.8
SOLDIERS_AUTOS = { 12.12, 14.22, 16.33, 18.43, 20.53 }
SOLDIERS_WEAPON = 22.67
CORNERS = { { 2004351, -9.0, -9.0 }, { 2004350, -9.0, 9.0 }, { 2004349, 9.0, 9.0 }, { 2004240, 9.0, -9.0 } }

-- The freeze, from the melting before it: untargetable, her timeline; and from talk 7102 on (three of three.)
VANISHES = 1.07
TIMELINE_VANISHES = 140
VANISHES_TIMELINE = 1.16
FREEZE_AFTER = 3.22
FREEZE_CASTS = 0.09
FREEZE_LANDS = 9.06
FLOOR_FROZEN = 9.6
SHATTER_LINE = 13.89
SHATTER = 13.97
SHATTER_BACK = 19.0
FREEZE_TURNS = 11.6 -- (to her target: 2.53 to 2.6 s after 2466 lands)
EDGE_FROZEN = 16.56
TIMELINE_BACK = 141
BACK_TIMELINE = 19.1
BACK = 21.16
LAST_PART = 22.32
AWAY_FOR = 24.5 -- (from her vanishing till she's free to move)
-- 2442's damage with a soldier still standing as she vanished: the end of everyone.
SHATTER_IS_THE_END = 100.0

-- The last part, from its 2461: her timeline, the ring of circles, auto-attacks, her weapon (three of three.)
RING_TIMELINE = 5.19
RING_CAST = 6.22
RING_EVERY = 0.49
RING_PUT_BEFORE = 0.54
RING_AUTOS = { 10.87, 12.97, 15.07 }
LAST_WEAPON = 18.25
RING_RADIUS = 15.0
RING_HELPERS = { 6, 5, 4, 3, 2, 9, 8, 7 }
RING_MIDDLE_HELPER = 1
-- After its weapon, till it all comes again (not seen: a guess.)
AGAIN_AFTER_MELT = 5.0

-- ---- The arena ----

-- Its objects' states (ActorControl 413 `[state, animation]`). The crystals go as their soldiers fall.
EOBJ_FLOOR = 2004238
EOBJ_EDGE = 2004239
CRYSTAL_UP = { 4, 8 }
OBJECT_GONE = { 1, 2 }
FLOOR_WHITE = { 256, 512 }
FLOOR_ICE = { 4, 8 }
EDGE_ICE = { 4, 8 }
CONTROL_END = 409
DIRECTOR = 0x80034E38

BGM_START = 230
BGM_FROZEN = 1
BGM_LAST = 231

-- The ice round the edge. The party went as far as 19.8 yalms from the middle before it and no further than 17.8
-- after (nobody was caught): where it begins, how long until its boulder can be hit, and its health are guesses.
EDGE_RADIUS = 19.0
PRISON_AFTER = 1.5
PRISON_TIMELINE = 142
PRISON_APPEARS = 0.8
-- Where a bot is turned back, and to.
EDGE_KEEP_OFF = 17.5
EDGE_BACK_TO = 14.0

CAST_CUT_AT_DEATH = 541

-- The closing cutscene (scene 3: 642, then 1, 18, 0, 0: three of three. It was written down as 520 until 2026-12-25.)
CUTSCENE_END = 642
CUTSCENE_END_PARAMS = { 1, 18, 0, 0 }

-- ---- What the bots do ----

-- The marked four spread out: a spot each, twelve yalms out, off the middle where her tank and the rest are.
MARK_SPOTS = { { 8.5, 8.5 }, { -8.5, 8.5 }, { -8.5, -8.5 }, { 8.5, -8.5 } }
MARK_SPREAD_FOR = 3.6
-- Between the five circles, towards the floor's edge (the guide's four safe spots), this far from the middle: 11.4
-- yalms or more from each circle's.
SAFE_FROM_MIDDLE = 14.85
-- Her tank no further than it must: she's after them (retail's stood 10.7 out in the gap, and she 6.4.)
TANK_FROM_MIDDLE = 12.0
-- Out of her cone before it comes (it has no cast): behind her. (12 yalms by the sheet, 120
-- degrees by the guide.)
CONE_WARNING = 2.0
CONE_HALF = math.rad(75)
CONE_REACH = 15.0
CONE_BEHIND = 5.0

shiva = nil
first_weapon = "staff"
weapon = nil
last_weapon = "sword"
said = {}
attempt = 1
soldiers = {}
soldiers_left = 0
marks_helpers = {}
idle_helpers = {}
edge_ice = false
prisons = {}
prisoners = {}
tank_told = 0 -- (the clock till which her tank has a spot to keep to)

DUNGEON = Dungeon.new()
D = DUNGEON

-- Shiva (`D`): brought by the script (at the start and after a wipe), with no room of her own; pulled with her line;
-- her helpers held where they stand; her fall ends the duty.
SHIVA_BOSS = D:boss({ id = 1, layout = SHIVA, middle = { x = 5.305, y = 0.0, z = -4.939 },
    helpers = { layout = CIRCLE_HELPER, count = CIRCLE_HELPERS, release = true }, comes_later = true,
    eobjs_at_setup = false, bgm = false, last = true,
    talker = { name = NAME_SHIVA, pull = TALK_PULL, ms = TALK_MS },
    on_pull = function(d) opening(d) end,
    on_death = function(d) theEnd(d) end })

function bringHeld(director, layout, count)
    local list = {}
    for i = 1, count do
        list[i] = director:spawn_bnpc(layout) or layout
        director:hold_bnpc(list[i])
    end
    return list
end

function bringShiva(director)
    shiva = director:spawn_bnpc(SHIVA) or SHIVA
    D:bringHelpers(director, SHIVA_BOSS)
    marks_helpers = bringHeld(director, MARK_HELPER, MARK_HELPERS)
    idle_helpers = bringHeld(director, IDLE_HELPER, IDLE_HELPERS)
end

function reset()
    weapon = nil
    said = {}
    soldiers = {}
    soldiers_left = 0
    edge_ice = false
    prisons = {}
    prisoners = {}
    tank_told = 0
end

function onSetup(director)
    director:set_sequence(1)
    reset()
    bringShiva(director)
end

-- ---- Small things ----

function talk(director, text)
    director:battle_talk(SHIVA, NAME_SHIVA, text, 0, TALK_MS)
end

function fighting()
    return D.fight == SHIVA_BOSS.id
end

-- Rows of { seconds from now, function(director) }, while she's fought.
function play(director, rows)
    D:schedule(director, rows, fighting, function(d, row) row[2](d) end)
end

function uses(action, target)
    return function(d) d:actor_use_action(shiva, action, target or shiva) end
end

function acts(timeline)
    return function(d) d:play_action_timeline(SHIVA, timeline) end
end

-- A line of hers, the first time she has it in a pull: the pull without the five circles had theirs at the ring.
function says(line)
    return function(d)
        if not said[line] then
            said[line] = true
            d:yell(SHIVA, line)
        end
    end
end

-- Her health, in percent.
function health()
    local it = D.info and D.info[SHIVA]
    if it == nil or it.hp == nil or (it.max_hp or 0) <= 0 then
        return 100.0
    end
    return it.hp * 100.0 / it.max_hp
end

-- One auto-attack now, and none after it till the next (her clock has none of its own here.)
function swing(director)
    director:auto_attack_in(SHIVA, 0.0)
    play(director, { { SWING_WAITS, function(d) d:auto_attack_in(SHIVA, NO_AUTO) end } })
end

function swings(director, times)
    local rows = {}
    for i, at in ipairs(times) do
        rows[i] = { at, swing }
    end
    play(director, rows)
end

-- Auto-attacks from `first` seconds on till she's at `below` percent, and then `after` in the next one's place.
function swingsTill(director, first, below, after)
    play(director, { { first, function(d)
        if health() <= below then
            after(d)
        else
            swing(d)
            swingsTill(d, AUTO_EVERY, below, after)
        end
    end } })
end

function standing()
    local list = {}
    for _, one in ipairs(D.party) do
        if one.id ~= nil and (one.hp == nil or one.hp > 0) then
            table.insert(list, one)
        end
    end
    return list
end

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

function fromMiddle(one)
    return math.sqrt((one.x or 0) ^ 2 + (one.z or 0) ^ 2)
end

function apart(one, spot)
    return math.sqrt((one.x - spot[1]) ^ 2 + (one.z - spot[2]) ^ 2)
end

function herTarget()
    local it = D.info and D.info[SHIVA]
    return it and it.target_id
end

-- Her tank has a spot of its own for so long: it isn't sent to bring her back meanwhile.
function tellsTank(seconds)
    tank_told = math.max(tank_told, D.clock + seconds)
end

function everyone(spot, tank)
    return { tank = tank or spot, healer = spot, melee = spot, ranged = spot, dps = spot, dps2 = spot }
end

function other(kind)
    return kind == "staff" and "sword" or "staff"
end

function either()
    return math.random(2) == 1 and "staff" or "sword"
end

-- ---- Her weapons ----

function take(director, kind)
    local it = WEAPONS[kind]
    weapon = kind
    director:actor_use_action(shiva, it.take, shiva)
    play(director, { { it.model_after, function(d) d:bnpc_control(SHIVA, CONTROL_MODEL, it.model) end } })
end

function melt(director)
    local it = WEAPONS[weapon]
    if it == nil then
        return
    end
    weapon = nil
    director:actor_use_action(shiva, it.melt, shiva)
    play(director, {
        { STATUS_GONE_AFTER, function(d) d:lose_effect(shiva, it.status) end },
        { MODEL_BARE_AFTER, function(d) d:bnpc_control(SHIVA, CONTROL_MODEL, MODEL_BARE) end },
    })
end

MOVE = {
    swing = swing,
    marks = function(d) marks(d) end,
    cone = uses(ACTION_CONE),
    knock = uses(ACTION_KNOCK),
    burst = uses(ACTION_BURST),
    bash = uses(ACTION_BASH),
}

-- A weapon taken and its moves in turn, till she's at `below` percent (round again if they run out first), or once
-- through without one: it melts then, and `after`.
function keep(director, kind, below, after)
    take(director, kind)
    move(director, kind, 1, MOVES[kind][1][1], below, after)
end

function move(director, kind, i, wait, below, after)
    local it = MOVES[kind][i]
    if it[2] == "cone" then
        play(director, { { math.max(wait - CONE_WARNING, 0.0), outOfTheCone } })
    end
    play(director, { { wait, function(d)
        MOVE[it[2]](d)
        local last = i == #MOVES[kind]
        local then_ = last and 1 or i + 1
        local next_after = MOVES[kind][then_][1]
        local asks = math.min(next_after, it[3])
        play(d, { { asks, function(d2)
            if (below ~= nil and health() <= below) or (below == nil and last) then
                play(d2, { { it[3] - asks, function(d3)
                    melt(d3)
                    after(d3)
                end } })
            else
                move(d2, kind, then_, next_after - asks, below, after)
            end
        end } })
    end } })
end

-- A weapon after its line.
function weaponNow(director, kind, below, after)
    says(WEAPONS[kind].yell)(director)
    play(director, { { LINE_BEFORE, function(d) keep(d, kind, below, after) end } })
end

-- Four of the party marked, not her tank, and struck where they are then.
function marks(director)
    local tank = herTarget()
    local others = {}
    for _, one in ipairs(standing()) do
        if one.id ~= tank then
            table.insert(others, one)
        end
    end
    local marked = some(others, #MARK_BY)
    local her = D.info and D.info[SHIVA] or {}
    local rows = { { MARKS_AFTER, uses(ACTION_MARKS) } }
    for i, one in ipairs(marked) do
        local helper = marks_helpers[MARK_BY[i][1]]
        D:lockon(director, one.id, LOCKON_MARK)
        if helper ~= nil then
            local angle = math.random() * 2 * math.pi
            director:warp_bnpc(helper, (her.x or 0) + MARK_BESIDE * math.sin(angle), FLOOR,
                (her.z or 0) + MARK_BESIDE * math.cos(angle), 0.0)
            table.insert(rows, { MARK_BY[i][2], function(d)
                d:actor_use_action(helper, ACTION_MARK, one.id)
            end })
        end
    end
    play(director, rows)
    spread(director, marked)
end

-- The marked bots each to a spot of its own, the nearest left, none where a marked player is.
function spread(director, marked)
    local open = {}
    for _, spot in ipairs(MARK_SPOTS) do
        table.insert(open, spot)
    end
    local function nearest(one)
        local best
        for i, spot in ipairs(open) do
            if best == nil or apart(one, spot) < apart(one, open[best]) then
                best = i
            end
        end
        return best
    end
    for _, one in ipairs(marked) do
        if one.player and one.x ~= nil then
            table.remove(open, nearest(one))
        end
    end
    for _, one in ipairs(marked) do
        if not one.player and one.x ~= nil and #open > 0 then
            local spot = table.remove(open, nearest(one))
            director:member_position(one.id, spot[1], spot[2], MARK_SPREAD_FOR)
        end
    end
end

-- Any bot but her tank standing where the cone will go: behind her.
function outOfTheCone(director)
    local her = D.info and D.info[SHIVA]
    local tank
    for _, one in ipairs(standing()) do
        if one.id == herTarget() then
            tank = one
        end
    end
    if her == nil or her.x == nil or tank == nil or tank.x == nil then
        return
    end
    local facing = math.atan(tank.x - her.x, tank.z - her.z)
    for _, one in ipairs(standing()) do
        if not one.player and one.id ~= tank.id and one.x ~= nil then
            local dx, dz = one.x - her.x, one.z - her.z
            local off = math.abs((math.atan(dx, dz) - facing + math.pi) % (2 * math.pi) - math.pi)
            if off < CONE_HALF and dx * dx + dz * dz < CONE_REACH * CONE_REACH then
                director:member_position(one.id, her.x - CONE_BEHIND * math.sin(facing),
                    her.z - CONE_BEHIND * math.cos(facing), CONE_WARNING + 0.5)
            end
        end
    end
end

-- ---- The parts ----

function opening(director)
    first_weapon = either()
    director:auto_attack_in(SHIVA, NO_AUTO)
    swingsTill(director, AUTO_FIRST, HEALTH.first, function(d)
        weaponNow(d, first_weapon, HEALTH.first_ends, afterFirst)
    end)
end

function afterFirst(director)
    play(director, { { CIRCLES_OR_NOT, function(d)
        if health() <= HEALTH.second then
            secondWeapon(d)
        else
            circles(d)
        end
    end } })
end

function secondWeapon(director)
    weaponNow(director, other(first_weapon), HEALTH.second_ends, function(d)
        play(d, { { SOLDIERS_AFTER, soldiersPart } })
    end)
end

function helper(n)
    return (D.helpers_of[SHIVA_BOSS.id] or {})[n]
end

function put(director, n, x, z)
    local it = helper(n)
    if it ~= nil then
        -- (Facing the middle, as retail's did.)
        local facing = (x == 0 and z == 0) and 0.0 or math.atan(-x, -z)
        director:warp_bnpc(it, x, FLOOR, z, facing)
    end
end

-- The five circles, `turned` 0 for north, south, east and west, 45 for between them (from CIRCLES_OR_NOT on.)
function circleSpots(turned)
    local spots = { { CIRCLE_MIDDLE_HELPER, 0.0, 0.0 } }
    for i, by in ipairs(CIRCLE_ROUND_HELPERS) do
        local x, z = quarter(i, turned, CIRCLE_FROM_MIDDLE)
        table.insert(spots, { by, x, z })
    end
    return spots
end

function quarter(i, turned, out)
    local angle = math.rad(i * 90 + turned)
    return out * math.sin(angle), out * math.cos(angle)
end

function circles(director)
    local turned = math.random(2) == 1 and 0 or 45
    local spots = circleSpots(turned)
    play(director, {
        { CIRCLES_LINE - CIRCLES_OR_NOT, function(d)
            says(YELL_CIRCLES)(d)
            for _, circle in ipairs(spots) do
                put(d, circle[1], circle[2], circle[3])
            end
        end },
        { CIRCLES_TIMELINE - CIRCLES_OR_NOT, acts(TIMELINE_CIRCLES) },
        { CIRCLES_CAST - CIRCLES_OR_NOT, function(d)
            for _, circle in ipairs(spots) do
                if helper(circle[1]) ~= nil then
                    d:actor_use_action(helper(circle[1]), ACTION_CIRCLE)
                end
            end
            between(d, turned)
        end },
    })
    swingsTill(director, CIRCLES_NEXT - CIRCLES_OR_NOT, HEALTH.second, secondWeapon)
end

-- The bots each to the nearest safe spot, an eighth round from the circles.
function between(director, turned)
    local tank = herTarget()
    tellsTank(CIRCLE_LANDS + 0.1)
    for _, one in ipairs(standing()) do
        if not one.player and one.x ~= nil then
            local best
            for i = 1, 4 do
                local x, z = quarter(i, turned + 45, one.id == tank and TANK_FROM_MIDDLE or SAFE_FROM_MIDDLE)
                if best == nil or apart(one, { x, z }) < apart(one, best) then
                    best = { x, z }
                end
            end
            director:member_position(one.id, best[1], best[2], CIRCLE_LANDS + 0.1)
        end
    end
end

function soldiersPart(director)
    talk(director, TALK_SOLDIERS)
    local late = math.max(D:goesTo(director, SHIVA, SOLDIERS_FROM, SOLDIERS_FACING, RUNS_AT, SOLDIERS_KEPT)
        - SOLDIERS_RUN, 0.0)
    -- (Her tank, a bot, waits for her on the far side from the party's way in.)
    local tank = D:foughtBy(SHIVA)
    tellsTank(SOLDIERS_KEPT)
    if tank ~= nil and not tank.player then
        director:member_position(tank.id, 0.0, -STOPS_AT, SOLDIERS_KEPT)
    end
    if late > 0 then
        play(director, { { late, soldiersCalled } })
    else
        soldiersCalled(director)
    end
end

function soldiersCalled(director)
    swings(director, SOLDIERS_AUTOS)
    play(director, {
        { SOLDIERS_TIMELINE, acts(TIMELINE_SOLDIERS) },
        { CRYSTALS_UP, function(d)
            for _, corner in ipairs(CORNERS) do
                d:eobj_timeline(corner[1], CRYSTAL_UP)
            end
        end },
        { SOLDIERS_COME, bringSoldiers },
        { SOLDIERS_MIGHT - LINE_BEFORE, says(YELL_MIGHT) },
        { SOLDIERS_MIGHT, uses(ACTION_MIGHT) },
        { SOLDIERS_WEAPON, function(d)
            local kind = either()
            last_weapon = other(kind)
            keep(d, kind, HEALTH.freeze, freeze)
        end },
    })
end

function bringSoldiers(director)
    for _, corner in ipairs(CORNERS) do
        local x, z = corner[2], corner[3]
        local id = director:spawn_bnpc(SOLDIER, x, FLOOR, z, math.atan(-x, -z)) or SOLDIER
        director:join_fight(id, SHIVA)
        table.insert(soldiers, { id = id, crystal = corner[1] })
        soldiers_left = soldiers_left + 1
    end
    focusSoldier(director)
end

-- The party's bots on one soldier at a time.
function focusSoldier(director)
    for _, soldier in ipairs(soldiers) do
        if not soldier.fell then
            director:focus_bnpc(soldier.id)
            return
        end
    end
end

-- A soldier falls: its crystal goes (0.05 s after, twelve of twelve), and the party's bots are on the next. (Told by
-- its death. Until 2026-12-25 this waited for one listed with no health, and the server lists only the living: no crystal
-- ever went, the bots weren't sent on, and the last soldier still stood as she vanished, which ended Bob's party.)
function soldierFell(director, id)
    for _, soldier in ipairs(soldiers) do
        if soldier.id == id and not soldier.fell then
            soldier.fell = true
            soldiers_left = soldiers_left - 1
            director:eobj_timeline(soldier.crystal, OBJECT_GONE)
            focusSoldier(director)
        end
    end
end

-- ---- The freeze ----

function vanish(director, gone)
    director:set_targetable(SHIVA, not gone)
    director:set_invulnerable(SHIVA, gone)
end

function freeze(director)
    local this = attempt
    local failed = false
    play(director, {
        { VANISHES, function(d)
            failed = soldiers_left > 0
            vanish(d, true)
            d:busy_bnpc(SHIVA, AWAY_FOR)
            tellsTank(AWAY_FOR)
            -- In at the middle, off the floor's edge.
            d:party_positions(everyone({ 0.0, 1.5 }), FREEZE_AFTER - VANISHES + FREEZE_LANDS, true)
        end },
        { VANISHES_TIMELINE, acts(TIMELINE_VANISHES) },
        { FREEZE_AFTER, function(d)
            talk(d, TALK_FREEZE)
            d:warp_bnpc(SHIVA, 0.0, FLOOR, 0.0, 0.0)
            local with = marks_helpers[MARK_HELPERS]
            if with ~= nil then
                d:warp_bnpc(with, 0.0, FLOOR, 0.0, 0.0)
            end
            play(d, {
                { FREEZE_CASTS, function(d2)
                    uses(ACTION_FREEZE)(d2)
                    if with ~= nil then
                        d2:actor_use_action(with, ACTION_FREEZE_SHOWN)
                    end
                end },
                { FLOOR_FROZEN, function(d2)
                    d2:eobj_timeline(EOBJ_FLOOR, FLOOR_WHITE)
                    D:music(d2, BGM_FROZEN)
                end },
                { FREEZE_TURNS, function(d2)
                    local spot = whereHerTargetIs()
                    if spot ~= nil then
                        d2:move_bnpc(SHIVA, 0.0, FLOOR, 0.0, math.atan(spot.x, spot.z), RUNS_AT * 10)
                    end
                end },
                { SHATTER_LINE, function(d2) talk(d2, TALK_SHATTER) end },
                { SHATTER, function(d2)
                    if failed then
                        d2:scale_action(ACTION_SHATTER, SHATTER_IS_THE_END)
                    end
                    shatter(d2)
                end },
                { EDGE_FROZEN - 0.5, function(d2) d2:scale_action(ACTION_SHATTER) end },
                { EDGE_FROZEN, function(d2)
                    d2:eobj_timeline(EOBJ_FLOOR, FLOOR_ICE)
                    d2:eobj_timeline(EOBJ_EDGE, EDGE_ICE)
                    D:music(d2, BGM_LAST)
                    edge_ice = attempt == this
                end },
                -- (Back onto where her tank stands: (0.23, -6.14), (1.59, -5.0) and, the tank on the move,
                -- (0.06, -0.01); facing as they do, as she faced as the other did for 2442.)
                { SHATTER_BACK, function(d2)
                    local spot = whereHerTargetIs() or MIDDLE
                    d2:warp_bnpc(SHIVA, spot.x, FLOOR, spot.z, spot.rotation or 0.0)
                end },
                { BACK_TIMELINE, acts(TIMELINE_BACK) },
                { BACK, function(d2) vanish(d2, false) end },
                { LAST_PART, lastPart },
            })
        end },
    })
end

-- Whoever she's after, where they stand.
function whereHerTargetIs()
    local one = D:foughtBy(SHIVA)
    return one ~= nil and one.x ~= nil and one or nil
end

-- 2442 from where one of the party stands, at them, and on everyone. Whom isn't known: a healer, a melee and a healer,
-- the nearest to the middle twice and not the third time.
function shatter(director)
    local at = some(standing(), 1)[1]
    if at == nil or at.x == nil then
        return
    end
    director:warp_bnpc(SHIVA, at.x, FLOOR, at.z, at.rotation or 0.0)
    director:actor_use_action(shiva, ACTION_SHATTER, at.id)
end

-- ---- The last part, over and over ----

-- The `n`th of the ring's eight spots, from `start` and on clockwise, as it went three times of three
-- (from the southeast, the north and the northwest.)
function ringSpot(start, n, out)
    local angle = math.rad((start - (n - 1)) * 45)
    out = out or RING_RADIUS
    return { out * math.sin(angle), out * math.cos(angle) }
end

function lastPart(director)
    uses(ACTION_MIGHT)(director)
    swings(director, RING_AUTOS)
    local start = math.random(8)
    local rows = {
        { RING_TIMELINE - LINE_BEFORE, says(YELL_CIRCLES) },
        { RING_TIMELINE, acts(TIMELINE_CIRCLES) },
    }
    for n = 1, #RING_HELPERS + 1 do
        local by, spot = RING_HELPERS[n], nil
        if by == nil then
            by, spot = RING_MIDDLE_HELPER, { 0.0, 0.0 }
        else
            spot = ringSpot(start, n)
        end
        local at = RING_CAST + (n - 1) * RING_EVERY
        table.insert(rows, { at - RING_PUT_BEFORE, function(d) put(d, by, spot[1], spot[2]) end })
        table.insert(rows, { at, function(d)
            if helper(by) ~= nil then
                d:actor_use_action(helper(by), ACTION_CIRCLE)
            end
        end })
    end
    -- The bots stand where the last of the eight will land, and once the first has landed go where it did (the
    -- guide's.)
    local first_landed = RING_CAST + CIRCLE_LANDS + 0.1
    local last_landed = RING_CAST + #RING_HELPERS * RING_EVERY + CIRCLE_LANDS + 0.2
    table.insert(rows, { RING_TIMELINE, function(d)
        tellsTank(last_landed - RING_TIMELINE)
        d:party_positions(everyone(ringSpot(start, #RING_HELPERS), ringSpot(start, #RING_HELPERS, TANK_FROM_MIDDLE)),
            first_landed - RING_TIMELINE, true)
    end })
    table.insert(rows, { first_landed, function(d)
        d:party_positions(everyone(ringSpot(start, 1), ringSpot(start, 1, TANK_FROM_MIDDLE)),
            last_landed - first_landed, true)
    end })
    table.insert(rows, { LAST_WEAPON, function(d)
        keep(d, last_weapon, nil, function(d2)
            last_weapon = other(last_weapon)
            play(d2, { { AGAIN_AFTER_MELT, lastPart } })
        end)
    end })
    play(director, rows)
end

-- ---- The ice round the edge ----

function edge(director)
    if not edge_ice then
        return
    end
    for _, one in ipairs(standing()) do
        if one.x ~= nil and not prisoners[one.id] then
            local out = fromMiddle(one)
            if out > EDGE_RADIUS then
                imprison(director, one)
            elseif out > EDGE_KEEP_OFF and not one.player then
                director:member_position(one.id, one.x / out * EDGE_BACK_TO, one.z / out * EDGE_BACK_TO, 1.5)
            end
        end
    end
    -- One of them fallen in it: the ice goes.
    for i = #prisons, 1, -1 do
        local held = prisons[i]
        local up = false
        for _, one in ipairs(standing()) do
            up = up or one.id == held.prisoner
        end
        if not up then
            director:despawn_bnpc(held.id)
            prisoners[held.prisoner] = nil
            table.remove(prisons, i)
        end
    end
end

function imprison(director, one)
    prisoners[one.id] = true
    director:gain_effect(one.id, STATUS_FROZEN, 1, 0)
    local at = { x = one.x, y = one.y or FLOOR, z = one.z }
    play(director, { { PRISON_AFTER, function(d)
        local id = d:spawn_bnpc(PRISON, at.x, at.y, at.z, 0.0) or PRISON
        d:hold_bnpc(id)
        d:appear_bnpc(id, PRISON_TIMELINE, PRISON_APPEARS)
        d:focus_bnpc(id)
        table.insert(prisons, { id = id, prisoner = one.id, at = at })
    end } })
end

-- The one that broke: the nearest to where it fell.
function prisonBroken(director, position)
    local best
    for i, held in ipairs(prisons) do
        held.away = (held.at.x - position.x) ^ 2 + (held.at.z - position.z) ^ 2
        if best == nil or held.away < prisons[best].away then
            best = i
        end
    end
    if best ~= nil then
        local held = table.remove(prisons, best)
        prisoners[held.prisoner] = nil
        director:lose_effect(held.prisoner, STATUS_FROZEN)
    end
end

function freeEveryone(director)
    for id in pairs(prisoners) do
        director:lose_effect(id, STATUS_FROZEN)
    end
    director:despawn_bnpc(PRISON)
    prisons = {}
    prisoners = {}
end

-- ---- The duty ----

function onActorCast(director, layout_id, action_id, actor_id, x, y, z, target_id)
    D:cast(director, layout_id, action_id, actor_id, x, y, z, target_id)
end

function onUpdate(director, health, player_health, info)
    D:update(director, health, player_health, info, function(d)
        if fighting() then
            edge(d)
            if D.clock >= tank_told then
                D:bringsBack(d, SHIVA, MIDDLE, STRAYS, STOPS_AT)
            end
        end
    end)
end

function onActorDeath(director, layout_id, position, actor_id)
    if layout_id == SOLDIER then
        soldierFell(director, actor_id)
    elseif layout_id == PRISON then
        prisonBroken(director, position)
    else
        if layout_id == SHIVA then
            stopHelpers(director)
        end
        D:died(director, layout_id, position)
    end
end

function allHelpers()
    local all = {}
    for _, list in ipairs({ D.helpers_of[SHIVA_BOSS.id] or {}, marks_helpers, idle_helpers }) do
        for _, id in ipairs(list) do
            table.insert(all, id)
        end
    end
    return all
end

function stopHelpers(director)
    for _, id in ipairs(allHelpers()) do
        director:stop_cast(id, CAST_CUT_AT_DEATH)
    end
end

-- She falls: talk 7104 and the closing scene in the same instant, the edge's ice gone, ActorControl 409 from the floor
-- and the crystals, the helpers let go (0.05 s) and taken away (0.4 s; the framework's go with her.)
function theEnd(director)
    talk(director, TALK_DEATH)
    freeEveryone(director)
    for _, list in ipairs({ marks_helpers, idle_helpers }) do
        for _, id in ipairs(list) do
            if list == marks_helpers then
                director:release_bnpc(id)
            end
            director:despawn_bnpc(id)
        end
    end
    director:despawn_bnpc(SOLDIER)
    director:eobj_timeline(EOBJ_EDGE, OBJECT_GONE)
    director:eobj_control(EOBJ_FLOOR, CONTROL_END, { 4, DIRECTOR })
    for _, corner in ipairs(CORNERS) do
        director:eobj_control(corner[1], CONTROL_END, { 1, DIRECTOR })
    end
    director:party_positions(nil)
    edge_ice = false
    shiva = nil
    director:play_cutscene(CUTSCENE_END, CUTSCENE_END_PARAMS)
    director:complete_duty()
end

-- Everyone down: as they're sent back everything of hers goes, the floor, its edge and the crystals are as they were
-- (how retail sets them back wasn't seen), the first music plays, and she and her helpers come as at the start.
function onPartyWipe(director)
    stopHelpers(director)
    freeEveryone(director)
    for _, id in ipairs(allHelpers()) do
        director:release_bnpc(id)
        director:despawn_bnpc(id)
    end
    director:despawn_bnpc(SOLDIER)
    director:despawn_bnpc(SHIVA)
    for _, corner in ipairs(CORNERS) do
        director:eobj_timeline(corner[1], OBJECT_GONE)
    end
    director:eobj_timeline(EOBJ_FLOOR, OBJECT_GONE)
    director:eobj_timeline(EOBJ_EDGE, OBJECT_GONE)
    director:party_positions(nil)
    director:scale_action(ACTION_SHATTER)
    D:music(director, BGM_START)
    D:wipe(director)
    attempt = attempt + 1
    reset()
    bringShiva(director)
end

-- No shortcuts in a trial.
function getDebugShortcut(id)
    return 0
end

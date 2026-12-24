-- The Akh Afah Amphitheatre (Hard) (ContentFinderCondition 79, InstanceContent 20024, territory 377, director
-- 0x80034E38): a trial for a full party of eight, level 50, with Shiva.
--
-- One retail run, one pull, a clear in 159 s (Bob's Chronofoil capture d47efb6a of 2026-12-24; `questkit chronofoil
-- --battle`, the ledger and the visit's packets), and The Scrub's guide of the trial (his transcript, the same day) for
-- what it didn't show. Numbers only. Every time below is that one pull's; what's a guess says so, and is listed in
-- docs/src/fork/known-issues.md. The game's sheets were read through the ControlPanel's harness for what the actions,
-- statuses and NPCs are.
--
-- Who's there (drop-in `territory_377.json`, all the director's): Shiva (base 3100, 305372 HP); nine helpers (3105),
-- eight (3106) and eight more that did nothing (3107), nobody seeing any; her four soldiers of ice (3104).
--
-- The fight is one clock from the pull (talk 7100), each part begun where the one before it ends:
--   * Three auto-attacks, then one weapon, five circles (2462), then the other weapon. Her staff (2453, status 527):
--     Lockon 29 on four of the party and 6 yalms round each (2456). Her sword (2451, status 526): a cone at her tank
--     (2454). Which is first is at random (the guide's; the staff in the capture.)
--   * Talk 7101: her four soldiers, 2461 (one more of status 443, for good), and a weapon for 21 s: the staff's marks
--     again, or the sword's cone and 2464 on everyone (seen after the freeze.)
--   * She vanishes. A soldier still standing: 2460, the end (the guide's.) Else from the middle 2466 freezes everyone,
--     and 4.93 s after, 2442 breaks it. The edge of the floor is ice from then on: whoever touches it is held in it
--     till the ice is broken (the guide's.)
--   * 2461 again, eight circles one after another round the floor and a ninth in the middle, and a weapon for 21 s.
--     She fell there; it goes round again from 2461 (a guess: "before she repeats mechanics".)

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
ACTION_END = 2460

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

-- ---- The clock ----

FIRST_WEAPON = 10.53
OPENING_AUTOS = { 1.16, 4.29, 7.41 }
NO_AUTO = 600.0

-- From a melting: the five circles' line, her helpers put there, her timeline, their casts, an auto-attack, the next.
CIRCLES_LINE = 3.08
CIRCLES_TIMELINE = 3.17
CIRCLES_CAST = 4.19
CIRCLES_AUTOS = { 8.84 }
SECOND_WEAPON = 11.96
TIMELINE_CIRCLES = 3219
CIRCLE_LANDS = 4.98
-- { helper, x, z }
CIRCLES = { { 5, 0.0, 0.0 }, { 6, -15.0, 0.0 }, { 7, 0.0, 15.0 }, { 8, 15.0, 0.0 }, { 9, 0.0, -15.0 } }

-- The soldiers, from talk 7101, 1.07 s after the second weapon melts (her health at 63.8 % then: whether that has any
-- part in it, one pull doesn't say.) Each comes out of a crystal in its corner: { the crystal's EObj, x, z }.
SOLDIERS_AFTER = 1.07
SOLDIERS_TIMELINE = 1.12
TIMELINE_SOLDIERS = 3211
CRYSTALS_UP = 5.67
SOLDIERS_COME = 5.94
MIGHT_LINE = 7.1
SOLDIERS_MIGHT = 7.19
SOLDIERS_AUTOS = { 12.47, 14.61, 16.71, 18.81, 20.91 }
SOLDIERS_WEAPON = 23.05
CORNERS = { { 2004351, -9.0, -9.0 }, { 2004350, -9.0, 9.0 }, { 2004349, 9.0, 9.0 }, { 2004240, 9.0, -9.0 } }

-- A weapon kept 21.2 s, from her taking it: the staff's as it went with the soldiers, the sword's as it went after the
-- freeze. The soldiers' ends as it melts; the other with 2465 if it's the sword (she fell in its cast.)
LONG_WEAPON = 21.2
STAFF_MARKS = 5.0
STAFF_AUTOS = { 11.7, 13.84, 15.93, 19.06 }
SWORD_CONE = 5.27
SWORD_AUTOS = { 8.39 }
SWORD_KNOCK = 11.56
SWORD_AUTOS_AFTER = { 14.86, 16.96, 19.06 }

-- The freeze, from the melting before it: untargetable, her timeline; and from talk 7102, 2.11 s on.
VANISHES = 1.07
TIMELINE_VANISHES = 140
VANISHES_TIMELINE = 1.16
FREEZE_AFTER = 3.18
FREEZE_CASTS = 0.12
FREEZE_LANDS = 9.08
FLOOR_FROZEN = 9.61
SHATTER_LINE = 13.92
SHATTER = 14.01
SHATTER_BACK = 19.03
EDGE_FROZEN = 16.59
TIMELINE_BACK = 141
BACK_TIMELINE = 19.13
BACK = 21.19
LAST_PART = 22.35
AWAY_FOR = 24.5 -- (from her vanishing till she's free to move)

-- The last part, from its 2461: her timeline, the ring of circles, auto-attacks, her weapon.
RING_TIMELINE = 5.18
RING_CAST = 6.21
RING_EVERY = 0.49
RING_PUT_BEFORE = 0.54
RING_AUTOS = { 10.84, 12.93, 15.39 }
LAST_WEAPON = 18.56
RING_RADIUS = 15.0
RING_HELPERS = { 6, 5, 4, 3, 2, 9, 8, 7 }
RING_MIDDLE_HELPER = 1
-- After it, till it all comes again (none of this was seen: guesses.)
BASH_LANDS = 2.98
MELTS_AFTER_BASH = 3.1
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

-- The closing cutscene (scene 3: 520, then 1, 18, 0, 0, as retail sent it.)
CUTSCENE_END = 520
CUTSCENE_END_PARAMS = { 1, 18, 0, 0 }

-- ---- What the bots do ----

-- The marked four spread out: a spot each, twelve yalms out, off the middle where her tank and the rest are.
MARK_SPOTS = { { 8.5, 8.5 }, { -8.5, 8.5 }, { -8.5, -8.5 }, { 8.5, -8.5 } }
MARK_SPREAD_FOR = 3.6
-- Between the five circles, towards the floor's edge (the guide's four safe spots): 11.4 yalms or more from each.
SAFE_SPOTS = { { 10.5, 10.5 }, { -10.5, 10.5 }, { -10.5, -10.5 }, { 10.5, -10.5 } }
-- Out of her cone before it comes (it has no cast): behind her. (12 yalms by the sheet, 120
-- degrees by the guide.)
CONE_WARNING = 2.0
CONE_HALF = math.rad(75)
CONE_REACH = 15.0
CONE_BEHIND = 5.0

shiva = nil
first_weapon = "staff"
weapon = nil
attempt = 1
soldiers = {}
soldiers_left = 0
marks_helpers = {}
idle_helpers = {}
edge_ice = false
prisons = {}
prisoners = {}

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
    soldiers = {}
    soldiers_left = 0
    edge_ice = false
    prisons = {}
    prisoners = {}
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

function says(line)
    return function(d) d:yell(SHIVA, line) end
end

-- Her auto-attacks at these seconds from now, and none after the last till the next are given.
function swings(director, times)
    local rows, from = {}, 0
    for _, at in ipairs(times) do
        local set, wait = from, at - from
        table.insert(rows, { set, function(d) d:auto_attack_in(SHIVA, wait) end })
        from = at + 1.0
    end
    table.insert(rows, { from, function(d) d:auto_attack_in(SHIVA, NO_AUTO) end })
    play(director, rows)
end

function alive(id)
    local it = D.info and D.info["actor" .. id]
    return it ~= nil and (it.hp == nil or it.hp > 0)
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

function everyone(spot)
    return { tank = spot, healer = spot, melee = spot, ranged = spot, dps = spot, dps2 = spot }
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

-- The two short ones, from her line: `after` as it melts.
function shortWeapon(director, kind, after)
    says(WEAPONS[kind].yell)(director)
    local rows = { { 0.09, function(d) take(d, kind) end } }
    local melts
    if kind == "staff" then
        table.insert(rows, { 5.12, marks })
        melts = 12.43
    else
        table.insert(rows, { 5.23 - CONE_WARNING, outOfTheCone })
        table.insert(rows, { 5.23, uses(ACTION_CONE) })
        swings(director, { 8.35 })
        melts = 10.49
    end
    table.insert(rows, { melts, function(d)
        melt(d)
        after(d)
    end })
    play(director, rows)
end

-- The two long ones, from her taking it: `after` when it's to end.
function longWeapon(director, kind, after)
    take(director, kind)
    local rows
    if kind == "staff" then
        swings(director, STAFF_AUTOS)
        rows = { { STAFF_MARKS, marks } }
    else
        swings(director, SWORD_AUTOS)
        rows = {
            { SWORD_CONE - CONE_WARNING, outOfTheCone },
            { SWORD_CONE, uses(ACTION_CONE) },
            { SWORD_KNOCK, function(d)
                uses(ACTION_KNOCK)(d)
                local times = {}
                for i, at in ipairs(SWORD_AUTOS_AFTER) do
                    times[i] = at - SWORD_KNOCK
                end
                swings(d, times)
            end },
        }
    end
    table.insert(rows, { LONG_WEAPON, after })
    play(director, rows)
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
    swings(director, OPENING_AUTOS)
    play(director, { { FIRST_WEAPON, function(d) shortWeapon(d, first_weapon, circles) end } })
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

function circles(director)
    swings(director, CIRCLES_AUTOS)
    play(director, {
        { CIRCLES_LINE, function(d)
            says(YELL_CIRCLES)(d)
            for _, circle in ipairs(CIRCLES) do
                put(d, circle[1], circle[2], circle[3])
            end
        end },
        { CIRCLES_TIMELINE, acts(TIMELINE_CIRCLES) },
        { CIRCLES_CAST, function(d)
            for _, circle in ipairs(CIRCLES) do
                if helper(circle[1]) ~= nil then
                    d:actor_use_action(helper(circle[1]), ACTION_CIRCLE)
                end
            end
            between(d)
        end },
        { SECOND_WEAPON, function(d) shortWeapon(d, other(first_weapon), soldiersNext) end },
    })
end

-- The bots each to the nearest safe spot.
function between(director)
    for _, one in ipairs(standing()) do
        if not one.player and one.x ~= nil then
            local best = SAFE_SPOTS[1]
            for _, spot in ipairs(SAFE_SPOTS) do
                if apart(one, spot) < apart(one, best) then
                    best = spot
                end
            end
            director:member_position(one.id, best[1], best[2], CIRCLE_LANDS + 0.1)
        end
    end
end

function soldiersNext(director)
    play(director, { { SOLDIERS_AFTER, soldiersPart } })
end

function soldiersPart(director)
    talk(director, TALK_SOLDIERS)
    swings(director, SOLDIERS_AUTOS)
    play(director, {
        { SOLDIERS_TIMELINE, acts(TIMELINE_SOLDIERS) },
        { CRYSTALS_UP, function(d)
            for _, corner in ipairs(CORNERS) do
                d:eobj_timeline(corner[1], CRYSTAL_UP)
            end
        end },
        { SOLDIERS_COME, bringSoldiers },
        { MIGHT_LINE, says(YELL_MIGHT) },
        { SOLDIERS_MIGHT, uses(ACTION_MIGHT) },
        { SOLDIERS_WEAPON, function(d)
            longWeapon(d, either(), function(d2)
                melt(d2)
                freeze(d2)
            end)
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

function soldiersFallen(director)
    for _, soldier in ipairs(soldiers) do
        if not soldier.fell and D.info and D.info["actor" .. soldier.id] ~= nil and not alive(soldier.id) then
            soldier.fell = true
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
    play(director, {
        { VANISHES, function(d)
            vanish(d, true)
            d:busy_bnpc(SHIVA, AWAY_FOR)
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
            local failed = soldiers_left > 0
            play(d, {
                { FREEZE_CASTS, function(d2)
                    if failed then
                        uses(ACTION_END)(d2)
                    else
                        uses(ACTION_FREEZE)(d2)
                        if with ~= nil then
                            d2:actor_use_action(with, ACTION_FREEZE_SHOWN)
                        end
                    end
                end },
                { FLOOR_FROZEN, function(d2)
                    d2:eobj_timeline(EOBJ_FLOOR, FLOOR_WHITE)
                    D:music(d2, BGM_FROZEN)
                end },
                { SHATTER_LINE, function(d2) talk(d2, TALK_SHATTER) end },
                { SHATTER, shatter },
                { EDGE_FROZEN, function(d2)
                    d2:eobj_timeline(EOBJ_FLOOR, FLOOR_ICE)
                    d2:eobj_timeline(EOBJ_EDGE, EDGE_ICE)
                    D:music(d2, BGM_LAST)
                    edge_ice = attempt == this
                end },
                { SHATTER_BACK, function(d2) d2:warp_bnpc(SHIVA, 0.0, FLOOR, 0.0, 0.0, true) end },
                { BACK_TIMELINE, acts(TIMELINE_BACK) },
                { BACK, function(d2) vanish(d2, false) end },
                { LAST_PART, lastPart },
            })
        end },
    })
end

-- 2442 from where one of the party stands, at them: the nearest to the middle (as it was once; whom it goes for isn't
-- known), and on everyone.
function shatter(director)
    local at
    for _, one in ipairs(standing()) do
        if one.x ~= nil and (at == nil or fromMiddle(one) < fromMiddle(at)) then
            at = one
        end
    end
    if at == nil then
        return
    end
    director:warp_bnpc(SHIVA, at.x, FLOOR, at.z, 0.0, true)
    director:actor_use_action(shiva, ACTION_SHATTER, at.id)
end

-- ---- The last part, over and over ----

-- The `n`th of the ring's eight spots, from `start` and on clockwise, as the one ring seen went (from the southeast.)
function ringSpot(start, n)
    local angle = math.rad((start - (n - 1)) * 45)
    return { RING_RADIUS * math.sin(angle), RING_RADIUS * math.cos(angle) }
end

function lastPart(director)
    uses(ACTION_MIGHT)(director)
    swings(director, RING_AUTOS)
    local start = math.random(8)
    local rows = { { RING_TIMELINE, acts(TIMELINE_CIRCLES) } }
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
        d:party_positions(everyone(ringSpot(start, #RING_HELPERS)), first_landed - RING_TIMELINE, true)
    end })
    table.insert(rows, { first_landed, function(d)
        d:party_positions(everyone(ringSpot(start, 1)), last_landed - first_landed, true)
    end })
    table.insert(rows, { LAST_WEAPON, function(d)
        longWeapon(d, either(), function(d2)
            local melts = 0.0
            if weapon == "sword" then
                uses(ACTION_BASH)(d2)
                melts = BASH_LANDS + MELTS_AFTER_BASH
            end
            play(d2, {
                { melts, melt },
                { melts + AGAIN_AFTER_MELT, lastPart },
            })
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
            soldiersFallen(d)
            edge(d)
        end
    end)
end

function onActorDeath(director, layout_id, position)
    if layout_id == SOLDIER then
        soldiers_left = soldiers_left - 1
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

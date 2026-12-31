-- The Bowl of Embers (Hard) (Ifrit)
--
-- From Bob's Chronofoil captures of 2026-12-30, during Ifrit Bleeds, We Can Kill It (quest 1048): f7428381 and c7913fc7
-- (a pull of eight each, clears in 142 and 192 s) and 1fe61bf6 (his Paladin and a friend's Sage unsynced: three goes,
-- one of them 290 s from its pull, its loops gone round and its nails left standing till Hellfire came.) `questkit
-- chronofoil --battle` and the visits' packets, numbers only; what neither shows is said where it's given
-- (docs/src/fork/dungeons.md).
--
-- Ifrit stands at the arena's east (15, 0, 0) facing west. Five parts, each with a clock of its own:
--   from his pull: Incinerate, Vulcan Burst, over and over.
--   below 90 %: Eruption and Crimson Cyclone (one of his doubles) join in.
--   below 70 % (his line 2601): Sear round him every 8 s, Eruptions three in a row under the same one of the party,
--     the Radiant Plumes (eight round the edge, four inside), two doubles' Cyclones.
--   below 50 % (his line 2602): four Infernal Nails. As the last falls: status 775, his line 2603, Hellfire from the
--     middle. A nail still standing 55 s after they're up: Hellfire all the same, ten times as hard.
--   from his line 2604: Sear every 4 s, Eruptions under three of them, three doubles' Cyclones, the Plumes.
-- At 0 his last line (2605), the closing cutscene, his coffer and the duty is complete. Everyone down is a party wipe
-- (server/wipe.rs): it all begins again.
--
-- On the dungeon framework (`content/lib/Dungeon.lua`): his pull and talk, his helpers, the parts of his fight
-- (`newPart`, `plays`), his fall.

-- Which way players face as they come in and after a wipe: retail's.
ENTRANCE_ROTATION = 1.5708

IFRIT = 3292760
-- His doubles, there from the start and never seen but for their Crimson Cyclones.
DOUBLES = { { layout = 3640608 }, { layout = 3640609 }, { layout = 3640610 } }
NAILS = { 3668270, 4266579, 4266580, 3668271 }
HELPER = 4082426
HELPER_COUNT = 20
FLOOR = 0.0
MIDDLE = { x = 0.0, y = 0.0, z = 0.0 }

NAME_IFRIT = 1185
TALK_MS = 5000
TALK_PULL = 2600
TALK_PLUMES = 2601
TALK_NAILS = 2602
TALK_NAILS_FALLEN = 2603
TALK_HELLFIRE_OVER = 2604
TALK_DEFEATED = 2605

-- His parts begin the moment his health is down to these, in percent, whatever he's at (his lines came at 69.99, 69.9,
-- 69.8 and 67.9, then 49.9, 49.7, 45.4 and 46.1, one with his Eruption's bar running); what he does then waits till
-- he's free. The first is told by his next Incinerate, 1.16, 1.16 and 1.15 s after his health went under 90 (c7913fc7,
-- f7428381, 1fe61bf6; the guides say 89.)
ERUPTS_AT = 90
PLUMES_AT = 70
NAILS_AT = 50

ACTION_INCINERATE = 1353
ACTION_BURST = 1354
ACTION_ERUPTION = 1355
ACTION_ERUPTION_LANDS = 1358
ACTION_PLUMES = 1356
ACTION_PLUME_LANDS = 1359
ACTION_HELLFIRE = 1357
ACTION_CYCLONE = 457
ACTION_SEAR = 452
-- Each one's cast, and the lock after it.
CASTS = { [ACTION_ERUPTION] = 2.19, [ACTION_PLUMES] = 2.19, [ACTION_HELLFIRE] = 1.96 }
LOCKS = {
    [ACTION_INCINERATE] = 2.8, [ACTION_BURST] = 2.8, [ACTION_ERUPTION] = 0.1, [ACTION_PLUMES] = 0.1,
    [ACTION_HELLFIRE] = 4.4,
}
-- His next attack this long after a lock's end, as a part begins (1.11 to 1.13 s, four times).
NEXT_AFTER = 1.1

-- Eruption: his helpers' own a moment after his begins, each circle where the one it's for stands then, on a healer or
-- a ranged damage dealer (all of f7428381's six; of the two in 1fe61bf6 the Sage, and his tank as well when there were
-- to be three); a chain's later ones 1.97 and 3.99 s on.
ERUPTION_AFTER = 0.09
CHAIN = { 0.0, 1.97, 3.99 }
ERUPTION_ROLES = { "healer", "ranged" }
-- Three in a row keep him this long from the first one's cast (c7913fc7: his line 2602 4.3 s after it, 1398 7.7.)
CHAIN_TAKES = 7.61
-- A helper's Eruption or plume: 2.98 s of cast, 2.1 of lock.
HELPER_TAKES = 5.08

-- The Radiant Plumes round the middle, and how far out: eight or four.
OUTER = { count = 8, out = 20.0 }
INNER = { count = 4, out = 8.0 }

-- Crimson Cyclone (five uses: one double, two, and three three times): untargetable, ActionTimeline 140, his doubles
-- put where they start from (141), their casts one after another; he's back where he was, 7.38 s after the last began.
-- What shows each of the four is ActorControl 414 (`[1]` shown, `[0]` not) with 415 `[0]`: Ifrit's hidden as the
-- doubles are put and shown, each double's 7.33 s after its cast began (4.34 after it hit), his again 0.05 s after the
-- last's. (Bob's mark of 2026-12-31: he leapt and nothing came. The doubles are spawned hidden, and nothing showed
-- them.) They come from the edge at eight points, each the next one round clockwise from the one before (east,
-- southeast, south; northwest; northeast, east; west, northwest, north; northwest, north, northeast), the first any of
-- them.
TIMELINE_GONE = 140
TIMELINE_BACK = 141
GONE_TIMELINE = 0.09
DOUBLES_SET = 0.67
DOUBLES_TIMELINE = 0.76
DOUBLES_CAST = { 1.43, 3.40, 5.40 }
DOUBLES_FROM = 21.0
DOUBLE_HIDDEN = 7.33
BACK_AFTER_LAST_CAST = 7.38
CONTROL_SHOWN = 414
CONTROL_SHOWN_TOO = 415 -- always [0], with a 414 [1] (what it does isn't known)
BACK_TIMELINE = 0.09
BACK_TARGETABLE = 0.67

-- The nails: 1398 once he's free after his line, his swing 3.6 s on, they 3.75, seen (Appear 142) 0.85 s after. Their
-- time is up 55 s after they come (54.7 and 56.2.)
TIMELINE_SUMMONS = 1398
SUMMONS_AFTER = 0.09
SUMMONS_SWING = 3.6
NAILS_AFTER = 3.75
NAIL_TIMELINE = 142
NAIL_APPEARS = 0.85
NAILS_FOR = 55.0
-- Hellfire with three nails still standing: 10191 to the Paladin through his block, who takes 0.57 of what the others
-- do (11036 to the Sage, level 80), 2020 to them with none. (Whether one is as bad isn't known: here it is.)
HELLFIRE_WITH_NAILS = 10.7

-- From the last nail's fall: status 775 and his line at once; then, once he's free (c7913fc7: 1.7 s into an
-- Incinerate's lock), 140, put in the middle (141), Hellfire's cast; it lands 1.96 s on; his line 2604 and the last
-- part 9.76 s after, his swing 1 s after that.
STATUS_HELLFIRE = 775
HELLFIRE_GONE = 0.13
HELLFIRE_MIDDLE = 2.67
HELLFIRE_TIMELINE = 2.76
HELLFIRE_CAST = 3.43
HELLFIRE_OVER = 9.76
HELLFIRE_SWING = 10.8
-- Sear from there on: every 4 s of the last nail's fall (12.11 to 12.13 s after it the first he was back for, three
-- times.)
SEAR_EVERY = 4.04
-- His first Incinerate then: once he has run to his target, this near it (1.20 and 1.29 s after the line, 1.78
-- with 11 yalms to go; 1.52 once with his target walking about.)
REACHES = 7.5
RUNS = 8.0
STARTS_RUNNING = 0.35

-- ActorControl 31 on all four Ifrits as he says 2601. (What it does isn't known; Titan has it with his Heart.)
CONTROL_STATE = 31

-- The closing cutscene (scene 3: 364, then 1, 18, 0, 0, as retail sent it.)
CUTSCENE_END = 364
CUTSCENE_END_PARAMS = { 1, 18, 0, 0 }

-- His coffer, 0.3 s after his fall (Treasure 202, layout 4300444), and the two items it held in f7428381: a weapon and
-- the weapon coffer 36135; the other fourteen are the rest of what the wiki lists for that coffer, each with it, not
-- recorded.
COFFER = 202
COFFER_AFTER = 0.3
LOOT = { [COFFER] = { { 20356, 36135 }, { 20357, 36135 }, { 1671, 36135 }, { 1741, 36135 }, { 1811, 36135 },
                      { 1880, 36135 }, { 1950, 36135 }, { 2050, 36135 }, { 2203, 36135 }, { 2204, 36135 },
                      { 9227, 36135 }, { 10444, 36135 }, { 10506, 36135 }, { 10568, 36135 }, { 14891, 36135 } } }

-- What the bots do: his tank brings him back to the middle once he's strayed this far (retail's was 9.9 out.)
STRAYS = 10.0
STOPS_AT = 7.0

ifrit = nil
part = nil
nails_left = 0
nails_up = false
fallen_nails = {}
away = false

DUNGEON = Dungeon.new()
D = DUNGEON

-- Ifrit (`D`): brought by the script (at the start and after a wipe), with no room of his own; pulled with his line;
-- his helpers held where they stand; his fall ends the duty.
IFRIT_BOSS = D:boss({ id = 1, layout = IFRIT, middle = { x = 36.0, y = FLOOR, z = 0.0 },
    helpers = { layout = HELPER, count = HELPER_COUNT }, comes_later = true, eobjs_at_setup = false, bgm = false,
    last = true, talker = { name = NAME_IFRIT, pull = TALK_PULL, ms = TALK_MS },
    on_pull = function(d) opening(d) end,
    on_death = function(d) theEnd(d) end })

function bringIfrit(director)
    ifrit = director:spawn_bnpc(IFRIT) or IFRIT
    for _, double in ipairs(DOUBLES) do
        double.id = director:spawn_bnpc(double.layout) or double.layout
        director:hold_bnpc(double.layout)
    end
    D:bringHelpers(director, IFRIT_BOSS)
end

function reset()
    part = nil
    nails_left = 0
    nails_up = false
    fallen_nails = {}
    away = false
end

function onSetup(director)
    director:set_sequence(1)
    for coffer, openings in pairs(LOOT) do
        director:treasure_loot(coffer, openings)
    end
    reset()
    bringIfrit(director)
end

-- ---- Small things ----

function talk(director, text)
    director:battle_talk(IFRIT, NAME_IFRIT, text, 0, TALK_MS)
end

function uses(action)
    return function(d)
        D:usedFor((CASTS[action] or 0.0) + LOCKS[action], CASTS[action])
        d:actor_use_action(ifrit, action, ifrit)
    end
end

function acts(layout, timeline)
    return function(d) d:play_action_timeline(layout, timeline) end
end

function helper(n)
    return (D.helpers_of[IFRIT_BOSS.id] or {})[n]
end

-- One of his helpers' casts on a spot (none of them ever moved: retail's stood at (36, 0, 0) and cast from there), by
-- one that's free (the first is Sear's.)
function lands(director, action, x, z)
    local it = D:freeHelper(IFRIT_BOSS, HELPER_TAKES, 2)
    if it ~= nil then
        director:aim_action(it, action, x, FLOOR, z)
        director:actor_use_action(it, action)
    end
end

-- Where he stands and which way he faces.
function himself()
    return D.info and D.info[IFRIT]
end

function now(id)
    for _, one in ipairs(D:standing()) do
        if one.id == id then
            return one
        end
    end
end

-- ---- His attacks ----

-- Eruptions under `who` of the party, `chain` in a row each.
function eruption(who, chain)
    return function(director)
        uses(ACTION_ERUPTION)(director)
        if chain == #CHAIN then
            D:usedFor(CHAIN_TAKES)
        end
        local rows = {}
        for _, one in ipairs(D:someOf(who, IFRIT, ERUPTION_ROLES, who > 1)) do
            local last = one
            for k = 1, chain do
                table.insert(rows, { ERUPTION_AFTER + CHAIN[k], function(d)
                    last = now(one.id) or last
                    lands(d, ACTION_ERUPTION_LANDS, last.x, last.z)
                end })
            end
        end
        -- (Through a new part: c7913fc7's went on under his line 2602.)
        local fight, wipes = D.fight, D.wipes
        D:schedule(director, rows, function() return D.fight == fight and D.wipes == wipes and not away end,
            function(d, row) row[2](d) end)
    end
end

function ring(it)
    local spots = {}
    for i = 1, it.count do
        local angle = 2 * math.pi * i / it.count
        table.insert(spots, { x = it.out * math.sin(angle), z = it.out * math.cos(angle) })
    end
    return spots
end

function plumesAt(director, spots)
    uses(ACTION_PLUMES)(director)
    D:plays(director, { { ERUPTION_AFTER, function(d)
        for _, spot in ipairs(spots) do
            lands(d, ACTION_PLUME_LANDS, spot.x, spot.z)
        end
    end } })
end

function plumes(it)
    return function(director) plumesAt(director, ring(it)) end
end

-- Both rings at once but for the inner one behind him: the guide's "everywhere but behind Ifrit", which of them is
-- left out a guess (neither capture got that far.)
function everyPlume(director)
    local it = himself()
    local spots, inner = ring(OUTER), ring(INNER)
    local x, z = 0.0, 0.0
    if it ~= nil and it.x ~= nil then
        local facing = it.rotation or 0.0
        x, z = it.x - INNER.out * math.sin(facing), it.z - INNER.out * math.cos(facing)
    end
    local left_out
    for i, spot in ipairs(inner) do
        spot.off = (spot.x - x) ^ 2 + (spot.z - z) ^ 2
        if left_out == nil or spot.off < inner[left_out].off then
            left_out = i
        end
    end
    for i, spot in ipairs(inner) do
        if i ~= left_out then
            table.insert(spots, spot)
        end
    end
    plumesAt(director, spots)
end

function shown(director, layout, is)
    director:bnpc_control(layout, CONTROL_SHOWN, { is and 1 or 0 })
    if is then
        director:bnpc_control(layout, CONTROL_SHOWN_TOO, { 0 })
    end
end

-- How long `count` doubles' Cyclones keep him away.
function cycloneTakes(count)
    return DOUBLES_CAST[count] + BACK_AFTER_LAST_CAST + BACK_TARGETABLE
end

-- Which of the eight points round the edge the first comes from, clockwise from the south.
function firstPoint()
    return math.random(8)
end

function cyclones(count)
    return function(director)
        away = true
        local first = firstPoint()
        for i = 1, count do
            -- (Clockwise: the angle from south goes down.)
            local angle = math.rad(-45 * (first + i - 1))
            local it = DOUBLES[i]
            it.x, it.z = DOUBLES_FROM * math.sin(angle), DOUBLES_FROM * math.cos(angle)
            it.rotation = math.atan(-it.x, -it.z)
        end
        D:usedFor(cycloneTakes(count))
        director:set_targetable(IFRIT, false)
        director:set_invulnerable(IFRIT, true)
        director:busy_bnpc(IFRIT, cycloneTakes(count))
        local rows = {
            { GONE_TIMELINE, acts(IFRIT, TIMELINE_GONE) },
            { DOUBLES_SET, function(d)
                shown(d, IFRIT, false)
                for i = 1, count do
                    local it = DOUBLES[i]
                    d:warp_bnpc(it.layout, it.x, FLOOR, it.z, it.rotation)
                    shown(d, it.layout, true)
                end
            end },
            { DOUBLES_TIMELINE, function(d)
                for i = 1, count do
                    d:play_action_timeline(DOUBLES[i].layout, TIMELINE_BACK)
                end
            end },
        }
        for i = 1, count do
            table.insert(rows, { DOUBLES_CAST[i], function(d)
                d:actor_use_action(DOUBLES[i].id, ACTION_CYCLONE)
            end })
            table.insert(rows, { DOUBLES_CAST[i] + DOUBLE_HIDDEN, function(d) shown(d, DOUBLES[i].layout, false) end })
        end
        local back = DOUBLES_CAST[count] + BACK_AFTER_LAST_CAST
        table.insert(rows, { back, function(d)
            local it = himself()
            if it ~= nil and it.x ~= nil then
                d:warp_bnpc(IFRIT, it.x, FLOOR, it.z, it.rotation or 0.0)
            end
            shown(d, IFRIT, true)
        end })
        table.insert(rows, { back + BACK_TIMELINE, acts(IFRIT, TIMELINE_BACK) })
        table.insert(rows, { back + BACK_TARGETABLE, function(d)
            d:set_targetable(IFRIT, true)
            d:set_invulnerable(IFRIT, false)
            away = false
        end })
        D:plays(director, rows)
    end
end

-- Sear, from a helper put where he stands; none while he's away, its clock going on (the capture's.)
function sear(director)
    local it = himself()
    if away or it == nil or it.x == nil or helper(1) == nil then
        return
    end
    director:warp_bnpc(helper(1), it.x, FLOOR, it.z, 0.0)
    director:actor_use_action(helper(1), ACTION_SEAR)
end

-- ---- The parts ----

function begins(which)
    part = which
    D:newPart()
end

-- Incinerate, Vulcan Burst and three Incinerates, 46.3 s round (1fe61bf6's went round once: 1.2, 8.0, 14.9, 25.8, 36.7
-- and 47.5 s from its pull.)
function opening(director)
    begins("opening")
    D:plays(director, {
        { 1.2, uses(ACTION_INCINERATE) },
        { 8.0, uses(ACTION_BURST) },
        { 14.9, uses(ACTION_INCINERATE) },
        { 25.8, uses(ACTION_INCINERATE) },
        { 36.7, uses(ACTION_INCINERATE) },
    }, 46.3)
end

-- As far as his second Eruption and the Incinerate after it both captures'; the guide's order after them, as far apart:
-- Cyclone, Eruption, Incinerate; Eruption, Incinerate; Cyclone, Eruption, Incinerate, Vulcan Burst, and round again.
function erupts(director)
    begins("erupts")
    local wait = D:freeIn() + NEXT_AFTER
    D:plays(director, {
        { wait, uses(ACTION_INCINERATE) },
        { wait + 4.8, uses(ACTION_BURST) },
        { wait + 9.6, function(d)
            local back = cycloneTakes(1) + 2.1
            D:plays(d, {
                { 0.0, eruption(1, 1) },
                { 6.4, uses(ACTION_INCINERATE) },
                { 11.1, cyclones(1) },
                { 11.1 + back, eruption(1, 1) },
                { 17.5 + back, uses(ACTION_INCINERATE) },
                { 24.3 + back, eruption(1, 1) },
                { 30.7 + back, uses(ACTION_INCINERATE) },
                { 35.4 + back, cyclones(1) },
                { 35.4 + 2 * back, eruption(1, 1) },
                { 41.8 + 2 * back, uses(ACTION_INCINERATE) },
                { 46.6 + 2 * back, uses(ACTION_BURST) },
            }, 51.4 + 2 * back)
        end },
    })
end

-- All 1fe61bf6's (its Incinerate after the Cyclones the first of the next round.)
function plumesPart(director)
    begins("plumes")
    talk(director, TALK_PLUMES)
    director:bnpc_control(IFRIT, CONTROL_STATE, { 0, 0, 0, 1 })
    for _, double in ipairs(DOUBLES) do
        director:bnpc_control(double.layout, CONTROL_STATE, { 0, 0, 0, 1 })
    end
    D:plays(director, { { 8.1, function(d)
        D:plays(d, { { 0.0, sear } }, 8.0)
    end } })
    D:plays(director, { { D:freeIn() + NEXT_AFTER, function(d)
        D:plays(d, {
            { 0.0, uses(ACTION_INCINERATE) },
            { 4.8, uses(ACTION_BURST) },
            { 9.6, eruption(1, 3) },
            { 17.9, plumes(OUTER) },
            { 26.2, eruption(1, 3) },
            { 34.6, plumes(INNER) },
            { 42.8, cyclones(2) },
        }, 45.0 + cycloneTakes(2))
    end } })
end

-- All 1fe61bf6's, twice.
function nailsPart(director)
    begins("nails")
    talk(director, TALK_NAILS)
    D:plays(director, { { 6.1, function(d)
        D:plays(d, { { 0.0, sear } }, 6.0)
    end } })
    local free = D:freeIn()
    director:busy_bnpc(IFRIT, free + SUMMONS_SWING)
    D:plays(director, {
        { free + SUMMONS_AFTER, acts(IFRIT, TIMELINE_SUMMONS) },
        { free + NAILS_AFTER, bringNails },
        { free + 4.8, uses(ACTION_INCINERATE) },
        { free + 9.6, uses(ACTION_BURST) },
        { free + 13.4, eruption(1, 1) },
        { free + 20.8, uses(ACTION_INCINERATE) },
        { free + 31.7, uses(ACTION_INCINERATE) },
        { free + 37.5, eruption(1, 1) },
        { free + 44.9, uses(ACTION_INCINERATE) },
        { free + 55.8, uses(ACTION_INCINERATE) },
        { free + NAILS_AFTER + NAILS_FOR, function(d)
            d:scale_action(ACTION_HELLFIRE, HELLFIRE_WITH_NAILS)
            hellfire(d)
        end },
    })
end

function bringNails(director)
    nails_left = #NAILS
    nails_up = true
    fallen_nails = {}
    for _, nail in ipairs(NAILS) do
        director:spawn_bnpc(nail)
        director:hold_bnpc(nail)
        director:appear_bnpc(nail, NAIL_TIMELINE, NAIL_APPEARS)
    end
    nextNail(director)
end

-- The party's bots on one nail at a time, then on him again.
function nextNail(director)
    for _, nail in ipairs(NAILS) do
        if not fallen_nails[nail] then
            director:focus_bnpc(nail)
            return
        end
    end
    director:focus_bnpc(IFRIT)
end

function nailFell(director, nail)
    if not nails_up or fallen_nails[nail] then
        return
    end
    fallen_nails[nail] = true
    nails_left = nails_left - 1
    nextNail(director)
    if nails_left == 0 then
        hellfire(director)
    end
end

function hellfire(director)
    begins("hellfire")
    nails_up = false
    away = true
    -- (Those still standing are gone at once.)
    for _, nail in ipairs(NAILS) do
        director:despawn_bnpc(nail)
    end
    director:focus_bnpc(IFRIT)
    local free = D:freeIn()
    D:usedFor(free + HELLFIRE_OVER)
    director:busy_bnpc(IFRIT, free + HELLFIRE_SWING)
    director:set_invulnerable(IFRIT, true)
    director:gain_effect(ifrit, STATUS_HELLFIRE, 0, free + HELLFIRE_OVER)
    talk(director, TALK_NAILS_FALLEN)
    searsOn(director)
    D:plays(director, {
        { free + HELLFIRE_GONE, acts(IFRIT, TIMELINE_GONE) },
        { free + HELLFIRE_MIDDLE, function(d) d:warp_bnpc(IFRIT, MIDDLE.x, MIDDLE.y, MIDDLE.z, 0.0) end },
        { free + HELLFIRE_TIMELINE, acts(IFRIT, TIMELINE_BACK) },
        { free + HELLFIRE_CAST, uses(ACTION_HELLFIRE) },
        { free + HELLFIRE_OVER, function(d)
            d:scale_action(ACTION_HELLFIRE)
            d:lose_effect(ifrit, STATUS_HELLFIRE)
            d:set_invulnerable(IFRIT, false)
            away = false
            lastPart(d)
        end },
    })
end

-- (Through the last part's beginning; none while he's away.)
function searsOn(director)
    local fight, wipes = D.fight, D.wipes
    D:schedule(director, { { SEAR_EVERY, function(d)
        sear(d)
        searsOn(d)
    end } }, function() return D.fight == fight and D.wipes == wipes end, function(d, row) row[2](d) end)
end

-- How much later than at once he's near enough his target.
function getsThere()
    local it, target = himself(), D:foughtBy(IFRIT)
    if it == nil or it.x == nil or target == nil or target.x == nil then
        return 0.0
    end
    local far = math.sqrt((it.x - target.x) ^ 2 + (it.z - target.z) ^ 2)
    return math.max(STARTS_RUNNING + (far - REACHES) / RUNS - 1.2, 0.0)
end

-- All the captures' but the every-Plume before it begins again (the guide's; as long after the Eruption as the rest.)
function lastPart(director)
    begins("last")
    talk(director, TALK_HELLFIRE_OVER)
    D:plays(director, { { 1.2 + getsThere(), function(d)
        D:plays(d, {
            { 0.0, uses(ACTION_INCINERATE) },
            { 4.8, uses(ACTION_BURST) },
            { 9.6, eruption(3, 3) },
            { 17.9, cyclones(3) },
            { 34.4, plumes(OUTER) },
            { 42.7, plumes(INNER) },
            { 51.0, eruption(3, 3) },
            { 59.3, everyPlume },
        }, 67.5)
    end } })
end

-- ---- The duty ----

function onActorCast(director, layout_id, action_id, actor_id, x, y, z, target_id)
    D:cast(director, layout_id, action_id, actor_id, x, y, z, target_id)
end

function onUpdate(director, health, player_health, info)
    D:update(director, health, player_health, info, function(d) byHealth(d, health[IFRIT]) end)
end

function byHealth(director, hp)
    if hp == nil or D.fight ~= IFRIT_BOSS.id then
        return
    end
    D:bringsBack(director, IFRIT, MIDDLE, STRAYS, STOPS_AT)
    if away then
        return
    end
    if (part == "opening" or part == "erupts" or part == "plumes") and hp < NAILS_AT then
        nailsPart(director)
    elseif (part == "opening" or part == "erupts") and hp < PLUMES_AT then
        plumesPart(director)
    elseif part == "opening" and hp < ERUPTS_AT then
        erupts(director)
    end
end

function onActorDeath(director, layout_id, position)
    for _, nail in ipairs(NAILS) do
        if nail == layout_id then
            nailFell(director, nail)
            return
        end
    end
    D:died(director, layout_id, position)
end

function dropAll(director)
    for _, nail in ipairs(NAILS) do
        director:despawn_bnpc(nail)
    end
    for _, double in ipairs(DOUBLES) do
        director:despawn_bnpc(double.layout)
    end
    director:scale_action(ACTION_HELLFIRE)
end

function theEnd(director)
    talk(director, TALK_DEFEATED)
    dropAll(director)
    ifrit = nil
    director:play_cutscene(CUTSCENE_END, CUTSCENE_END_PARAMS)
    director:complete_duty()
    D:after(COFFER_AFTER, function(d) d:spawn_treasure(COFFER) end)
end

-- Everyone down: as they're sent back everything of his goes, and he comes as at the start (`D` doesn't take him for
-- pulled till he's there whole and after nobody.)
function onPartyWipe(director)
    dropAll(director)
    director:despawn_bnpc(IFRIT)
    D:dropHelpers(director, IFRIT_BOSS)
    D:wipe(director)
    reset()
    bringIfrit(director)
end

-- No shortcuts in a trial.
function getDebugShortcut(id)
    return 0
end

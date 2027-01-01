-- The Navel (Hard) (Titan)
--
-- From Bob's Chronofoil captures of 2026-12-30, during In for Garuda Awakening (quest 1158): 4e6e5a6c and c7913fc7 (a
-- pull of eight each, clears in 218 and 202 s) and 1fe61bf6 (his Paladin and a friend's Sage unsynced, a clear in 500
-- s: the third part gone round once and more, the Heart standing 57 s, both of them gaoled at once.) `questkit
-- chronofoil --battle` and the visits' packets, numbers only. Cactbot's titan-hm timeline, which all three kept to
-- within a tenth of a second, has the end of the last part's loop; Boss Mod's T13TitanH the arena's edge
-- (docs/src/fork/dungeons.md).
--
-- Titan stands at the arena's north (0, 0, -16) facing south. At 90, 80 and 60 % he leaps: untargetable, down in the
-- middle with Geocrush, which hurts less the further out one is and takes the floor's outer ring with it: what's left
-- is all there is to stand on, and Landslide throws whoever it hits 15 yalms.
--   from his pull: Rock Buster, Landslide, two Tumults.
--   after the first Geocrush: Weight of the Land under three of the party; three Tumults.
--   after the second: Bomb Boulders, Rock Throw (a Granite Gaol round one of the party, until it's broken; with
--     everyone in one, the gaols kill who they hold.)
--   after the third: the Heart of the Mountain in his chest (a part of him, he can't be hurt), 62.8 s to break it.
--   as it breaks: Earthen Fury on everyone (with it still whole: the end), then Mountain Busters and all the rest, five
--     Weights at once, a loop of 255.3 s.
-- At 0 his last line (3805), the closing cutscene, his coffer and the duty is complete. Everyone down is a party wipe.
--
-- On the dungeon framework (`content/lib/Dungeon.lua`): his pull and talk, his helpers, the parts of his fight
-- (`newPart`, `plays`), his fall. The floor is `director:floor` (server/brink.rs).

-- Which way players face as they come in and after a wipe: retail's.
ENTRANCE_ROTATION = -3.1416

TITAN = 4145873
-- The Heart: retail's had no layout ID (the director brought it); here the fork's own.
HEART = 99293001
GAOL = 4256192
HELPER = 4145879
HELPER_COUNT = 5
FLOOR = 0.0
MIDDLE = { x = 0.0, y = 0.0, z = 0.0 }

NAME_TITAN = 1801
TALK_MS = 5000
TALK_PULL = 3800
TALK_HEART = 3801
TALK_FURY = 3802
TALK_FURY_OVER = 3803
TALK_GEOCRUSH = 3804
TALK_DEFEATED = 3805

ACTION_ROCK_BUSTER = 1360
ACTION_TUMULT = 1361
ACTION_WEIGHT = 1362
ACTION_WEIGHT_LANDS = 1363
ACTION_LANDSLIDE = 1364
ACTION_GEOCRUSH = 1365
ACTION_FURY = 1366
ACTION_MOUNTAIN_BUSTER = 643
ACTION_ROCK_THROW = 645
ACTION_BURY = 1051
ACTION_BURST = 1052
ACTION_SEPULCHRE = 1477
-- From a cast's start to its effect (his others are instant.)
CASTS = { [ACTION_LANDSLIDE] = 2.19, [ACTION_WEIGHT] = 1.96, [ACTION_GEOCRUSH] = 3.0 }
-- The lock after each.
LOCKS = {
    [ACTION_ROCK_BUSTER] = 2.1, [ACTION_TUMULT] = 1.1, [ACTION_WEIGHT] = 2.1, [ACTION_LANDSLIDE] = 2.1,
    [ACTION_GEOCRUSH] = 2.4, [ACTION_FURY] = 4.8, [ACTION_MOUNTAIN_BUSTER] = 2.1, [ACTION_ROCK_THROW] = 2.1,
}
TUMULT_EVERY = 1.16

-- His leaps: the moment his health is down to these, in percent, whatever lock he's under (five of the captures' six.)
-- The other came 6.2 s after it got to 60.0, his boulders still bursting: their going is taken for what he waited for.
LEAPS = {
    { at = 90, bgm = 158, at_line = { 0x20, 1 }, after = { 0x21, 0 }, floor = 23.0 },
    { at = 80, bgm = 159, at_line = { 0x21, 4 }, after = { 0x27, 0 }, floor = 20.0 },
    { at = 60, bgm = 160, at_line = { 0x27, 8 }, after = { 0x2F, 0 }, floor = 15.0 },
}
VARS_START = { 0x20, 0 }
TIMELINE_GONE = 140
TIMELINE_BACK = 141
LEAP_TIMELINE = 0.09
LEAP_MIDDLE = 1.16
LEAP_LINE = 3.17
LEAP_CAST = 3.26
LEAP_LANDS = 6.26
-- From Geocrush's hit: he can be hit again.
TARGETABLE_AFTER = 0.36

-- The floor: 26.4 yalms round the middle (someone walked about there before the fight in Bob's capture 1fe61bf6, and
-- the server's navmesh ends at 26.3; Boss Mod's 25 is where one fights), less at each Geocrush (Boss Mod's; the party
-- stood 22.2, 19.9 and 15.0 out after them.) Two whom a Landslide threw off died 3.4 s after it hit, 25 to 42 yalms
-- down (where between is a guess), ActorControl 80 with all they had, and lay in the middle 1.56 s later.
FLOOR_RADIUS = 26.4
LOST_BELOW = -30.0
-- Where the bots stand for a Geocrush: this far inside what'll be left.
EDGE_INSIDE = 1.5

-- The Heart, 2.3 yalms before him the way he faces, a part of him (`spawn_bnpc_part`): 2.40 s after the third
-- Geocrush's hit he's untargetable, status 328 on him, his line, ActorControl 31 and 30 and ActionTimeline 1439.
HEART_AFTER = 2.40
HEART_DISTANCE = 2.3
STATUS_INVINCIBLE = 328
TIMELINE_HEART = 1439
CONTROL_STATE = 31
CONTROL_LINK = 30
-- Whole this long after it came (Cactbot's "--untargetable--"), Earthen Fury all the same, and the end: twenty times
-- as hard (the guides: it kills everyone.)
HEART_FOR = 62.8
FURY_IS_THE_END = 20.0

-- From when he's free after the Heart's fall: 140, the middle, 141, and all at once targetable, the music, his line and
-- Earthen Fury; what he can't be hurt by gone 4.7 s after it.
FURY_GONE = 3.18
FURY_MIDDLE = 5.71
FURY_TIMELINE = 5.80
FURY_AT = 8.34
FURY_STATE = 2.3
FURY_OVER = 4.7
BGM_FURY = 156

-- Weight of the Land: his helpers' under so many of the party, as his begins: never whom he fights in 4e6e5a6c, both of
-- the two there were in 1fe61bf6.
WEIGHTS = 3
WEIGHTS_LAST = 5

-- Rock Throw: 2.90 s on they have statuses 292 and 62 (Damage Down) and can't be targeted (the server's own, with 292),
-- 4.24 s on the gaol comes round them where they are, seen 0.8 s after.
STATUS_GAOL = 292
STATUS_DAMAGE_DOWN = 62
DAMAGE_DOWN_FOR = 60.0
GAOLED_AFTER = 2.90
GAOL_AFTER = 4.24
GAOL_TIMELINE = 142
GAOL_APPEARS = 0.8
-- Granite Sepulchre (a 14.7 s bar, 12536 to 13772): a gaol stood 58.7 s without it, and each there is casts it once
-- nobody's left outside one, 1.6 s after the last is seen (1fe61bf6, twice: both gaoled; the one outside down.) It
-- falls 1.03 s after.
SEPULCHRE_AFTER = 1.6
GAOL_FALLS = 16.0

-- The Bomb Boulders: a log message with his name and ActionTimeline 1435, then each spawned unseen 0.8 s before it
-- lands (Bury), seen as it does; its Burst's cast 4.1 s after, landing 5.0 s on, gone 1.03 s after that (fading.)
LOG_BOULDERS = 2146
TIMELINE_BOULDERS = 1435
BOULDERS_LOG = -1.03
BOULDERS_TIMELINE = -0.94
BOULDER_SPAWNS = -0.79
BURST_CAST = 4.10
BURST_LANDS = 5.0
BOULDER_FADES = 6.03
BOULDER_GONE = 7.1
-- Round the edge, clockwise from the north: 14 yalms out, 12 in the last part (the floor's smaller.) And nearer in: 10
-- yalms and 6.
RING_14 = { 4256198, 4256208, 4256211, 4256213, 4256214, 4256215, 4256217, 4256218 }
RING_12 = { 4256220, 4256224, 4256226, 4256228, 4256229, 4256231, 4256232, 4256233 }
RING_10 = { n = 4317336, e = 4317357, s = 4317359, w = 4317361 }
RING_6 = { 4317325, 4317326, 4317327, 4317328 }
CENTRE = 4256219
NE, SE, SW, NW = RING_14[2], RING_14[4], RING_14[6], RING_14[8]
-- Each group: its Bury and its Burst's cast, from the first Bury, and its boulders.
--   The clock: round the edge clockwise from any of the eight (northeast, west, east and south in four), the centre
--     last.
--   The line: through the middle, then one side of it, then the other (west to east with north first, north to south
--     with east first: the other two ways round are taken for as likely.)
--   The diamond: the middle, four round it, the four corners.
function firstPoint()
    return math.random(8)
end

function clock(ring)
    return function()
        local groups, first = {}, firstPoint()
        for i = 1, 8 do
            groups[i] = { 0.49 * (i - 1), 4.10 + 0.49 * (i - 1), { ring[(first + i - 2) % 8 + 1] } }
        end
        groups[9] = { 3.92, 8.02, { CENTRE } }
        return groups
    end
end

LINES = {
    { { RING_10.e, CENTRE, RING_10.w }, { NE, RING_10.n, NW }, { SE, RING_10.s, SW } },
    { { RING_10.n, CENTRE, RING_10.s }, { NE, RING_10.e, SE }, { NW, RING_10.w, SW } },
}
function whichLine()
    return math.random(4)
end

function line()
    local which = whichLine()
    local it, sides = LINES[(which + 1) // 2], 2 - which % 2
    return { { 0.0, 4.10, it[1] }, { 0.98, 5.57, it[1 + sides] }, { 1.96, 7.04, it[4 - sides] } }
end

function diamond()
    return { { 0.0, 4.07, { CENTRE } }, { 0.98, 4.56, RING_6 }, { 1.96, 5.06, { NE, SE, SW, NW } } }
end

CLOCK, CLOCK_IN, LINE, DIAMOND = clock(RING_14), clock(RING_12), line, diamond

-- His coffer, 0.4 s after his fall (Treasure 203, layout 4300499), and the two items it held in 4e6e5a6c: a weapon and
-- the weapon coffer 36137; the others are the rest of what the wiki lists for that coffer, each with it, not recorded.
COFFER = 203
COFFER_AFTER = 0.4
LOOT = { [COFFER] = { { 20365, 36137 }, { 20364, 36137 }, { 1745, 36137 }, { 1815, 36137 }, { 1884, 36137 },
                      { 1954, 36137 }, { 1994, 36137 }, { 2209, 36137 }, { 2210, 36137 }, { 2305, 36137 },
                      { 9230, 36137 }, { 10447, 36137 }, { 10509, 36137 }, { 10571, 36137 }, { 14893, 36137 } } }

-- The closing cutscene (scene 3: 368, then 1, 18, 0, 0, as retail sent it.)
CUTSCENE_END = 368
CUTSCENE_END_PARAMS = { 1, 18, 0, 0 }

-- His tank, a bot, brings him back to the middle once he's strayed this far (he's thrown it about; the floor's small.)
STRAYS = 6.0
STOPS_AT = 7.0

titan = nil
part = nil
leaps = 0
heart = nil
away = false
gaols = {}
boulders = {}

DUNGEON = Dungeon.new()
D = DUNGEON

-- Titan (`D`): brought by the script (at the start and after a wipe), with no room of his own; pulled with his line;
-- his helpers held where they stand; his fall ends the duty.
TITAN_BOSS = D:boss({ id = 1, layout = TITAN, middle = { x = 0.0, y = FLOOR, z = -20.0 },
    helpers = { layout = HELPER, count = HELPER_COUNT }, comes_later = true, eobjs_at_setup = false, bgm = false,
    last = true, talker = { name = NAME_TITAN, pull = TALK_PULL, ms = TALK_MS },
    on_pull = function(d) opening(d) end,
    on_death = function(d) theEnd(d) end })

function setVars(director, vars)
    for index, value in ipairs(vars) do
        director:set_data(index - 1, value)
    end
end

function floorIs(director, radius)
    director:floor(MIDDLE.x, MIDDLE.z, radius, LOST_BELOW, { MIDDLE.x, MIDDLE.y, MIDDLE.z })
end

function bringTitan(director)
    titan = director:spawn_bnpc(TITAN) or TITAN
    D:bringHelpers(director, TITAN_BOSS)
end

function reset(director)
    part = nil
    leaps = 0
    heart = nil
    away = false
    gaols = {}
    boulders = {}
    setVars(director, VARS_START)
    floorIs(director, FLOOR_RADIUS)
end

function onSetup(director)
    director:set_sequence(1)
    for coffer, openings in pairs(LOOT) do
        director:treasure_loot(coffer, openings)
    end
    reset(director)
    bringTitan(director)
end

-- ---- Small things ----

function talk(director, text)
    director:battle_talk(TITAN, NAME_TITAN, text, 0, TALK_MS)
end

function acts(timeline)
    return function(d) d:play_action_timeline(TITAN, timeline) end
end

-- What one part of his fight begins and the next doesn't stop (Tumults, boulders, a gaol): for as long as he's fought.
function keepsOn(director, rows)
    local wipes = D.wipes
    D:schedule(director, rows, function()
        return D.fight == TITAN_BOSS.id and D.wipes == wipes
    end, function(d, row) row[2](d) end)
end

-- A row of his clock for an attack that lands at `at`: its cast begins as long before. `use` is what does it (himself,
-- at once, unless given.)
function lands(at, action, use)
    return { at - (CASTS[action] or 0.0), function(d)
        D:usedFor((CASTS[action] or 0.0) + LOCKS[action], CASTS[action])
        if use ~= nil then
            use(d)
        else
            d:actor_use_action(titan, action, titan)
        end
    end }
end

function buster(at) return lands(at, ACTION_ROCK_BUSTER) end
function mountain(at) return lands(at, ACTION_MOUNTAIN_BUSTER) end
-- (Down a line at someone other than whom he's fighting: all six in 4e6e5a6c were 60 degrees or more off where his Rock
-- Buster before or after went.)
-- With everyone in a gaol the third part's never comes, and what's after it so much sooner (1fe61bf6, once.)
LANDSLIDE_SKIPPED = 5.0
function landslide(at)
    return { at - CASTS[ACTION_LANDSLIDE], function(d)
        local outside
        for _, one in ipairs(D:someOf(8, TITAN)) do
            if gaoled(one.id) == nil then
                outside = one
                break
            end
        end
        if part == "after" and outside == nil and allGaoled() then
            D:sooner(LANDSLIDE_SKIPPED)
            return
        end
        lands(at, ACTION_LANDSLIDE, function(d2) slides(d2, outside) end)[2](d)
    end }
end

function slides(director, one)
    local it = D.info and D.info[TITAN]
    if one ~= nil and it ~= nil and it.x ~= nil then
        director:move_bnpc(TITAN, it.x, FLOOR, it.z, math.atan(one.x - it.x, one.z - it.z), 80)
    end
    director:actor_use_action(titan, ACTION_LANDSLIDE, titan)
end

function tumults(at, count)
    return { at, function(d)
        D:usedFor(TUMULT_EVERY * (count - 1) + LOCKS[ACTION_TUMULT])
        local rows = {}
        for i = 1, count do
            rows[i] = { TUMULT_EVERY * (i - 1), function(d2)
                d2:actor_use_action(titan, ACTION_TUMULT, titan)
            end }
        end
        keepsOn(d, rows)
    end }
end

function weight(at, count)
    return lands(at, ACTION_WEIGHT, function(d)
        d:actor_use_action(titan, ACTION_WEIGHT, titan)
        local helpers = D.helpers_of[TITAN_BOSS.id] or {}
        for i, one in ipairs(D:someOf(count or WEIGHTS, TITAN, nil, true)) do
            if helpers[i] ~= nil then
                d:aim_action(helpers[i], ACTION_WEIGHT_LANDS, one.x, FLOOR, one.z)
                d:actor_use_action(helpers[i], ACTION_WEIGHT_LANDS)
            end
        end
    end)
end

-- ---- Rock Throw and the gaols ----

function gaoled(id)
    for _, held in ipairs(gaols) do
        if held.prisoner == id then
            return held
        end
    end
end

function whereIs(id)
    for _, one in ipairs(D:standing()) do
        if one.id == id then
            return one
        end
    end
end

function rockThrow(at)
    return lands(at, ACTION_ROCK_THROW, function(d)
        local one
        -- (Whom he's fighting only when everyone else is in one: 1fe61bf6's fourth.)
        for _, other in ipairs(D:someOf(8, TITAN, nil, true)) do
            if gaoled(other.id) == nil then
                one = one or other
            end
        end
        if one == nil then
            return
        end
        d:actor_use_action(titan, ACTION_ROCK_THROW, one.id)
        local held = { prisoner = one.id, at = one }
        table.insert(gaols, held)
        keepsOn(d, {
            { GAOLED_AFTER, function(d2)
                d2:gain_effect(held.prisoner, STATUS_GAOL, 0, 0)
                d2:gain_effect(held.prisoner, STATUS_DAMAGE_DOWN, 0, DAMAGE_DOWN_FOR)
            end },
            { GAOL_AFTER, function(d2) bringGaol(d2, held) end },
        })
    end)
end

function bringGaol(director, held)
    held.at = whereIs(held.prisoner) or held.at
    held.gaol = director:spawn_bnpc(GAOL, held.at.x, held.at.y, held.at.z, 0.0) or GAOL
    director:hold_bnpc(held.gaol)
    director:appear_bnpc(held.gaol, GAOL_TIMELINE, GAOL_APPEARS)
    focus(director)
    keepsOn(director, { { GAOL_APPEARS + SEPULCHRE_AFTER, function() held.stands = true end } })
end

-- Whether everyone standing is in a gaol (that has stood long enough, with `long`.)
function allGaoled(long)
    local standing = D:standing()
    for _, one in ipairs(standing) do
        local held = gaoled(one.id)
        if held == nil or (long and not held.stands) then
            return false
        end
    end
    return #standing > 0
end

-- Nobody left outside a gaol: each kills the one it holds.
function sepulchres(director)
    if not allGaoled(true) then
        return
    end
    for _, held in ipairs(gaols) do
        if not held.casting then
            held.casting = true
            director:actor_use_action(held.gaol, ACTION_SEPULCHRE, held.prisoner)
            keepsOn(director, { { GAOL_FALLS, function(d)
                if gaoled(held.prisoner) == held then
                    d:kill_bnpc(held.gaol)
                    gaolBroke(d, held.gaol)
                end
            end } })
        end
    end
end

function free(director, index)
    local held = table.remove(gaols, index)
    director:lose_effect(held.prisoner, STATUS_GAOL)
end

function gaolBroke(director, id)
    for i, held in ipairs(gaols) do
        if held.gaol == id then
            free(director, i)
            break
        end
    end
    focus(director)
end

function freeEveryone(director)
    while #gaols > 0 do
        free(director, #gaols)
    end
    director:despawn_bnpc(GAOL)
end

-- One who fell in its gaol: the gaol goes (one that killed them, in its own time.)
function emptyGaols(director)
    for i = #gaols, 1, -1 do
        local held = gaols[i]
        if held.gaol ~= nil and not held.casting and whereIs(held.prisoner) == nil then
            director:despawn_bnpc(held.gaol)
            free(director, i)
            focus(director)
        end
    end
end

-- Whom the party's bots hit: a gaol before all else, then the Heart, then him.
function focus(director)
    for _, held in ipairs(gaols) do
        if held.gaol ~= nil then
            director:focus_bnpc(held.gaol)
            return
        end
    end
    director:focus_bnpc(heart or TITAN)
end

-- ---- The boulders ----

function boulderSet(at, set)
    return { at + BOULDERS_LOG, function(d)
        d:log_message(LOG_BOULDERS, { 1, NAME_TITAN })
        local rows = { { BOULDERS_TIMELINE - BOULDERS_LOG, acts(TIMELINE_BOULDERS) } }
        for _, group in ipairs(set()) do
            for _, layout in ipairs(group[3]) do
                boulder(rows, layout, group[1] - BOULDERS_LOG, group[2] - BOULDERS_LOG)
            end
        end
        keepsOn(d, rows)
    end }
end

-- One boulder's rows. (Broken before it bursts, it does nothing more.)
function boulder(rows, layout, bury, burst)
    local id
    local function whole() return id ~= nil and boulders[layout] == id end
    local function row(at, fn)
        table.insert(rows, { at, function(d)
            if whole() then
                fn(d)
            end
        end })
    end
    table.insert(rows, { bury + BOULDER_SPAWNS, function(d)
        id = d:spawn_bnpc(layout) or layout
        boulders[layout] = id
        d:hold_bnpc(id)
    end })
    row(bury, function(d)
        d:appear_bnpc(id, 0, 0.0, false)
        d:actor_use_action(id, ACTION_BURY)
    end)
    row(burst, function(d)
        d:bnpc_control(id, CONTROL_STATE, { 0, 0, 0, 1 })
        d:actor_use_action(id, ACTION_BURST)
    end)
    row(burst + BURST_LANDS, function(d) d:bnpc_control(id, CONTROL_STATE, { 0, 0, 0, 0 }) end)
    row(burst + BOULDER_FADES, function(d) d:fade_out_bnpc(id) end)
    row(burst + BOULDER_GONE, function(d)
        d:despawn_bnpc(id)
        boulders[layout] = nil
    end)
end

-- ---- The parts ----

function begins(which)
    part = which
    D:newPart()
end

-- (Cactbot's clock less 0.9 s: its fight begins that much before his line.)
function opening(director)
    begins("opening")
    D:plays(director, { buster(4.1), landslide(10.4), tumults(16.6, 2) }, 18.7)
end

-- Each part after a Geocrush: seconds from its hit.
AFTER_GEOCRUSH = {
    function(director)
        D:plays(director, { weight(8.4), buster(14.6), landslide(18.8), tumults(26.9, 3) }, 28.0)
    end,
    function(director)
        D:plays(director, { landslide(8.9) })
        D:plays(director, { { 12.0, function(d)
            D:plays(d, {
                weight(5.0), boulderSet(10.1, CLOCK), buster(14.9), landslide(24.5), weight(30.6), rockThrow(34.7),
                buster(41.8), tumults(44.8, 3), landslide(54.5), weight(62.6), boulderSet(67.7, DIAMOND),
                buster(72.5), landslide(82.2), weight(88.3), rockThrow(92.6), buster(99.8), tumults(102.8, 3),
                landslide(113.1),
            }, 116.2)
        end } })
    end,
    function(director)
        away = true
        D:plays(director, { { HEART_AFTER, bringHeart } })
        D:plays(director, { { 6.0, function(d)
            D:plays(d, { rockThrow(3.3), buster(7.4), landslide(11.6), weight(19.7), tumults(25.8, 3) }, 30.2)
        end } })
    end,
}

function leap(director)
    leaps = leaps + 1
    local this = LEAPS[leaps]
    begins("leap")
    away = true
    D:usedFor(LEAP_LANDS)
    director:set_targetable(TITAN, false)
    director:set_invulnerable(TITAN, true)
    director:busy_bnpc(TITAN, LEAP_LANDS + TARGETABLE_AFTER)
    -- As far out as what'll be left goes, for as long as he's up: there's no getting out of it.
    local out = this.floor - EDGE_INSIDE
    local spots = { tank = { 0.0, -out }, healer = { 0.0, out }, melee = { out, 0.0 }, ranged = { -out, 0.0 },
                    dps = { out, 0.0 } }
    director:party_spots(ACTION_GEOCRUSH, MIDDLE.x, MIDDLE.z, spots, nil, nil, true)
    director:party_positions(spots, LEAP_LANDS, true)
    D:plays(director, {
        { LEAP_TIMELINE, acts(TIMELINE_GONE) },
        { LEAP_MIDDLE, function(d) d:warp_bnpc(TITAN, MIDDLE.x, MIDDLE.y, MIDDLE.z, 0.0) end },
        { LEAP_LINE, function(d)
            talk(d, TALK_GEOCRUSH)
            setVars(d, this.at_line)
            D:music(d, this.bgm)
        end },
        { LEAP_CAST, function(d) d:actor_use_action(titan, ACTION_GEOCRUSH, titan) end },
        { LEAP_LANDS, function(d)
            begins("after")
            away = false
            AFTER_GEOCRUSH[leaps](d)
            keepsOn(d, { { TARGETABLE_AFTER, function(d2)
                d2:set_targetable(TITAN, true)
                d2:set_invulnerable(TITAN, false)
                setVars(d2, this.after)
                floorIs(d2, this.floor)
            end } })
        end },
    })
end

-- (Retail named the Heart in 30 before it was out; here it's out first, as its actor ID comes with it.)
function bringHeart(director)
    part = "heart"
    director:set_targetable(TITAN, false)
    director:set_invulnerable(TITAN, true)
    director:gain_effect(titan, STATUS_INVINCIBLE, 0, 0)
    talk(director, TALK_HEART)
    director:bnpc_control(TITAN, CONTROL_STATE, { 0, 0, 0, 1 })
    heart = director:spawn_bnpc_part(HEART, TITAN, HEART_DISTANCE) or HEART
    director:hold_bnpc(heart)
    director:bnpc_control(TITAN, CONTROL_LINK, { 0, 1, heart, 0 })
    director:play_action_timeline(TITAN, TIMELINE_HEART)
    focus(director)
    local this = heart
    D:plays(director, { { HEART_FOR, function(d)
        if heart == this then
            d:scale_action(ACTION_FURY, FURY_IS_THE_END)
            d:despawn_bnpc(HEART)
            fury(d)
        end
    end } })
end

-- The Heart fallen, or its time up: he finishes what he's at and leaps to the middle.
function fury(director)
    local broken = heart
    heart = nil
    begins("fury")
    local waits = D:freeIn()
    D:usedFor(waits + FURY_AT)
    director:bnpc_control(TITAN, CONTROL_LINK, { 0, 2, broken, 1 })
    director:bnpc_control(TITAN, CONTROL_STATE, { 0, 0, 0, 0 })
    director:busy_bnpc(TITAN, waits + FURY_AT)
    focus(director)
    D:plays(director, {
        { waits + FURY_GONE, acts(TIMELINE_GONE) },
        { waits + FURY_MIDDLE, function(d) d:warp_bnpc(TITAN, MIDDLE.x, MIDDLE.y, MIDDLE.z, 0.0) end },
        { waits + FURY_TIMELINE, acts(TIMELINE_BACK) },
        { waits + FURY_AT, function(d)
            d:set_targetable(TITAN, true)
            D:music(d, BGM_FURY)
            talk(d, TALK_FURY)
            D:usedFor(LOCKS[ACTION_FURY])
            d:actor_use_action(titan, ACTION_FURY, titan)
            lastPart(d)
        end },
    })
end

-- Seconds from Earthen Fury: the whole of it once, then from the first Weight of the Land again.
function lastPart(director)
    begins("last")
    D:plays(director, {
        { FURY_STATE, function(d) d:bnpc_control(TITAN, CONTROL_STATE, { 0, 0, 16, 1 }) end },
        { FURY_OVER, function(d)
            d:scale_action(ACTION_FURY)
            d:bnpc_control(TITAN, CONTROL_STATE, { 0, 0, 16, 0 })
            d:lose_effect(titan, STATUS_INVINCIBLE)
            d:set_invulnerable(TITAN, false)
            talk(d, TALK_FURY_OVER)
            away = false
        end },
        mountain(8.8),
        tumults(12.9, 4),
        { 19.0, function(d)
            local rows = { weight(2.6, WEIGHTS_LAST) }
            for i, set in ipairs({ LINE, CLOCK_IN, LINE, DIAMOND }) do
                round(rows, ROUNDS[i], set, i == 4 and 5 or 4)
            end
            D:plays(d, rows, 255.3)
        end },
    })
end

-- The last part's four rounds, from 19.0 s after Earthen Fury (Cactbot's, each its own): the boulders, Landslide, Rock
-- and Mountain Buster, Weight of the Land, Rock Throw, the three again, Tumults (four, the last time five), Weight.
ROUNDS = {
    { 7.7, 15.7, 19.9, 23.9, 30.0, 34.5, 44.8, 48.9, 52.9, 57.0, 65.7 },
    { 70.8, 79.3, 83.5, 87.5, 93.6, 98.2, 108.4, 112.5, 116.5, 120.6, 129.3 },
    { 134.4, 142.7, 146.9, 150.9, 157.0, 161.8, 172.1, 176.2, 180.2, 184.3, 193.0 },
    { 198.1, 206.6, 210.8, 214.8, 220.9, 225.5, 235.8, 239.9, 243.9, 248.0 },
}

function round(rows, at, set, tumult)
    table.insert(rows, boulderSet(at[1], set))
    table.insert(rows, landslide(at[2]))
    table.insert(rows, buster(at[3]))
    table.insert(rows, mountain(at[4]))
    table.insert(rows, weight(at[5], WEIGHTS_LAST))
    table.insert(rows, rockThrow(at[6]))
    table.insert(rows, landslide(at[7]))
    table.insert(rows, buster(at[8]))
    table.insert(rows, mountain(at[9]))
    table.insert(rows, tumults(at[10], tumult))
    if at[11] ~= nil then
        table.insert(rows, weight(at[11], WEIGHTS_LAST))
    end
end

-- ---- The duty ----

function onActorCast(director, layout_id, action_id, actor_id, x, y, z, target_id)
    D:cast(director, layout_id, action_id, actor_id, x, y, z, target_id)
end

function onUpdate(director, health, player_health, info)
    D:update(director, health, player_health, info, function(d) byHealth(d, health[TITAN]) end)
end

function byHealth(director, hp)
    if hp == nil or D.fight ~= TITAN_BOSS.id then
        return
    end
    emptyGaols(director)
    sepulchres(director)
    if away then
        return
    end
    D:bringsBack(director, TITAN, MIDDLE, STRAYS, STOPS_AT)
    local next_leap = LEAPS[leaps + 1]
    if next_leap ~= nil and hp < next_leap.at and not D:casting() and next(boulders) == nil then
        leap(director)
    end
end

function onActorDeath(director, layout_id, position, actor_id)
    if layout_id == HEART then
        if heart ~= nil then
            fury(director)
        end
    elseif layout_id == GAOL then
        gaolBroke(director, actor_id)
    elseif boulders[layout_id] ~= nil then
        boulders[layout_id] = nil
    else
        D:died(director, layout_id, position)
    end
end

function dropAll(director)
    freeEveryone(director)
    for layout in pairs(boulders) do
        director:despawn_bnpc(layout)
    end
    boulders = {}
    director:despawn_bnpc(HEART)
    heart = nil
    director:scale_action(ACTION_FURY)
    director:party_positions(nil)
end

function theEnd(director)
    talk(director, TALK_DEFEATED)
    dropAll(director)
    titan = nil
    director:play_cutscene(CUTSCENE_END, CUTSCENE_END_PARAMS)
    director:complete_duty()
    D:after(COFFER_AFTER, function(d) d:spawn_treasure(COFFER) end)
end

-- Everyone down: as they're sent back everything of his goes, the floor is whole and the music the duty's own again
-- (how retail sets them back wasn't seen), and he comes as at the start.
function onPartyWipe(director)
    dropAll(director)
    director:despawn_bnpc(TITAN)
    D:dropHelpers(director, TITAN_BOSS)
    D:wipe(director)
    if leaps > 0 then
        D:music(director, 0)
    end
    reset(director)
    bringTitan(director)
end

-- No shortcuts in a trial.
function getDebugShortcut(id)
    return 0
end

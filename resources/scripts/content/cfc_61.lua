-- The Howling Eye (Hard) (Garuda)
--
-- From Bob's Chronofoil captures of 2026-12-30, during In for Garuda Awakening (quest 1157): f7428381 and c7913fc7 (a
-- pull of eight each, clears in 164 and 145 s) and 1fe61bf6 (his Paladin and a friend's Sage unsynced, a clear in 439
-- s: every part to its end, her sisters left standing and beaten, two rounds of whirlwinds, the Eye of the Storm.)
-- `questkit chronofoil --battle` and the visits' packets, numbers only; what neither shows is said where it's given
-- (docs/src/fork/dungeons.md).
--
-- Garuda starts at the arena's north (1.14, -1.95, -18). Each part begins with her vanishing (untargetable,
-- ActionTimeline 1415) and coming back 3.65 s later somewhere else (1416), her attacks one order all through:
--   from her pull: Friction, Downburst, Wicked Wheel, Slipstream.
--   at 90 %: Mistral Song from the north, which the four monoliths take for whoever hides behind one; six razor plumes,
--     each after a monolith; then Mistral Shriek from the middle, hid from the same way.
--   at 60 % (her line 3701): back in the middle, eight more plumes round the arena.
--   at 50 %: her line 3702 and Aerial Blast, harder the fewer monoliths stand; they crumble. She can't be hurt till her
--     line 3703. Great Whirlwinds: three circles round the arena and one in the middle, one after another, over and
--     over for 82 s; meanwhile to the south, and her sisters (her line 3704): one's red tether makes her hit harder,
--     the other's green one heals her, till each is beaten (at 1 HP) or, after 43 s, goes off with a Mistral Shriek.
--   then, over and over: whirlwinds in pairs that go round the arena with seven razor plumes and a satin one (it puts
--     to sleep), the Eye of the Storm for 73 s, and her sisters again from the east and west.
-- At 0 her last line (3705), the closing cutscene, her coffer and the duty is complete. Everyone down is a party wipe.
--
-- On the dungeon framework (`content/lib/Dungeon.lua`): her pull and talk, her helpers, the parts of her fight
-- (`newPart`, `plays`), her fall.

-- Which way players face as they come in and after a wipe: retail's.
ENTRANCE_ROTATION = -3.1391

GARUDA = 4261623
MONOLITHS = {
    { layout = 4261604, eobj = 2000646 }, { layout = 4261605, eobj = 2000647 },
    { layout = 4261606, eobj = 2000648 }, { layout = 4261607, eobj = 2000649 },
}
RAZOR_PLUME = 4261625
SATIN_PLUME = 4261629
CHIRADA = 4261632
SUPARNA = 4261631
HELPER = 4246418
HELPER_COUNT = 7
EYE_HELPER = 4261627
FLOOR = -1.85

NAME_GARUDA = 1644
TALK_MS = 5000
TALK_PULL = 3700
TALK_PLUMES = 3701
TALK_BLAST = 3702
TALK_AFTER_BLAST = 3703
TALK_SISTERS = 3704
TALK_DEFEATED = 3705

ACTION_FRICTION = 1379
ACTION_DOWNBURST = 1380
ACTION_WHEEL = 1381
ACTION_SLIPSTREAM = 1382
ACTION_SHRIEK = 1384
ACTION_BLAST = 1385
ACTION_WHIRLWIND = 1386
ACTION_EYE = 1387
ACTION_SONG = 1390
-- Each one's cast, and the lock after it.
CASTS = { [ACTION_SLIPSTREAM] = 2.48, [ACTION_BLAST] = 3.97, [ACTION_SONG] = 2.98, [ACTION_SHRIEK] = 2.98 }
LOCKS = {
    [ACTION_FRICTION] = 1.8, [ACTION_DOWNBURST] = 2.4, [ACTION_WHEEL] = 2.8, [ACTION_SLIPSTREAM] = 2.4,
    [ACTION_BLAST] = 7.1, [ACTION_SONG] = 1.8, [ACTION_SHRIEK] = 2.3,
}

-- Her parts begin as her health is down to these, in percent. For the first she vanishes 0.93 s after the lock of what
-- she did last (0.95, 0.96 and 0.93: her health went under 90 % within it each time); for the second her line's at once
-- and she vanishes when she's free; for the third at once.
SONG_AT = 90
PLUMES_AT = 60
BLAST_AT = 50

-- Vanishing and coming back, from her going (five of five), and her cast after.
TIMELINE_VANISH = 1415
TIMELINE_BACK = 1416
VANISH_TIMELINE = 0.08
VANISH_MOVES = 2.13
BACK_AFTER = 3.65
BACK_TIMELINE = 3.74
BACK_LINE = 4.34
BACK_CAST = 4.40
SONG_LANDS = 7.37
BLAST_LANDS = 8.40
NORTH = { x = 0.0, y = -1.84, z = -21.7, rotation = 0.0 }
MIDDLE = { x = 0.0, y = -1.8, z = 0.0, rotation = 0.0 }
SOUTH = { x = 0.0, y = -1.85, z = 21.74, rotation = 3.1416 }
SONG_WAITS = 0.93

-- The plumes: the log's 2120, 1412, then two at a time. The first six from where she stands, after Mistral Song; the
-- next eight at the eight spots, once she's back.
LOG_PLUMES = 2120
TIMELINE_PLUMES = 1412
PLUMES_TIMELINE = 0.09
PLUMES_AFTER_SONG = 8.68
FIRST_PLUMES = { 0.8, 2.0, 2.8 }
PLUMES_AFTER_BACK = 0.67
SECOND_PLUMES = { 0.9, 2.1, 2.9, 4.1 }
SPOTS = {
    { x = -13.1, y = -1.9, z = -14.6, rotation = 0.61 },
    { x = 14.8, y = -1.9, z = -12.8, rotation = -0.84 },
    { x = 1.2, y = -2.1, z = -19.5, rotation = 0.0 },
    { x = -2.6, y = -2.0, z = 19.4, rotation = 3.1 },
    { x = 22.3, y = -2.0, z = -0.1, rotation = -1.44 },
    { x = -19.5, y = -2.0, z = -2.3, rotation = 1.42 },
    { x = -19.1, y = -1.9, z = 10.1, rotation = 2.12 },
    { x = 12.4, y = -1.8, z = 15.2, rotation = -2.5 },
}
-- Each stands where it came out till it's first hurt, 4.9 s at the most (4.8 to 5.1), and then runs: a razor plume
-- at one of the monoliths, any of the four (where 84 of them ended, both Howling Eyes' seven captures: the nearest of
-- the four 18 times, then 19, 22 and the farthest 25), whoever hits it on the way.
PLUME_STANDS = 4.9
PLUME_ENMITY = 300
-- Her tanks keep her where she sang till the first six are on their way (she moved 4.6 s after the last two in
-- f7428381.)
STAYS_NORTH = 4.5
-- Left standing, each blows 24.9 s after it came (its timeline; fourteen razor plumes and the satin one): ActorControl
-- 31 on it 5.1 s before, and back 0.6 s after.
PLUME_SWELLS = 19.85
PLUME_BLOWN = 25.5

-- The monoliths' three states: cracked below 65 %, breaking below 35 % (between 66.8 and 57.7 %, 36.5 and 30.5: eight
-- of them), gone at 1 HP, where they're held: ActorControl 31 with the state's number, 0.09 s later its ActionTimeline;
-- the last also their EObjs' timeline state 7 (ActorControl 106) and they 2.24 s after. Those left at Aerial Blast go
-- 1.34 s after its hit, through all three.
CONTROL_STATE = 31
MONOLITH_STAGES = {
    { below = 65, state = 118, timeline = 1713 },
    { below = 35, state = 116, timeline = 1714 },
    { below = 0, state = 112, timeline = 1715 },
}
CONTROL_EOBJ_STATE = 106
EOBJ_CRUMBLED = 7
CRUMBLE_AFTER = 1.34
STAGE_TIMELINE = 0.09
MONOLITH_GONE = 2.24
-- Aerial Blast by how many still stand, times what it was with all four: 1740 then, 5891 to the Sage with one. (Two,
-- three and none are on the line between: guesses.)
BLAST_BY_STANDING = { [0] = 4.2, [1] = 3.39, [2] = 2.6, [3] = 1.8, [4] = 1.0 }
TALK_AFTER_BLAST_AFTER = 7.06

-- The Great Whirlwinds: the log's 2118, 1410, then each circle's first, and again every 6.08 s: north, southeast,
-- southwest and the middle, by her helpers' seventh to fourth, till 82 s after the log's, her sisters beaten or not
-- (but for the middle's, which ends as they come there for their Mistral Shriek.)
LOG_WHIRLWINDS = 2118
TIMELINE_WHIRLWINDS = 1410
WHIRLWINDS_FIRST = { 0.85, 2.77, 4.78, 6.79 }
WHIRLWINDS_EVERY = 6.08
WHIRLWINDS_FOR = 82.0
WHIRLWIND_RADIUS = 8.0
CIRCLES = { { 0.0, -2.08, -14.9 }, { 12.67, -1.95, 8.17 }, { -12.86, -1.94, 8.24 }, { 0.0, -1.8, -0.1 } }
-- The rounds after it: from the log's 2120 (the plumes' and 1412), pairs across from each other that go round, and the
-- middle's: { seconds, helper, x, y, z }.
PAIRS = {
    { 0.85, 3, -14.8, -2.1, -0.2 }, { 0.85, 6, 14.8, -2.2, -0.4 }, { 4.79, 2, -14.1, -1.9, -5.2 },
    { 4.79, 5, 14.6, -2.2, 3.7 }, { 6.80, 7, 0.0, -1.8, -0.1 }, { 8.77, 1, -12.4, -1.9, -8.6 },
    { 8.77, 4, 12.6, -2.0, 8.2 }, { 12.88, 7, 0.0, -1.8, -0.1 }, { 12.93, 3, -10.3, -1.9, -11.4 },
    { 12.93, 6, 9.4, -1.8, 11.6 }, { 16.86, 2, -5.8, -2.0, -14.2 }, { 16.86, 5, 5.4, -1.9, 14.2 },
    { 18.97, 7, 0.0, -1.8, -0.1 }, { 20.85, 1, 0.0, -2.1, -14.9 }, { 20.85, 4, 0.0, -2.0, 15.2 },
    { 25.01, 3, 4.8, -2.0, -14.5 }, { 25.01, 6, -6.0, -1.9, 14.2 }, { 25.01, 7, 0.0, -1.8, -0.1 },
}
-- Their plumes: two at a time at the same eight spots, one of the first two satin.
STORM_PLUMES = { 0.94, 5.77, 11.01, 15.84 }

-- Her sisters, from her vanishing: her line the first time, the log's 2121 after, 1413, they're out (seen, Appear 142,
-- 0.74 s after), and their tethers to her (ActorControl 35: channeling 11 red, 4 green), each with its status on her.
-- Whose is the red one changes: the first time Suparna's in f7428381 and 1fe61bf6, Chirada's in c7913fc7; the second
-- (once) the other way round from the first. So: either, then each time the other (a guess past the second.)
TIMELINE_SISTERS = 1413
LOG_SISTERS = 2121
SISTERS_TIMELINE = 4.43
SISTERS_COME = 5.3
SISTER_TIMELINE = 142
SISTER_APPEARS = 0.74
SISTERS_TETHERED = 7.01
CONTROL_TETHER = 35
CONTROL_UNTIE = 47 -- the line goes, with the status (retail's beaten sister sent it 24 times in a second)
RED = { channeling = 11, status = 290 }
-- What the green one gives her every 3 s (2408 to 2604.)
GREEN = { channeling = 4, status = 279, heals = 2510 }
SISTERS_AT = {
    { [CHIRADA] = { 14.97, -1.88, -12.63, -0.837 }, [SUPARNA] = { -13.48, -1.86, -14.12, 0.61 } },
    { [CHIRADA] = { 21.41, -1.85, 0.6, -1.674 }, [SUPARNA] = { -21.26, -1.83, 0.19, 1.603 } },
}
-- A sister beaten: gone 1.1 s after her fading.
SISTER_GONE = 1.1
-- Not beaten 43.3 s after they could be hit: their tethers go, they vanish as she does, come back side by side in the
-- middle, back to back, and Mistral Shriek; then they're gone. (From her vanishing.)
SISTERS_LEAVE = 49.33
SISTERS_VANISH = 0.09
SISTERS_BACK = { [CHIRADA] = { 1.0, 1.5708 }, [SUPARNA] = { -0.98, -1.5708 } }
SISTERS_FADE = 9.81

-- The Eye of the Storm: the log's 2119 and 1411, then a ring from 12 yalms out every 5.19 s, fourteen of them, drawing
-- whoever it hits in.
LOG_EYE = 2119
TIMELINE_EYE = 1411
EYE_AFTER = 0.76
EYE_EVERY = 5.19
EYES = 14

-- Her coffer, 0.1 s after her fall in f7428381, 0.3 in 1fe61bf6 (Treasure 201, layout 4300147), and the two items it
-- held in the first: a weapon and the weapon coffer 36136; the others are the rest of what the wiki lists for that
-- coffer, each with it, not recorded.
COFFER = 201
COFFER_AFTER = 0.2
LOOT = { [COFFER] = { { 9228, 36136 }, { 1674, 36136 }, { 1744, 36136 }, { 1814, 36136 }, { 1883, 36136 },
                      { 1952, 36136 }, { 2138, 36136 }, { 2205, 36136 }, { 2206, 36136 }, { 10445, 36136 },
                      { 10507, 36136 }, { 10569, 36136 }, { 14889, 36136 }, { 20360, 36136 }, { 20361, 36136 } } }

-- The closing cutscene (scene 3: 366, then 1, 18, 0, 0, as retail sent it.)
CUTSCENE_END = 366
CUTSCENE_END_PARAMS = { 1, 18, 0, 0 }

-- Her tank, a bot, brings her back to the middle once she's strayed this far (but from Mistral Song till the first
-- plumes are on their way: `stays`.)
STRAYS = 12.0
STOPS_AT = 5.0

garuda = nil
part = nil
away = false
stays = false
red = nil
monoliths = {}
stages = {}
plumes = {}
sisters = {}
whirlwinds = 0
middle_blows = true
eye = nil

DUNGEON = Dungeon.new()
D = DUNGEON

-- Garuda (`D`): brought by the script (at the start and after a wipe), with no room of her own; pulled with her line;
-- her helpers held where they stand; her fall ends the duty.
GARUDA_BOSS = D:boss({ id = 1, layout = GARUDA, middle = { x = -18.32, y = -1.04, z = -26.61 },
    helpers = { layout = HELPER, count = HELPER_COUNT }, comes_later = true, eobjs_at_setup = false, bgm = false,
    last = true, talker = { name = NAME_GARUDA, pull = TALK_PULL, ms = TALK_MS },
    on_pull = function(d) opening(d) end,
    on_death = function(d) theEnd(d) end })

function bringGaruda(director)
    garuda = director:spawn_bnpc(GARUDA) or GARUDA
    D:bringHelpers(director, GARUDA_BOSS)
    eye = director:spawn_bnpc(EYE_HELPER) or EYE_HELPER
    director:hold_bnpc(EYE_HELPER)
    monoliths = {}
    for _, monolith in ipairs(MONOLITHS) do
        director:spawn_bnpc(monolith.layout)
        director:hold_bnpc(monolith.layout)
        director:set_health_floor(monolith.layout, 1)
        monoliths[monolith.layout] = true
    end
end

function reset()
    part = nil
    away = false
    stays = false
    red = nil
    stages = {}
    plumes = {}
    sisters = {}
    whirlwinds = whirlwinds + 1
    middle_blows = true
end

function onSetup(director)
    director:set_sequence(1)
    for coffer, openings in pairs(LOOT) do
        director:treasure_loot(coffer, openings)
    end
    reset()
    bringGaruda(director)
end

-- ---- Small things ----

function talk(director, text)
    director:battle_talk(GARUDA, NAME_GARUDA, text, 0, TALK_MS)
end

function acts(timeline)
    return function(d) d:play_action_timeline(GARUDA, timeline) end
end

function uses(action)
    return function(d)
        D:usedFor((CASTS[action] or 0.0) + LOCKS[action], CASTS[action])
        d:actor_use_action(garuda, action, garuda)
    end
end

downburst, wheel, slipstream = uses(ACTION_DOWNBURST), uses(ACTION_WHEEL), uses(ACTION_SLIPSTREAM)

-- (On any of the party but whom she's fighting: all of both captures'.)
function friction(director)
    local one = D:someOf(1, GARUDA)[1]
    if one ~= nil then
        D:usedFor(LOCKS[ACTION_FRICTION])
        director:actor_use_action(garuda, ACTION_FRICTION, one.id)
    end
end

-- Her attacks from a Slipstream on, the same all through (from her pull 31.4 s in, from her return with her sisters
-- 6.45, three times to a tenth of a second): `from` seconds from now, its rows from `skip` seconds of it on. It goes
-- round every 60.3 s (a guess: no part of hers lasted so long.)
ORDER = {
    { 0.0, slipstream }, { 6.0, friction }, { 9.82, downburst }, { 16.25, wheel }, { 23.07, downburst },
    { 25.62, friction }, { 35.39, downburst }, { 38.77, slipstream }, { 44.84, friction }, { 48.65, wheel },
    { 52.6, friction },
}
ORDER_EVERY = 60.3
function order(director, from, skip)
    local rows = {}
    for _, row in ipairs(ORDER) do
        if row[1] >= (skip or 0.0) then
            table.insert(rows, { from + row[1], row[2] })
        end
    end
    D:plays(director, rows)
    D:plays(director, { { from + ORDER_EVERY, function(d) order(d, 0.0) end } })
end

-- What one part begins and the next doesn't stop, for as long as she's fought and `still()` says.
function keepsOn(director, rows, still)
    local wipes = D.wipes
    D:schedule(director, rows, function()
        return D.fight == GARUDA_BOSS.id and D.wipes == wipes and (still == nil or still())
    end, function(d, row) row[2](d) end)
end

function standingMonoliths()
    local list = {}
    for _, monolith in ipairs(MONOLITHS) do
        if monoliths[monolith.layout] then
            table.insert(list, monolith.layout)
        end
    end
    return list
end

-- Whom the party's bots hit: the satin plume before all else (it sleeps them), her sisters (the green one first: she
-- heals her), the razor plumes, then her.
function focus(director)
    local best, rank
    for _, plume in ipairs(plumes) do
        local r = plume.satin and 1 or 4
        if rank == nil or r < rank then
            best, rank = plume.id, r
        end
    end
    for _, sister in pairs(sisters) do
        local r = sister.tie == GREEN and 2 or 3
        if sister.fighting and (rank == nil or r < rank) then
            best, rank = sister.id, r
        end
    end
    director:focus_bnpc(best or GARUDA)
end

function begins(which)
    part = which
    stays = false
    D:newPart()
end

-- She vanishes and comes back at `to`.
function vanishes(director, to)
    away = true
    D:usedFor(BACK_AFTER)
    director:set_targetable(GARUDA, false)
    director:set_invulnerable(GARUDA, true)
    director:busy_bnpc(GARUDA, BACK_AFTER)
    D:plays(director, {
        { VANISH_TIMELINE, acts(TIMELINE_VANISH) },
        { VANISH_MOVES, function(d) d:warp_bnpc(GARUDA, to.x, to.y, to.z, to.rotation) end },
        { BACK_AFTER, function(d)
            d:set_targetable(GARUDA, true)
            away = false
        end },
        { BACK_TIMELINE, acts(TIMELINE_BACK) },
    })
end

function canBeHurt(director)
    director:set_invulnerable(GARUDA, false)
end

-- ---- The plumes ----

function bringPlume(director, spot, satin)
    local layout = satin and SATIN_PLUME or RAZOR_PLUME
    local id = director:spawn_bnpc(layout, spot.x, spot.y, spot.z, spot.rotation) or layout
    local plume = { id = id, satin = satin }
    table.insert(plumes, plume)
    local function there()
        for _, it in ipairs(plumes) do
            if it == plume then
                return true
            end
        end
        return false
    end
    keepsOn(director, {
        { PLUME_SWELLS, function(d) d:bnpc_control(id, CONTROL_STATE, { 0, 0, 0, 1 }) end },
        { PLUME_BLOWN, function(d) d:bnpc_control(id, CONTROL_STATE, { 0, 0, 0, 0 }) end },
    }, there)
    director:stand_till_hit(id, PLUME_STANDS)
    -- A razor plume goes for a monolith, any of them, and nothing else; with none left, and a satin one, for one of the
    -- party.
    local rocks = standingMonoliths()
    if satin or #rocks == 0 then
        local one = D:someOf(1)[1]
        director:set_hate(id, one and one.id, PLUME_ENMITY)
    else
        plume.rock = rocks[math.random(#rocks)]
        director:fixate_bnpc(id, plume.rock)
    end
    focus(director)
end

-- (The first six come out of where she stands: at the north, where she sang, twice; c7913fc7's 4.8 yalms from it, where
-- she had gone after her target.)
function whereSheIs()
    local it = D.info and D.info[GARUDA]
    if it == nil or it.x == nil then
        return NORTH
    end
    return { x = it.x, y = NORTH.y, z = it.z, rotation = it.rotation or NORTH.rotation }
end

function plumesCome(director, times, spots, satin)
    director:log_message(LOG_PLUMES, {})
    local rows = { { PLUMES_TIMELINE, acts(TIMELINE_PLUMES) } }
    for i, at in ipairs(times) do
        table.insert(rows, { at, function(d)
            local first, second = whereSheIs(), whereSheIs()
            if spots ~= nil then
                first, second = spots[2 * i - 1], spots[2 * i]
            end
            bringPlume(d, first)
            bringPlume(d, second, satin and i == 1)
        end })
    end
    keepsOn(director, rows)
end

function shuffled(list)
    local left, out = {}, {}
    for _, it in ipairs(list) do
        table.insert(left, it)
    end
    while #left > 0 do
        table.insert(out, table.remove(left, math.random(#left)))
    end
    return out
end

function plumeFell(director, id)
    for i, plume in ipairs(plumes) do
        if plume.id == id then
            table.remove(plumes, i)
            director:bnpc_control(id, CONTROL_STATE, { 0, 0, 0, 0 })
            focus(director)
            return
        end
    end
end

-- ---- The parts ----

-- Seconds from her pull.
function opening(director)
    begins("opening")
    D:plays(director, {
        { 1.1, friction }, { 8.9, downburst }, { 15.3, wheel }, { 18.2, friction }, { 23.9, downburst },
    })
    order(director, 31.35)
end

-- Seconds from Mistral Song's hit, all 1fe61bf6's, to her Mistral Shriek from the middle; then from its hit. She was at
-- 60 % 10.6 s after it: from there her order goes on, and the whole part comes again after it (guesses.)
function songPart(director)
    begins("song")
    stays = true
    vanishes(director, NORTH)
    D:plays(director, {
        { BACK_AFTER, canBeHurt },
        { BACK_CAST, uses(ACTION_SONG) },
        { SONG_LANDS, function(d)
            D:plays(d, {
                { 1.93, friction },
                { PLUMES_AFTER_SONG, function(d2)
                    plumesCome(d2, FIRST_PLUMES)
                end },
                { PLUMES_AFTER_SONG + FIRST_PLUMES[#FIRST_PLUMES] + STAYS_NORTH, function() stays = false end },
                { 12.95, downburst },
                { 19.35, wheel },
                { 22.3, friction },
                { 28.0, downburst },
                { 35.5, slipstream },
                { 41.5, friction },
                { 45.4, downburst },
                { 51.8, wheel },
                { 58.5, shriekPart },
            })
        end },
    })
end

function shriekPart(director)
    begins("shriek")
    vanishes(director, MIDDLE)
    D:plays(director, {
        { BACK_AFTER, canBeHurt },
        { BACK_CAST, uses(ACTION_SHRIEK) },
        { SONG_LANDS, function(d)
            D:plays(d, {
                { 2.6, downburst }, { 5.1, friction }, { 14.9, downburst }, { 18.3, slipstream }, { 24.4, friction },
                { 28.2, wheel }, { 34.9, songPart },
            })
        end },
    })
end

-- Seconds from her being back. Up to the second Downburst 1fe61bf6's (f7428381's had two Frictions, 4.0 and 6.8, and
-- the rest 1.8 s later); then her order.
function plumesPart(director)
    begins("plumes")
    talk(director, TALK_PLUMES)
    D:plays(director, { { D:freeIn(), function(d)
        vanishes(d, MIDDLE)
        D:plays(d, { { BACK_AFTER, function(d2)
            canBeHurt(d2)
            D:plays(d2, {
                { PLUMES_AFTER_BACK, function(d3) plumesCome(d3, SECOND_PLUMES, shuffled(SPOTS)) end },
                { 5.0, friction },
                { 12.8, downburst },
                { 19.2, wheel },
                { 22.2, friction },
                { 28.0, downburst },
            })
            order(d2, 35.4)
        end } })
    end } })
end

function blastPart(director)
    begins("blast")
    vanishes(director, MIDDLE)
    local standing = #standingMonoliths()
    D:plays(director, {
        { BACK_LINE, function(d) talk(d, TALK_BLAST) end },
        { BACK_CAST, function(d)
            d:scale_action(ACTION_BLAST, BLAST_BY_STANDING[standing])
            uses(ACTION_BLAST)(d)
        end },
        { BLAST_LANDS, afterBlast },
    })
end

-- A monolith's gone: the plumes after it turn to whoever has hurt them most, or one of the party (as it's let go, 2.3
-- to 2.7 s after it crumbled, in four captures; none to another monolith, though three stood once.)
function monolithGone(director, layout)
    director:despawn_bnpc(layout)
    for _, plume in ipairs(plumes) do
        if plume.rock == layout then
            plume.rock = nil
            local one = D:someOf(1)[1]
            director:set_hate(plume.id, one and one.id, 1)
        end
    end
end

-- A monolith goes on to stage `to`, through those before it.
function crumbles(director, monolith, to)
    local layout = monolith.layout
    for stage = (stages[layout] or 0) + 1, to do
        director:bnpc_control(layout, CONTROL_STATE, { 0, 0, MONOLITH_STAGES[stage].state })
    end
    stages[layout] = to
    if to == #MONOLITH_STAGES then
        monoliths[layout] = nil
        director:eobj_control(monolith.eobj, CONTROL_EOBJ_STATE, { EOBJ_CRUMBLED })
        keepsOn(director, { { MONOLITH_GONE, function(d) monolithGone(d, layout) end } })
    end
    keepsOn(director, { { STAGE_TIMELINE, function(d)
        d:play_action_timeline(layout, MONOLITH_STAGES[to].timeline)
    end } })
end

-- Seconds from Aerial Blast's hit: all both captures'.
function afterBlast(director)
    begins("whirlwinds")
    keepsOn(director, {
        { CRUMBLE_AFTER, function(d)
            for _, monolith in ipairs(MONOLITHS) do
                if monoliths[monolith.layout] then
                    crumbles(d, monolith, #MONOLITH_STAGES)
                end
            end
        end },
        { TALK_AFTER_BLAST_AFTER, function(d)
            canBeHurt(d)
            talk(d, TALK_AFTER_BLAST)
        end },
    })
    D:plays(director, {
        { 8.27, friction },
        { 15.06, whirlwindsCome },
        { 18.8, downburst },
        { 25.2, wheel },
        { 28.2, friction },
        { 34.0, downburst },
        { 38.3, function(d) sistersPart(d, 1) end },
    })
end

function blows(director, n, x, y, z, keeps)
    local helper = (D.helpers_of[GARUDA_BOSS.id] or {})[n]
    if helper == nil then
        return
    end
    director:warp_bnpc(helper, x, y, z, 0.0)
    director:aim_action(helper, ACTION_WHIRLWIND, x, y, z)
    director:actor_use_action(helper, ACTION_WHIRLWIND)
    if keeps ~= nil then
        -- (The bots keep out of it between two as well.)
        director:hazard(n, x, y, z, WHIRLWIND_RADIUS, keeps)
    end
end

function whirlwindsCome(director)
    whirlwinds = whirlwinds + 1
    middle_blows = true
    local this = whirlwinds
    local function blowing() return whirlwinds == this end
    director:log_message(LOG_WHIRLWINDS, {})
    local rows = { { 0.09, acts(TIMELINE_WHIRLWINDS) }, { WHIRLWINDS_FOR, whirlwindsStop } }
    for i, at in ipairs(WHIRLWINDS_FIRST) do
        local spot = CIRCLES[i]
        local function blow(d)
            if i == #CIRCLES and not middle_blows then
                return
            end
            blows(d, HELPER_COUNT + 1 - i, spot[1], spot[2], spot[3], WHIRLWINDS_EVERY + 0.5)
            keepsOn(d, { { WHIRLWINDS_EVERY, blow } }, blowing)
        end
        table.insert(rows, { at, blow })
    end
    keepsOn(director, rows, blowing)
end

-- Seconds from the log's: all 1fe61bf6's, once.
function storm(director)
    begins("storm")
    plumesCome(director, STORM_PLUMES, shuffled(SPOTS), true)
    local rows = {}
    for _, it in ipairs(PAIRS) do
        table.insert(rows, { it[1], function(d) blows(d, it[2], it[3], it[4], it[5]) end })
    end
    keepsOn(director, rows)
    D:plays(director, {
        { 4.25, downburst },
        { 10.65, wheel },
        { 13.5, friction },
        { 19.3, downburst },
        { 26.1, friction },
        { 32.9, eyeOfTheStorm },
        { 36.6, downburst },
        { 43.1, friction },
        { 48.9, downburst },
        { 53.2, function(d) sistersPart(d, 2) end },
    })
end

function eyeOfTheStorm(director)
    director:log_message(LOG_EYE, {})
    local rows = { { 0.09, acts(TIMELINE_EYE) } }
    for i = 1, EYES do
        table.insert(rows, { EYE_AFTER + EYE_EVERY * (i - 1), function(d) d:actor_use_action(eye, ACTION_EYE) end })
    end
    keepsOn(director, rows)
end

function whirlwindsStop(director)
    whirlwinds = whirlwinds + 1
    for i = 1, HELPER_COUNT do
        director:clear_hazard(i)
    end
end

-- ---- Her sisters ----

-- From her vanishing; her own order from her being back, and 65.8 s after it the next round, whatever her sisters' end:
-- the first time 1fe61bf6's whole, the second as far as she lived, to a tenth of a second the same.
function sistersPart(director, which)
    begins("sisters")
    vanishes(director, SOUTH)
    D:plays(director, {
        { BACK_AFTER, canBeHurt },
        { BACK_LINE, function(d)
            if which == 1 then
                talk(d, TALK_SISTERS)
            else
                d:log_message(LOG_SISTERS, {})
            end
        end },
        { SISTERS_TIMELINE, acts(TIMELINE_SISTERS) },
        { SISTERS_COME, function(d) bringSisters(d, which) end },
        { SISTERS_TETHERED, tether },
        { SISTERS_LEAVE, sistersLeave },
        { BACK_AFTER + 65.8, storm },
    })
    order(director, BACK_AFTER + 6.45)
end

function bringSisters(director, which)
    if red == nil then
        red = math.random(2) == 1 and CHIRADA or SUPARNA
    else
        red = red == CHIRADA and SUPARNA or CHIRADA
    end
    for _, layout in ipairs({ CHIRADA, SUPARNA }) do
        local spot = SISTERS_AT[which][layout]
        local id = director:spawn_bnpc(layout, spot[1], spot[2], spot[3], spot[4]) or layout
        sisters[layout] = { id = id, fighting = true, tie = layout == red and RED or GREEN }
        director:appear_bnpc(layout, SISTER_TIMELINE, SISTER_APPEARS)
        director:set_health_floor(layout, 1)
        director:join_fight(id, GARUDA)
    end
    focus(director)
end

function tether(director)
    for _, layout in ipairs({ SUPARNA, CHIRADA }) do
        local sister = sisters[layout]
        if sister ~= nil and sister.fighting then
            local tie = sister.tie
            director:gain_effect(garuda, tie.status, 0, 0, tie.heals and -tie.heals)
            director:bnpc_control(layout, CONTROL_TETHER, { 0, tie.channeling, garuda, 15 })
            sister.tethered = tie.status
        end
    end
end

function untether(director, layout, sister)
    if sister.tethered ~= nil then
        director:lose_effect(garuda, sister.tethered)
        director:bnpc_control(layout, CONTROL_UNTIE, { 0, 0, 0, 0 })
        sister.tethered = nil
    end
end

function sistersLeave(director)
    for _, layout in ipairs({ SUPARNA, CHIRADA }) do
        local sister = sisters[layout]
        if sister ~= nil and sister.fighting then
            sister.fighting = false
            middle_blows = false
            director:clear_hazard(HELPER_COUNT + 1 - #CIRCLES)
            untether(director, layout, sister)
            director:busy_bnpc(layout, SISTERS_FADE + SISTER_GONE)
            director:set_invulnerable(layout, true)
            local at, v = SISTERS_BACK[layout], SISTERS_VANISH
            keepsOn(director, {
                { v, function(d) d:set_targetable(layout, false) end },
                { v + VANISH_TIMELINE, function(d) d:play_action_timeline(layout, TIMELINE_VANISH) end },
                { v + VANISH_MOVES, function(d) d:warp_bnpc(layout, at[1], MIDDLE.y, 0.03, at[2]) end },
                { v + BACK_AFTER, function(d) d:set_targetable(layout, true) end },
                { v + BACK_TIMELINE, function(d) d:play_action_timeline(layout, TIMELINE_BACK) end },
                { v + BACK_CAST, function(d) d:actor_use_action(sister.id, ACTION_SHRIEK) end },
                { SISTERS_FADE, function(d)
                    d:set_targetable(layout, false)
                    d:fade_out_bnpc(layout)
                end },
                { SISTERS_FADE + SISTER_GONE, function(d) d:despawn_bnpc(layout) end },
            })
        end
    end
    focus(director)
end

-- At 1 HP a sister's beaten: she can't be hit, fades, what she gave Garuda is gone at once, and she with it.
function sisterBeaten(director, layout)
    local sister = sisters[layout]
    if sister == nil or not sister.fighting then
        return
    end
    sister.fighting = false
    director:set_targetable(layout, false)
    director:set_invulnerable(layout, true)
    director:busy_bnpc(layout, 2.0)
    director:fade_out_bnpc(layout)
    untether(director, layout, sister)
    keepsOn(director, { { SISTER_GONE, function(d) d:despawn_bnpc(layout) end } })
    focus(director)
end

-- ---- The duty ----

function onActorCast(director, layout_id, action_id, actor_id, x, y, z, target_id)
    D:cast(director, layout_id, action_id, actor_id, x, y, z, target_id)
end

function onHealthFloor(director, layout_id, actor_id)
    for _, monolith in ipairs(MONOLITHS) do
        if monolith.layout == layout_id and monoliths[layout_id] then
            crumbles(director, monolith, #MONOLITH_STAGES)
        end
    end
    sisterBeaten(director, layout_id)
end

function onUpdate(director, health, player_health, info)
    D:update(director, health, player_health, info, function(d) byHealth(d, health) end)
end

function byHealth(director, health)
    local hp = health[GARUDA]
    if hp == nil or D.fight ~= GARUDA_BOSS.id then
        return
    end
    for _, monolith in ipairs(MONOLITHS) do
        local layout, rock = monolith.layout, health[monolith.layout]
        local to = 0
        for stage = 1, #MONOLITH_STAGES - 1 do
            if monoliths[layout] and rock ~= nil and rock < MONOLITH_STAGES[stage].below then
                to = stage
            end
        end
        if to > (stages[layout] or 0) then
            crumbles(director, monolith, to)
        end
    end
    if away or D:casting() then
        return
    end
    local early = part == "opening" or part == "song" or part == "shriek"
    if (early or part == "plumes") and not stays then
        D:bringsBack(director, GARUDA, MIDDLE, STRAYS, STOPS_AT)
    end
    if (early or part == "plumes") and hp < BLAST_AT then
        blastPart(director)
    elseif early and hp < PLUMES_AT then
        plumesPart(director)
    elseif part == "opening" and hp < SONG_AT then
        begins("to the song")
        D:plays(director, { { D:freeIn() + SONG_WAITS, songPart } })
    end
end

function onActorDeath(director, layout_id, position, actor_id)
    if layout_id == RAZOR_PLUME or layout_id == SATIN_PLUME then
        plumeFell(director, actor_id)
    else
        D:died(director, layout_id, position)
    end
end

function dropAll(director)
    director:despawn_bnpc(RAZOR_PLUME)
    director:despawn_bnpc(SATIN_PLUME)
    director:despawn_bnpc(CHIRADA)
    director:despawn_bnpc(SUPARNA)
    director:despawn_bnpc(EYE_HELPER)
    plumes = {}
    sisters = {}
    whirlwindsStop(director)
    director:scale_action(ACTION_BLAST)
end

function theEnd(director)
    talk(director, TALK_DEFEATED)
    dropAll(director)
    garuda = nil
    director:complete_duty()
    director:play_cutscene(CUTSCENE_END, CUTSCENE_END_PARAMS)
    D:after(COFFER_AFTER, function(d) d:spawn_treasure(COFFER) end)
end

-- Everyone down: as they're sent back everything of hers goes, the monoliths stand whole again, and she comes as at the
-- start.
function onPartyWipe(director)
    dropAll(director)
    for _, monolith in ipairs(MONOLITHS) do
        director:despawn_bnpc(monolith.layout)
        director:eobj_control(monolith.eobj, CONTROL_EOBJ_STATE, { 0 })
    end
    director:despawn_bnpc(GARUDA)
    D:dropHelpers(director, GARUDA_BOSS)
    D:wipe(director)
    reset()
    bringGaruda(director)
end

-- No shortcuts in a trial.
function getDebugShortcut(id)
    return 0
end

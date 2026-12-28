-- Quest battle 161: The Crimson Duelist (JobRdm501_02577, the Red Mage's second quest, patch 4.0, level 50.)
-- It takes place in territory 668 (ContentFinderCondition 458), its NPCs layer QB_JobRdm501_001 of territory_668.
-- X'rhun Tia (6798) fights beside you, twice brought out; against you three waves of what the summoner (6782) sent,
-- then three more on the way to him, a barrier across it after each, then what he calls (6778). Layout IDs, levels,
-- HP, positions, display flags, looks, the start spot and whom each goes for first are retail's: Bob's Chronofoil
-- captures of 2026-12-27, 5f05f877, df31880a and 60bb0f75, three characters' wins as a Red Mage and one loss of the
-- third's (`questkit chronofoil --battle`.)
--
-- Retail's flow (seconds from scene 60000 or from the sequence before):
--   0       sequence 2; everyone sets off 2.1 s in; talk 78 at 5.05
--   all but one of a wave down (2.0 s after the fall): sequence 3 and the next wave 0.3 s later, talk 79 5.1 s after;
--           again: sequence 4 and the third wave (the one left was the thaumaturge all eight times)
--   everyone of the third down, seen as the next is defeated: sequence 5 with scene 5, whoever is left fades
--   the scene over: sequence 6, you're put in the valley, X'rhun runs ahead to its bend 2.9 s after and waits there;
--           talk 83 5.06 s after
--   you come up to him (event range 6794489): sequence 7, the three beyond fight
--   the last of the three at 0: sequence 8 and 9, the barrier behind them opens (EObj 2002872), the next three and a
--           ball of aether 0.3 s later, which goes on ahead; talk 84 5.0 s after
--   the same again: 10 and 11 with talk 85, then 12 and 13 with the summoner, the shape by him (6863) and talk 86
--   you strike the summoner: sequence 14; he begins 7871 0.7 s after and a line ties him to the shape 0.4 s later;
--           talks 87 and 88 2.05 and 7.1 s after
--   7871 done (he dies of it): sequence 15, a last ball of aether 0.3 s later, whose 3269 comes 4.0 s after that
--   0.2 s after 3269: sequence 16, the aether and the shape fade, the hound 0.2 s later; talk 89 5.1 s after
--   the hound's 7873 lands: sequence 17 (the first time; talk 93 2.04 s after), and 0.4 s later what it leaves (6784)
--           where you stood as it began
--   the hound at 0: sequence 18, "Duty Complete", then the battle's scene 18; the quest goes to 3.
-- X'rhun's lines on your mana come by the same three rules in each half (90, 91, 92 in the first; 94, 95, 96 in the
-- second): 92 and 96 0.65 s after the half's first Enchanted Riposte and not after another, 94 as both your manas
-- reached 80, three times (83, 85 and 85, 80 among them; not at 83, 79); 90 wasn't said at 53, 53 nor at 70, 73.
-- The loss: at the player's fall sequence 254, and out 5.07 s after (60bb0f75, with the third wave out.)
--
-- Not seen on retail, so guessed: 90 comes at 80 and 80 as 94 did; 91 and 95 when one mana is 30 or more ahead of the
-- other (what the client marks as uneven; it was 24 apart at the most here, and nothing was said); X'rhun's fall loses
-- the battle, with talk 97; the summoner killed before his 7871 is done brings the hound all the same.

START_POSITION = { x = -503.879, y = -19.479, z = 41.255 }
START_ROTATION = 0.1708
OPENING_SCENE_FLAGS = 0xF8402EFB

XRHUN_FIRST = 6794090
XRHUN = 6794148
IMP_FIRST = 6794085
SUMMONER = 6794203
SHAPE = 6797004
HOUND = 6794201
AETHER = 6797750
ORB_LAST = 6796966

-- The first half's waves, and whom each of it goes for (the target its spawn named; nil is the player.)
WAVES_FIRST = {
    { { IMP_FIRST, XRHUN_FIRST }, { 6794086, XRHUN_FIRST }, { 6794087, XRHUN_FIRST } },
    { { 6794399, nil }, { 6794398, nil }, { 6794397, XRHUN_FIRST } },
    { { 6794403, XRHUN_FIRST }, { 6794402, XRHUN_FIRST }, { 6794401, nil }, { 6794400, nil } },
}
-- The second half's: who, the barrier that opens as they come, the aether that goes on ahead by where.
WAVES_SECOND = {
    { foes = { { 6794183, nil }, { 6794184, nil }, { 6794185, XRHUN } } },
    { foes = { { 6794188, nil }, { 6794187, nil }, { 6794189, XRHUN } }, barrier = 7021131, orb = 6796963 },
    { foes = { { 6794191, nil }, { 6794192, nil }, { 6794193, XRHUN } }, barrier = 7021132, orb = 6796964 },
    { foes = { { SUMMONER, nil } }, barrier = 7021133, orb = 6796965 },
}
IMPS = { IMP_FIRST, 6794086, 6794399, 6794398, 6794403, 6794402, 6794401 }
MAGES = { 6794185, 6794189, 6794193 }

-- The way each ball of aether went (its ActorMoves, to 0.4 yalms), 6 yalms a second.
ORB_SPEED = 6.0
ORB_WAYS = {
    [6796963] = {
        { -536.13, -19.67, 97.28 }, { -533.71, -20.16, 100.05 }, { -513.36, -22.26, 108.6 }, { -496.76, -23.03, 97.52 },
        { -492.39, -23.67, 94.22 }, { -488.88, -23.88, 90.07 }, { -479.45, -26.2, 78.9 }, { -475.85, -25.59, 74.63 },
        { -468.89, -26.2, 66.42 }, { -461.36, -26.75, 59.04 }, { -456.47, -28.95, 54.25 }, { -446.22, -28.4, 43.56 },
        { -442.62, -28.82, 39.54 }, { -439.2, -28.52, 35.11 }, { -437.16, -27.76, 29.92 }, { -434.32, -27.91, 12.59 },
    },
    [6796964] = {
        { -490.99, -23.7, 92.73 }, { -479.82, -26.17, 80.49 }, { -474.81, -25.47, 75.0 }, { -473.93, -26.08, 74.02 },
        { -461.33, -26.87, 60.2 }, { -455.31, -29.07, 53.64 }, { -446.49, -28.4, 43.96 }, { -444.02, -28.89, 41.28 },
        { -439.51, -28.55, 35.51 }, { -436.27, -27.57, 26.96 }, { -434.23, -28.15, 16.1 }, { -432.46, -27.73, 6.91 },
    },
    [6796965] = {
        { -461.57, -26.72, 59.25 }, { -456.66, -28.89, 54.4 }, { -446.31, -28.4, 43.63 }, { -443.84, -28.92, 41.06 },
        { -439.35, -28.52, 35.29 }, { -436.03, -27.7, 28.67 }, { -432.03, -28.58, 20.28 }, { -429.13, -28.43, 14.21 },
    },
    [ORB_LAST] = { { -427.08, -28.18, 8.13 } },
}
-- X'rhun's run ahead to the bend, and the one after the last barrier to within reach of the summoner.
XRHUN_AHEAD = { { -541.22, -17.41, 62.36 }, { -546.53, -16.98, 68.31 } }
XRHUN_TO_SUMMONER = {
    { -472.86, -25.96, 70.08 }, { -462.64, -26.6, 59.59 }, { -457.97, -28.43, 54.12 }, { -450.92, -28.34, 45.82 },
    { -432.97, -29.16, 37.28 },
}
XRHUN_SPEED = 6.0

AFTER_SCENE_POSITION = { x = -535.034, y = -17.407, z = 52.238 }
AFTER_SCENE_ROTATION = -0.778
-- Event range 6794489 (half its sides, and how it's turned), in the territory's own layout: the client doesn't report
-- it.
BEND = { x = -543.42, y = -14.317, z = 67.81, along = 2.922, up = 4.486, across = 9.428, turned = -1.4133 }

QUEST_SEQUENCE_AFTER_WIN = 3
SEQUENCE_FIRST = 2
SEQUENCE_SCENE = 5
SEQUENCE_VALLEY = 6
SEQUENCE_BEND = 7
SEQUENCE_SUMMONER_THERE = 13
SEQUENCE_SUMMONER = 14
SEQUENCE_CALLED = 15
SEQUENCE_HOUND = 16
SEQUENCE_AETHER = 17
SEQUENCE_WON = 18
SEQUENCE_FAILED = 0xFE
CUTSCENE = 5
CUTSCENE_FLAGS = 0xF8402EFB
FINISH_SCENE = 18
FINISH_SCENE_FLAGS = 0xF8406FFF
FAIL_DELAY_UPDATES = 11

ACTION_ENCHANTED_RIPOSTE = 7527
ACTION_SLABBER = 7873
ACTION_LAST_AETHER = 3269

-- ActorControls: the weapon out (0, its third argument 1); 35, a line to another (Channeling row 14); and the barriers'
-- (EObj 2002872, three of them): 409, their shared group's timelines, 4 as the fight begins, 2 in the valley, 8 to
-- open.
CONTROL_WEAPON = 0
CONTROL_LINE = 35
LINE_CHANNELING = 14
LINE_LAST_ARGUMENT = 15
CONTROL_BARRIER = 409
DIRECTOR_ID = 0x800600A1
BARRIERS = { 7021131, 7021132, 7021133 }
BARRIER_FIRST_HALF = 4
BARRIER_SHUT = 2
BARRIER_OPEN = 8

SPEAKER_FIRST = { layout = XRHUN_FIRST, name = 6342 }
SPEAKER_SECOND = { layout = XRHUN, name = 6342 }
SPEAKER_SUMMONER = { layout = SUMMONER, name = 6786 }
-- X'rhun's lines on your mana, by half.
MANA_LINES = {
    { speaker = SPEAKER_FIRST, high = 90, uneven = 91, used = 92 },
    { speaker = SPEAKER_SECOND, high = 94, uneven = 95, used = 96 },
}
MANA_HIGH = 80
MANA_UNEVEN = 30

-- Timers, in updates (half a second each). A timer of n fires n / 2 s after it's set by another timer or in onUpdate,
-- (n - 1) / 2 s after it's set before the next update (onCommence, onActorDeath, onSceneFinished.)
SETS_OFF_AFTER = 2.1
STANDS = 5.0
HOUND_STANDS = 2.6
AETHER_STANDS = 4.8
WAVE_AFTER = 1
TALK_AFTER = 4
TALK_WAVE_AFTER = 10
TALK_VALLEY_AFTER = 11
AHEAD_AFTER = 2.9
LINE_AFTER = 2
LAST_AETHER_AFTER = 8
SLABBER_LANDS = 6

BATTLE = Battle.new()
BATTLE:ally(XRHUN_FIRST, { role = "dps", split = false, focus = { "imps", "adds" }, order = "nearest", range = 3 })
BATTLE:ally(XRHUN, { role = "dps", split = false, focus = { "mages", "boss", "adds" }, order = "nearest", range = 3 })
local groups = {}
for _, imp in ipairs(IMPS) do
    groups[imp] = "imps"
end
for _, mage in ipairs(MAGES) do
    groups[mage] = "mages"
end
for _, wave in ipairs(WAVES_FIRST) do
    for _, foe in ipairs(wave) do
        BATTLE:enemy(foe[1], { group = groups[foe[1]] or "adds", attacks = foe[2], stands_for = STANDS })
    end
end
for number, wave in ipairs(WAVES_SECOND) do
    for _, foe in ipairs(wave.foes) do
        -- (The three beyond the bend stand till you come to it, the summoner till he's struck.)
        local waits = number == 1 or foe[1] == SUMMONER
        BATTLE:enemy(foe[1], {
            group = groups[foe[1]] or (foe[1] == SUMMONER and "boss") or "adds",
            attacks = foe[2],
            stands_for = STANDS,
            passive = waits,
            unaware = waits,
        })
    end
end
BATTLE:enemy(HOUND, { group = "boss", attacks = XRHUN, stands_for = HOUND_STANDS })
BATTLE:enemy(AETHER, { group = "adds", stands_for = 0 })

local over = false
local fail_in = nil
local phase = 1
local half = 1
local wave = 1
-- How many of the first half's have been defeated (`counted`.)
local defeated = 0
-- The last of the half's waves that's out.
local waves_came = 1
local standing = {}
local timers = {}
local said = {}
local summoner_there = false
local shape = 0

function after(updates, fn)
    table.insert(timers, { updates, fn })
end

function runTimers(director)
    local current = timers
    timers = {}
    for _, timer in ipairs(current) do
        timer[1] = timer[1] - 1
        if timer[1] <= 0 then
            timer[2](director)
        else
            table.insert(timers, timer)
        end
    end
end

function say(director, speaker, text)
    director:battle_talk(speaker.layout, speaker.name, text, 0)
end

function talks(lines)
    for _, line in ipairs(lines) do
        after(line[1], function(d) say(d, line[2], line[3]) end)
    end
end

function sequence(director, value)
    phase = value
    director:set_sequence(value)
end

function barrier(director, layout, state)
    director:eobj_control(layout, CONTROL_BARRIER, { state, DIRECTOR_ID })
end

-- A wave's, counted from now, out a moment later.
function bringOut(foes)
    local layouts = {}
    standing = {}
    for _, foe in ipairs(foes) do
        table.insert(layouts, foe[1])
        standing[foe[1]] = true
    end
    after(WAVE_AFTER, function(d)
        BATTLE:spawn(d, layouts)
        waves_came = wave
    end)
end

function left()
    local count = 0
    for _ in pairs(standing) do
        count = count + 1
    end
    return count
end

-- An orb of aether, on its way to the summoner.
function orb(layout)
    after(WAVE_AFTER, function(d)
        d:spawn_bnpc(layout)
        d:hold_bnpc(layout)
        d:sweep_bnpc_path(layout, ORB_WAYS[layout], ORB_SPEED, 0.1)
    end)
end

function onSetup(director)
    director:set_sequence(1)
    BATTLE:spawn(director, { XRHUN_FIRST })
    local layouts = {}
    for _, foe in ipairs(WAVES_FIRST[1]) do
        table.insert(layouts, foe[1])
        standing[foe[1]] = true
    end
    BATTLE:spawn(director, layouts)
end

function onCommence(director)
    sequence(director, SEQUENCE_FIRST)
    for _, layout in ipairs(BARRIERS) do
        barrier(director, layout, BARRIER_FIRST_HALF)
    end
    director:root_bnpc(XRHUN_FIRST, SETS_OFF_AFTER)
    for _, foe in ipairs(WAVES_FIRST[1]) do
        director:root_bnpc(foe[1], SETS_OFF_AFTER)
    end
    talks({ { TALK_VALLEY_AFTER, SPEAKER_FIRST, 78 } })
end

-- Enough of a first half's wave are down: the next, or the scene.
function nextFirst(director)
    if over or half ~= 1 then
        return
    end
    wave = wave + 1
    if wave > #WAVES_FIRST then
        cutscene(director)
        return
    end
    sequence(director, SEQUENCE_FIRST + wave - 1)
    bringOut(WAVES_FIRST[wave])
    if wave == 2 then
        talks({ { TALK_WAVE_AFTER, SPEAKER_FIRST, 79 } })
    end
end

function cutscene(director)
    timers = {}
    half = 0
    sequence(director, SEQUENCE_SCENE)
    director:play_scene(CUTSCENE, CUTSCENE_FLAGS)
    local here = {}
    for layout, _ in pairs(BATTLE.alive) do
        table.insert(here, layout)
        director:hold_bnpc(layout)
        director:fade_out_bnpc(layout)
    end
    after(1, function(d)
        BATTLE:remove(d, here)
        half = 2
        wave = 1
        standing = {}
        local layouts = { XRHUN }
        for _, foe in ipairs(WAVES_SECOND[1].foes) do
            table.insert(layouts, foe[1])
            standing[foe[1]] = true
        end
        BATTLE:holdBack({ XRHUN })
        BATTLE:spawn(d, layouts)
        d:hold_bnpc(XRHUN)
    end)
end

function onSceneFinished(director, scene)
    if over or scene ~= CUTSCENE or phase ~= SEQUENCE_SCENE then
        return
    end
    director:warp_players(AFTER_SCENE_POSITION.x, AFTER_SCENE_POSITION.y, AFTER_SCENE_POSITION.z,
        AFTER_SCENE_ROTATION)
    sequence(director, SEQUENCE_VALLEY)
    for _, layout in ipairs(BARRIERS) do
        barrier(director, layout, BARRIER_SHUT)
    end
    after(2, function(d) d:bnpc_control(XRHUN, CONTROL_WEAPON, { 1, 1, 1 }) end)
    director:sweep_bnpc_path(XRHUN, XRHUN_AHEAD, XRHUN_SPEED, AHEAD_AFTER)
    talks({ { TALK_VALLEY_AFTER, SPEAKER_SECOND, 83 } })
end

-- Whether someone is inside the bend's event range.
function atTheBend(place)
    if place == nil or place.x == nil or math.abs(place.y - BEND.y) > BEND.up then
        return false
    end
    local dx, dz = place.x - BEND.x, place.z - BEND.z
    local cos, sin = math.cos(BEND.turned), math.sin(BEND.turned)
    return math.abs(dx * cos - dz * sin) <= BEND.along and math.abs(dx * sin + dz * cos) <= BEND.across
end

function bend(director)
    sequence(director, SEQUENCE_BEND)
    director:hold_bnpc(XRHUN, false)
    for _, foe in ipairs(WAVES_SECOND[1].foes) do
        BATTLE:engage(director, { foe[1] }, foe[2])
    end
    BATTLE:release(director, { XRHUN })
end

-- A second half's wave all down: its two sequences in one go, the way open, the next and the aether on ahead.
function nextSecond(director)
    wave = wave + 1
    local coming = WAVES_SECOND[wave]
    sequence(director, SEQUENCE_BEND + 2 * wave - 3)
    sequence(director, SEQUENCE_BEND + 2 * wave - 2)
    barrier(director, coming.barrier, BARRIER_OPEN)
    bringOut(coming.foes)
    orb(coming.orb)
    talks({ { TALK_WAVE_AFTER, SPEAKER_SECOND, 82 + wave } })
    if wave == #WAVES_SECOND then
        -- X'rhun comes up to within reach and leaves the first blow to you.
        BATTLE:holdBack({ XRHUN })
        director:hold_bnpc(XRHUN)
        director:sweep_bnpc_path(XRHUN, XRHUN_TO_SUMMONER, XRHUN_SPEED, 1.4)
        after(WAVE_AFTER, function(d)
            shape = d:spawn_bnpc(SHAPE)
            d:hold_bnpc(SHAPE)
            summoner_there = true
        end)
    end
end

function summonerStruck(director)
    sequence(director, SEQUENCE_SUMMONER)
    BATTLE:engage(director, { SUMMONER })
    director:hold_bnpc(XRHUN, false)
    BATTLE:release(director, { XRHUN })
    after(LINE_AFTER, function(d)
        if BATTLE.alive[SUMMONER] then
            d:bnpc_control(SUMMONER, CONTROL_LINE, { 0, LINE_CHANNELING, shape, LINE_LAST_ARGUMENT })
        end
    end)
    talks({ { TALK_AFTER, SPEAKER_SECOND, 87 }, { 14, SPEAKER_SUMMONER, 88 } })
end

-- His call is done, and he with it: the last of the aether, then what he called.
function called(director)
    sequence(director, SEQUENCE_CALLED)
    orb(ORB_LAST)
    after(WAVE_AFTER + LAST_AETHER_AFTER, function(d)
        d:use_action(ORB_LAST, ACTION_LAST_AETHER, ORB_LAST)
        sequence(d, SEQUENCE_HOUND)
        local gone = { SHAPE, ORB_LAST, 6796963, 6796964, 6796965 }
        for _, layout in ipairs(gone) do
            d:fade_out_bnpc(layout)
        end
        after(2, function(d2)
            for _, layout in ipairs(gone) do
                d2:despawn_bnpc(layout)
            end
        end)
        after(WAVE_AFTER, function(d2) BATTLE:spawn(d2, { HOUND }) end)
        talks({ { TALK_WAVE_AFTER, SPEAKER_SECOND, 89 } })
    end)
end

-- The hound's Slabber is aimed where you stand as it begins, and leaves something there.
function onActorCast(director, layout_id, action_id, actor_id, x, y, z)
    if over or layout_id ~= HOUND or action_id ~= ACTION_SLABBER or x == nil then
        return
    end
    after(SLABBER_LANDS, function(d)
        if not BATTLE.alive[HOUND] then
            return
        end
        if phase == SEQUENCE_HOUND then
            sequence(d, SEQUENCE_AETHER)
            talks({ { TALK_AFTER, SPEAKER_SECOND, 93 } })
        end
        after(WAVE_AFTER, function(d2)
            if not BATTLE.alive[AETHER] then
                BATTLE:spawn(d2, { AETHER }, { x = x, y = y, z = z })
                d2:busy_bnpc(AETHER, AETHER_STANDS)
            end
        end)
    end)
end

-- What X'rhun has to say on your mana, each once.
function manaLine(director, which)
    local lines = MANA_LINES[half]
    if lines == nil or said[lines[which]] or phase == SEQUENCE_SCENE or phase == SEQUENCE_VALLEY then
        return
    end
    said[lines[which]] = true
    say(director, lines.speaker, lines[which])
end

function onPlayerAction(director, actor_id, action_id)
    if over or action_id ~= ACTION_ENCHANTED_RIPOSTE then
        return
    end
    after(2, function(d) manaLine(d, "used") end)
end

function mana(director, player)
    local gauge = player ~= nil and player.gauge or nil
    if gauge == nil then
        return
    end
    local white, black = gauge.white_mana or 0, gauge.black_mana or 0
    if white >= MANA_HIGH and black >= MANA_HIGH then
        manaLine(director, "high")
    elseif math.abs(white - black) >= MANA_UNEVEN then
        manaLine(director, "uneven")
    end
end

function won(director)
    over = true
    timers = {}
    sequence(director, SEQUENCE_WON)
    director:complete_quest_battle(QUEST_SEQUENCE_AFTER_WIN, false, FINISH_SCENE, FINISH_SCENE_FLAGS)
end

function lost(director)
    if over then
        return
    end
    over = true
    timers = {}
    director:set_sequence(SEQUENCE_FAILED)
    fail_in = FAIL_DELAY_UPDATES
end

function onUpdate(director, health, player_health, info)
    if fail_in ~= nil then
        fail_in = fail_in - 1
        if fail_in <= 0 then
            fail_in = nil
            director:fail_quest_battle()
        end
        return
    end
    if over then
        return
    end
    info = info or {}
    runTimers(director)
    if over then
        return
    end
    if phase == SEQUENCE_VALLEY and atTheBend(info.player) then
        bend(director)
    end
    if phase == SEQUENCE_SUMMONER_THERE and summoner_there then
        local summoner = info[SUMMONER]
        if summoner ~= nil and (summoner.target ~= nil or summoner.hp < summoner.max_hp) then
            summonerStruck(director)
        end
    end
    mana(director, info.player)
    BATTLE:update(director, health, player_health, info)
end

function onActorDeath(director, layout_id, position)
    if over then
        return
    end
    BATTLE:died(director, layout_id)
    if layout_id == XRHUN_FIRST or layout_id == XRHUN then
        say(director, layout_id == XRHUN and SPEAKER_SECOND or SPEAKER_FIRST, 97)
        lost(director)
        return
    end
    if layout_id == HOUND then
        won(director)
        return
    end
    if half == 1 then
        if wave < #WAVES_FIRST then
            BATTLE:atDefeated(counted)
        elseif waves_came == wave and BATTLE:enemiesLeft() == 0 then
            BATTLE:atNextLook(nextFirst)
        end
        return
    end
    if not standing[layout_id] then
        return
    end
    standing[layout_id] = nil
    if layout_id == SUMMONER then
        called(director)
    elseif left() == 0 then
        nextSecond(director)
    end
end

-- One more of the first two waves' defeated: all but one of those who came, whichever wave's, bring the next (the 2nd
-- of 3, the 5th of 6.)
function counted(director)
    defeated = defeated + 1
    local out = 0
    for n = 1, wave do
        out = out + #WAVES_FIRST[n]
    end
    if half == 1 and wave < #WAVES_FIRST and defeated >= out - 1 then
        nextFirst(director)
    end
end

-- Losing sends you back to where you entered, still on the same step of the quest, so you can try again.
function onPlayerDeath(director)
    lost(director)
end

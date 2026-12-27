-- Quest battle 25: Axe in the Stone (ClsExc050_00313, the Marauders' level 5 quest): four waves of megalocrabs.
-- It takes place in territory 262, taken to be a copy of Lower La Noscea (the quest's megalocrab nest and its event
-- range are Lower La Noscea's, and retail put the player by them), so its NPCs live in the sea_s1f2 drop-in (layer
-- QB_ClsExc050_001): layout IDs, levels, HP, positions, gear and flags are retail's (Bob's Chronofoil capture
-- 0cafbf61 of 2026-11-17, `questkit chronofoil --battle 0.15`, ContentFinderCondition 328: one run, won in 110 s, a
-- Marauder of 8). A conjurer (4107368, base 713, level 35, 1220 HP) fights beside you from the start, a marauder
-- (4107369, base 715, level 40, 1601 HP) from the third wave; the small crabs (base 714, level 5, 65 HP) go for you,
-- the big ones (base 957, level 15, 797 HP) for the allies: the first two waves' for the conjurer, the later ones'
-- for the marauder.
--
-- Timed against both runs (seconds from the fight starting, the director's scene 60000; Bob's Chronofoil captures
-- 0cafbf61 and e0ec7ded of 2026-12-27, the second won in 141 s by a Marauder of 5):
--   0      sequence 2; the conjurer, a big crab (4107432) and two small ones (4107370, 4107372) are there from the
--          zone-in, and nobody moves yet
--   3.08   sequence 3: they set on each other; the conjurer's 84 5.1 s later and 85 5.0 s after that
--   the 2nd enemy defeated, big or small (36.6; 45.0): sequence 4 and the second wave 0.4 s later (a big one, three
--          small)
--   the 5th (57.6; 92.2): sequence 5 and the third wave (two big, three small) with the marauder, who uses Defiance as
--          he sets off, 4.9 s after he came; his 86 10.0 s after the sequence
--   the 10th (84.6; 116.7): sequence 6 and the fourth wave (a big one, three small); the marauder's 87 5.0 s later
--   everyone down (109.5; 140.8): sequence 7 and "Duty Complete", then the battle's scene 7 (0xF8402EFB) 3.6 s later;
--          the quest moves to 255
-- The waves came with those Defeateds to 0.01 s (Battle:atDefeated), the win as an earlier body was taken away with
-- everyone at 0, 1.8 and 0.4 s after the last fall (Battle:atNextLook.) (Before the second run this counted the small
-- ones down, two, four and eight, which fits the first as well; in the second the 5th was a big one with three small
-- ones defeated.)
-- Waves that come stand 5 s before they set off (Battle's arrivals.)

-- Where retail puts the player and which way they face: their arrival in the capture.
START_POSITION = { x = 158.82, y = 33.73, z = 89.79 }
START_ROTATION = 0.436
-- Retail's opening scene 1 here.
OPENING_SCENE_FLAGS = 0xF841AEFB

BNPC_CONJURER = 4107368
BNPC_MARAUDER = 4107369
SMALL = "small"
BIG = "big"
-- The marauder's first, and the one the conjurer is sent after as it comes.
MARAUDERS = 4107434
LAST_BIG = 4107437
-- Each wave: its big crabs (and whom they go for), its small ones, in the order retail brought them out, and how many
-- enemies defeated in all bring the next.
WAVES = {
    { big = { 4107432 }, small = { 4107370, 4107372 }, attacks = BNPC_CONJURER, next_at = 2 },
    { big = { 4107433 }, small = { 4107420, 4107419, 4107418 }, attacks = BNPC_CONJURER, next_at = 5, sequence = 4 },
    { big = { 4107435, MARAUDERS }, small = { 4107423, 4107422, 4107421 }, attacks = BNPC_MARAUDER, next_at = 10,
        sequence = 5 },
    { big = { LAST_BIG }, small = { 4107426, 4107428, 4107427 }, attacks = BNPC_MARAUDER, sequence = 6 },
}
MARAUDER_COMES_WITH = 3
ACTION_DEFIANCE = 48

QUEST_SEQUENCE_AFTER_WIN = 255
SEQUENCE_START = 1
SEQUENCE_FIGHTING = 2
SEQUENCE_ENGAGED = 3
SEQUENCE_WON = 7
SEQUENCE_FAILED = 0xFE
FINISH_SCENE = 7
FINISH_SCENE_FLAGS = 0xF8402EFB
FAIL_DELAY_UPDATES = 12

-- Timers, in updates (half a second each.)
ENGAGE_AFTER = 7
WAVE_AFTER = 1
DEFIANCE_AFTER = 10
-- The first big one's 567 waits (5.6 s after they set on each other, both runs; a later one's comes with its first
-- swing.)
FIRST_567_AFTER = 5.5

-- The battle talk (the content's text IDs and the speakers' BNpcNames, retail's; no portrait.)
SPEAKER_CONJURER = { layout = BNPC_CONJURER, name = 824, icon = 0 }
SPEAKER_MARAUDER = { layout = BNPC_MARAUDER, name = 826, icon = 0 }

BATTLE = Battle.new()
BATTLE:ally(BNPC_CONJURER, {
    role = "support",
    -- Whoever came first, big or small (the second wave's last small ones before the third's big ones, both runs), but
    -- the last big one from the moment it comes, whoever else is up. Her Cure is her timeline's.
    focus = { "last", "any" },
    range = 14,
})
BATTLE:ally(BNPC_MARAUDER, { role = "tank", focus = { "marauders", BIG, SMALL }, order = "oldest" })
for n, wave in ipairs(WAVES) do
    -- The first wave stands there from the start and waits for sequence 3.
    local waits = n == 1
    for _, layout in ipairs(wave.big) do
        local group = { BIG, layout == MARAUDERS and "marauders" or layout == LAST_BIG and "last" or BIG }
        BATTLE:enemy(layout, { group = group, attacks = wave.attacks, passive = waits, unaware = waits })
    end
    for _, layout in ipairs(wave.small) do
        BATTLE:enemy(layout, { group = SMALL, passive = waits, unaware = waits })
    end
end

local over = false
local fail_in = nil
local defeated = 0
local waves_out = 1
-- Whether the last wave is out (it comes a moment after its sequence.)
local waves_came = false
local timers = {}
-- Timers of their own (not Battle:steps, which queues each after the last.)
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

function talk(director, speaker, text)
    director:battle_talk(speaker.layout, speaker.name, text, speaker.icon)
end

local function bringWave(director, n)
    local wave = WAVES[n]
    if n == MARAUDER_COMES_WITH then
        BATTLE:holdBack({ BNPC_MARAUDER })
        BATTLE:spawn(director, { BNPC_MARAUDER })
        -- As he sets off (4.9 and 5.0 s after he came.)
        after(DEFIANCE_AFTER, function(d)
            d:use_action(BNPC_MARAUDER, ACTION_DEFIANCE, BNPC_MARAUDER)
            BATTLE:release(d, { BNPC_MARAUDER })
        end)
    end
    BATTLE:spawn(director, wave.big)
    BATTLE:spawn(director, wave.small)
    waves_came = n == #WAVES
end

function onSetup(director)
    director:set_sequence(SEQUENCE_START)
end

function onCommence(director)
    director:set_sequence(SEQUENCE_FIGHTING)
    BATTLE:holdBack({ BNPC_CONJURER })
    BATTLE:spawn(director, { BNPC_CONJURER })
    bringWave(director, 1)
    after(ENGAGE_AFTER, function(d)
        d:set_sequence(SEQUENCE_ENGAGED)
        BATTLE:engage(d, WAVES[1].big, BNPC_CONJURER)
        BATTLE:engage(d, WAVES[1].small, nil)
        d:hold_timeline(WAVES[1].big[1], FIRST_567_AFTER)
        BATTLE:release(d, { BNPC_CONJURER })
        after(10, function(d2) talk(d2, SPEAKER_CONJURER, 84) end)
        after(20, function(d2) talk(d2, SPEAKER_CONJURER, 85) end)
    end)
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
    runTimers(director)
    if over then
        return
    end
    BATTLE:update(director, health, player_health, info)
end

-- One more defeated: the next wave, if it's enough for it.
local function counted(director)
    defeated = defeated + 1
    if over or WAVES[waves_out].next_at == nil or defeated < WAVES[waves_out].next_at then
        return
    end
    local n = waves_out + 1
    waves_out = n
    director:set_sequence(WAVES[n].sequence)
    after(WAVE_AFTER, function(d) bringWave(d, n) end)
    if n == 3 then
        after(20, function(d) talk(d, SPEAKER_MARAUDER, 86) end)
    elseif n == 4 then
        after(10, function(d) talk(d, SPEAKER_MARAUDER, 87) end)
    end
end

local function won(director)
    if over then
        return
    end
    over = true
    timers = {}
    director:set_sequence(SEQUENCE_WON)
    director:complete_quest_battle(QUEST_SEQUENCE_AFTER_WIN, false, FINISH_SCENE, FINISH_SCENE_FLAGS)
end

function onActorDeath(director, layout_id, position)
    if over then
        return
    end
    BATTLE:died(director, layout_id)
    if layout_id ~= BNPC_CONJURER and layout_id ~= BNPC_MARAUDER then
        BATTLE:atDefeated(counted)
    end
    if waves_out == #WAVES and waves_came and BATTLE:enemiesLeft() == 0 then
        BATTLE:atNextLook(won)
    end
end

-- Losing sends you back to where you entered, still on the same step of the quest, so you can try again.
function onPlayerDeath(director)
    if over then
        return
    end
    over = true
    timers = {}
    director:set_sequence(SEQUENCE_FAILED)
    fail_in = FAIL_DELAY_UPDATES
end

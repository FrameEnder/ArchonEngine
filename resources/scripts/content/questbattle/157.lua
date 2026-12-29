-- Quest battle 157: Master Musosai (JobSam501_02560, the Samurai's second quest, patch 4.0, level 50.)
-- It takes place in territory 666 (ContentFinderCondition 462), its NPCs layer QB_JobSam501_001 of territory_666:
-- Musosai, who first tests you (7851), then stands by you (8002); Beroald (7852) with his four archers (7854) and two
-- axes (7853); and what his Fast Blade leaves behind (7855). Layout IDs, levels, HP, positions, display flags, looks
-- and the start spot are retail's: Bob's Chronofoil captures of 2026-12-27, 5f05f877 (two pulls as a Samurai, the first
-- lost to Beroald's 9507 and the second won with the Echo), df31880a and 60bb0f75 (two other characters' wins),
-- `questkit chronofoil --battle`.
--
-- Retail's flow, the same in the four pulls as far as the first went (seconds from scene 60000 or from the sequence
-- before):
--   0       sequence 2; talk 105 at 2.05; Musosai takes you on at 7.06 with talk 106; talks 107, 108 and 109 at 12.1,
--           30.1 and 36.5 to 36.7; every 2.0 s, one time in four, he says one of NpcYell 6324 to 6327 (50 in some 215)
--   an Iaijutsu of a kind he hasn't seen yet lands: the next sequence (3, 4), its talk 2.05 s later (7487: 112, 7489:
--           110)
--   Musosai at half his health: sequence 9, he's out of it; talk 113 2.05 s after
--   5.06 s after 9: sequence 10, talk 114 2.05 s after; 5.07 s after 10: sequence 11 with scene 11, Musosai fades and
--           is by the wall (8002) as it ends
--   the scene over: sequence 12, you're put before Beroald's seven; talk 115 and their poses 5.05 s after, the
--           archers run to their spots 0.3 s after that; talk 116 5.0 s after 115
--   6.05 s after talk 115: sequence 15, the archers fight; talk 117 2.05 s after
--   the last archer down (2.0 s after its fall): sequence 20; talks 118 and 119 2.05 and 7.05 s after, the axes'
--           weapons out at 5.1; 8.1 s after: sequence 21, they fight
--   both axes down (2.0 s after): sequence 25, Beroald comes forward; talks 120 and 121 2.05 and 7.05 s after; 9.05 s
--           after: sequence 26, he fights; talks 122 and 123 3.0 and 8.0 s after
--   Beroald at a tenth of his health: sequence 27 with the blow that does it (12.6 to 7.1 %, 11.5 to 6.9 %, 11.1 to
--           4.8 %), and he goes for Musosai; talk 124 4.05 s, a 9503 12.8 to 13.3 s after
--   as that lands: sequence 28; talk 125 2.05 s after; 5.17 s after: sequence 29, Musosai's 9505 fells him; talk 126
--           2.06 s after; 7.1 s after: sequence 30, talk 127 2.05 s after; 7.05 s after: sequence 35, "Duty Complete"
--   won, the quest goes to 2 and the player back to where they went in.
-- Beroald's round (his timeline has 9501 and 9502): 0.6 s after a 9502 he uses 9503 (what it leaves uses 9504 down
-- the same line 1.07 s after it lands), or, at 60 % of his health or less, 9507, every round of it: at 58, 45, 44, 30,
-- 26 and 19 % and not at 63 (three times.) With a 9507 the next 9501 is 4.6 s later. Even odds, he shouts: 2.07 s after
-- a 9501 (6335, six of twelve), just before a 9503 (6337, three of six) or a 9507 (6336, four of six.)
--
-- Not seen on retail, so guessed: talk 111 is Tenka Goken's (7488; the three talks follow the three kinds, by Sen);
-- that it's 60 % (between 58 and 63); his health never goes under 1 before Musosai's 9505 (the least seen was 4 %.)

START_POSITION = { x = -82.143, y = -13.13, z = 0.001 }
START_ROTATION = -1.5395
OPENING_SCENE_FLAGS = 0xF8402EFB

ANNOUNCER = 6942131
MUSOSAI = 6783224
MUSOSAI_BY = 6997754
BEROALD = 6984416
AXES = { 6984417, 6984418 }
ARCHERS = { 6984457, 6984443, 6984442, 6984419 }
BLADE = 6984494

-- Where the archers run to (at 7 yalms a second), and Beroald, twice.
ARCHER_SPOTS = {
    [6984457] = { x = -80.28, y = -12.92, z = -8.47 },
    [6984443] = { x = -80.22, y = -12.92, z = 8.29 },
    [6984442] = { x = -100.27, y = -12.99, z = -7.25 },
    [6984419] = { x = -100.21, y = -12.99, z = 7.95 },
}
BEROALD_FORWARD = { x = -101.85, y = -12.92, z = -0.02 }
BEROALD_TO_MUSOSAI = { x = -73.87, y = -12.8, z = -0.05 }
RUN = 7.0
AFTER_SCENE_POSITION = { x = -89.334, y = -13.13, z = -0.02 }
AFTER_SCENE_ROTATION = -1.54

QUEST_SEQUENCE_AFTER_WIN = 2
SEQUENCE_TESTED = 2
SEQUENCE_TEST_OVER = 9
SEQUENCE_CLOSING = 10
SEQUENCE_SCENE = 11
SEQUENCE_SEVEN = 12
SEQUENCE_ARCHERS = 15
SEQUENCE_ARCHERS_DOWN = 20
SEQUENCE_AXES = 21
SEQUENCE_AXES_DOWN = 25
SEQUENCE_BEROALD = 26
SEQUENCE_ON_MUSOSAI = 27
SEQUENCE_LAST_BLADE = 28
SEQUENCE_REBUKE = 29
SEQUENCE_OVER = 30
SEQUENCE_WON = 35
SEQUENCE_FAILED = 0xFE
CUTSCENE = 11
CUTSCENE_FLAGS = 0xF8402EFB
FINISH_SCENE = 35
FINISH_SCENE_FLAGS = 0xF8402EFB
FAIL_DELAY_UPDATES = 11
-- The director's 0x10000001 with sequences 10 and 30 (retail's; what the client does with it isn't known.)
COMMAND_DONE = 0x10000001
COMMAND_DONE_ARG = 142

TEST_OVER_BELOW = 50
LEAST_HEALTH = 1

ACTION_MIDARE = 7487
ACTION_TENKA = 7488
ACTION_HIGANBANA = 7489
STATUS_HIGANBANA = 1228
ACTION_AUTO = 870
ACTION_BLOODSTAIN = 9501
ACTION_SHIELD_BASH = 9502
ACTION_FAST_BLADE = 9503
ACTION_FAST_BLADE_2 = 9504
ACTION_REBUKE = 9505
ACTION_SANGUINE = 9507
SANGUINE_BELOW = 60
-- How much longer his round takes with a Sanguine Blade in it than with a Fast Blade, in seconds (14.7 and 16.7 s from
-- the Shield Bash before it to the next Bloodstain, against 10.0 and 12.05.)
SANGUINE_LONGER = 4.6
ON_MUSOSAI_BELOW = 10

-- ActorControls: the weapon out (0, its third argument 1), 31 as he's to be tested and after, and 82, a pose held (its
-- number is no row of the ActionTimeline sheet; what it is isn't known.)
CONTROL_WEAPON = 0
CONTROL_31 = 31
CONTROL_POSE = 82
POSE_BEROALD_WAITS = 31047
POSE_BEROALD_AXES = 31048
POSE_BEROALD_COMES = 31049
POSES_AXES = { [6984417] = 30066, [6984418] = 30078 }

SPEAKER_ANNOUNCER = { layout = ANNOUNCER, name = 1022929, kind = 3 }
SPEAKER_MUSOSAI = { layout = MUSOSAI, name = 6111 }
SPEAKER_MUSOSAI_BY = { layout = MUSOSAI_BY, name = 6111 }
SPEAKER_BEROALD = { layout = BEROALD, name = 6683 }

-- What he says of each kind of Iaijutsu, the first time it lands.
TECHNIQUES = { [ACTION_HIGANBANA] = 110, [ACTION_TENKA] = 111, [ACTION_MIDARE] = 112 }
-- What he mutters, as often as retail's did (18, 15, 5 and 12 of 50.)
MUTTERS = { { 6324, 18 }, { 6325, 15 }, { 6326, 5 }, { 6327, 12 } }
MUTTERS_FIRST = 19
MUTTERS_EVERY = 4
MUTTERS_CHANCE = 0.25
YELL_REBUKE = 6328
YELL_BLOODSTAIN = 6335
YELL_SANGUINE = 6336
YELL_FAST_BLADE = 6337
YELL_CHANCE = 0.5

-- Timers, in updates (half a second each). A timer of n fires n / 2 s after it's set by another timer or in onUpdate,
-- (n - 1) / 2 s after it's set before the next update (onCommence, onActorDeath, onSceneFinished.)
TALKS_TESTED = {
    { 5, SPEAKER_ANNOUNCER, 105 }, { 25, SPEAKER_MUSOSAI, 107 }, { 61, SPEAKER_MUSOSAI, 108 },
    { 74, SPEAKER_MUSOSAI, 109 },
}
TAKES_YOU_ON = 15
TECHNIQUE_LANDS = 2
TALK_AFTER = 4
CLOSING_AFTER = 10
SCENE_AFTER = 10
SEVEN_STAND = 11
ARCHERS_AFTER = 12
AXES_READY_AFTER = 10
AXES_AFTER = 16
BEROALD_AFTER = 18
-- (After the Shield Bash begins; its effect goes out in the half second after, and he begins nothing till its 0.6 s lock is
-- over: `npc_behavior::own_action_over`.)
SPECIAL_AFTER = 2
BLADE_AFTER = 6
BLADE_LANDS = 2
BLADE_GONE = 3
YELL_BLOODSTAIN_AFTER = 10
SWINGS_AT_MUSOSAI = { 11, 17, 23, 35, 41 }
LAST_BLADE_AFTER = 26
LAST_BLADE_LANDS = 32
REBUKE_AFTER = 10
FALLS_AFTER = 2
OVER_AFTER = 14
WON_AFTER = 14

BATTLE = Battle.new()
BATTLE:enemy(MUSOSAI, { group = "boss" })
for _, archer in ipairs(ARCHERS) do
    BATTLE:enemy(archer, { group = "adds", range = 25, stands_for = 0, passive = true })
end
for _, axe in ipairs(AXES) do
    BATTLE:enemy(axe, { group = "adds", stands_for = 0, passive = true })
end
BATTLE:enemy(BEROALD, { group = "boss", stands_for = 0, passive = true })

local over = false
local fail_in = nil
local phase = 1
local timers = {}
local seen = {}
local kinds_seen = 0
local mutter_in = nil
local standing = {}
local last_info = {}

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
    director:battle_talk(speaker.layout, speaker.name, text, 0, nil, speaker.kind)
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

-- One of theirs that waited joins in: let go, targetable, after you.
function fights(director, layout)
    director:hold_bnpc(layout, false)
    director:set_targetable(layout, true)
    BATTLE:engage(director, { layout })
end

function onSetup(director)
    director:set_sequence(1)
    director:spawn_bnpc(ANNOUNCER)
    BATTLE:spawn(director, { MUSOSAI })
    director:hold_bnpc(MUSOSAI)
    director:set_health_floor(MUSOSAI, LEAST_HEALTH)
end

function onCommence(director)
    sequence(director, SEQUENCE_TESTED)
    director:bnpc_control(MUSOSAI, CONTROL_31, { 0, 0, 0, 0 })
    director:set_targetable(MUSOSAI, false)
    talks(TALKS_TESTED)
    after(TAKES_YOU_ON, function(d)
        d:bnpc_control(MUSOSAI, CONTROL_31, { 0, 0, 0, 1 })
        d:bnpc_control(MUSOSAI, CONTROL_WEAPON, { 1, 1, 1 })
        fights(d, MUSOSAI)
        say(d, SPEAKER_MUSOSAI, 106)
    end)
    mutter_in = MUTTERS_FIRST
end

-- Every so often he says something of what he sees.
function mutter(director)
    if mutter_in == nil then
        return
    end
    mutter_in = mutter_in - 1
    if mutter_in > 0 then
        return
    end
    mutter_in = MUTTERS_EVERY
    if math.random() >= MUTTERS_CHANCE then
        return
    end
    local all = 0
    for _, line in ipairs(MUTTERS) do
        all = all + line[2]
    end
    local roll = math.random() * all
    for _, line in ipairs(MUTTERS) do
        roll = roll - line[2]
        if roll < 0 then
            director:yell(MUSOSAI, line[1])
            return
        end
    end
end

-- An Iaijutsu of yours: the first of its kind that lands on him is another he has seen.
function onPlayerAction(director, actor_id, action_id)
    if over or phase < SEQUENCE_TESTED or phase >= SEQUENCE_TEST_OVER or TECHNIQUES[action_id] == nil
            or seen[action_id] then
        return
    end
    seen[action_id] = true
    after(TECHNIQUE_LANDS, function(d)
        if phase >= SEQUENCE_TEST_OVER then
            return
        end
        kinds_seen = kinds_seen + 1
        sequence(d, SEQUENCE_TESTED + kinds_seen)
        after(TALK_AFTER, function(d2) say(d2, SPEAKER_MUSOSAI, TECHNIQUES[action_id]) end)
    end)
end

-- He's seen enough: he steps out of it, says so, and the scene brings Beroald.
function testOver(director)
    timers = {}
    mutter_in = nil
    sequence(director, SEQUENCE_TEST_OVER)
    director:hold_bnpc(MUSOSAI)
    director:set_targetable(MUSOSAI, false)
    director:lose_effect(MUSOSAI, STATUS_HIGANBANA)
    talks({ { TALK_AFTER, SPEAKER_MUSOSAI, 113 } })
    after(CLOSING_AFTER, function(d)
        sequence(d, SEQUENCE_CLOSING)
        d:command(COMMAND_DONE, { COMMAND_DONE_ARG })
        talks({ { TALK_AFTER, SPEAKER_ANNOUNCER, 114 } })
        after(SCENE_AFTER, function(d2)
            sequence(d2, SEQUENCE_SCENE)
            d2:play_scene(CUTSCENE, CUTSCENE_FLAGS)
            d2:fade_out_bnpc(MUSOSAI)
            after(1, function(d3)
                BATTLE:remove(d3, { MUSOSAI })
                d3:spawn_bnpc(MUSOSAI_BY)
                d3:hold_bnpc(MUSOSAI_BY)
            end)
        end)
    end)
end

function onSceneFinished(director, scene)
    if over or scene ~= CUTSCENE or phase ~= SEQUENCE_SCENE then
        return
    end
    director:warp_players(AFTER_SCENE_POSITION.x, AFTER_SCENE_POSITION.y, AFTER_SCENE_POSITION.z,
        AFTER_SCENE_ROTATION)
    sequence(director, SEQUENCE_SEVEN)
    director:set_targetable(MUSOSAI_BY, false)
    local seven = { BEROALD }
    for _, layouts in ipairs({ AXES, ARCHERS }) do
        for _, layout in ipairs(layouts) do
            table.insert(seven, layout)
            standing[layout] = true
        end
    end
    BATTLE:spawn(director, seven)
    for _, layout in ipairs(seven) do
        director:hold_bnpc(layout)
        director:set_targetable(layout, false, true)
    end
    director:set_health_floor(BEROALD, LEAST_HEALTH)
    after(SEVEN_STAND, function(d)
        d:bnpc_control(MUSOSAI_BY, CONTROL_31, { 0 })
        d:bnpc_control(BEROALD, CONTROL_POSE, { POSE_BEROALD_WAITS })
        for layout, pose in pairs(POSES_AXES) do
            d:bnpc_control(layout, CONTROL_POSE, { pose })
        end
        say(d, SPEAKER_ANNOUNCER, 115)
        for layout, spot in pairs(ARCHER_SPOTS) do
            d:sweep_bnpc(layout, spot.x, spot.y, spot.z, RUN, 0.3)
        end
        talks({ { 10, SPEAKER_BEROALD, 116 } })
        after(ARCHERS_AFTER, function(d2)
            sequence(d2, SEQUENCE_ARCHERS)
            for _, archer in ipairs(ARCHERS) do
                fights(d2, archer)
            end
            talks({ { TALK_AFTER, SPEAKER_BEROALD, 117 } })
        end)
    end)
end

function allDown(layouts)
    for _, layout in ipairs(layouts) do
        if standing[layout] then
            return false
        end
    end
    return true
end

function archersDown(director)
    if over then
        return
    end
    sequence(director, SEQUENCE_ARCHERS_DOWN)
    talks({ { TALK_AFTER, SPEAKER_BEROALD, 118 }, { 14, SPEAKER_BEROALD, 119 } })
    after(AXES_READY_AFTER, function(d)
        for _, axe in ipairs(AXES) do
            d:bnpc_control(axe, CONTROL_WEAPON, { 1, 1, 1 })
        end
    end)
    after(AXES_AFTER, function(d)
        sequence(d, SEQUENCE_AXES)
        for _, axe in ipairs(AXES) do
            fights(d, axe)
        end
        d:bnpc_control(BEROALD, CONTROL_POSE, { POSE_BEROALD_AXES })
    end)
end

function axesDown(director)
    if over then
        return
    end
    sequence(director, SEQUENCE_AXES_DOWN)
    director:bnpc_control(BEROALD, CONTROL_WEAPON, { 1, 1, 1 })
    director:sweep_bnpc(BEROALD, BEROALD_FORWARD.x, BEROALD_FORWARD.y, BEROALD_FORWARD.z, RUN)
    talks({ { TALK_AFTER, SPEAKER_BEROALD, 120 }, { 14, SPEAKER_BEROALD, 121 } })
    after(TALK_AFTER, function(d) d:bnpc_control(BEROALD, CONTROL_POSE, { POSE_BEROALD_COMES }) end)
    after(BEROALD_AFTER, function(d)
        sequence(d, SEQUENCE_BEROALD)
        fights(d, BEROALD)
        talks({ { 6, SPEAKER_ANNOUNCER, 122 }, { 16, SPEAKER_ANNOUNCER, 123 } })
    end)
end

-- What his Fast Blade leaves where he stood, facing as he did: the same line again. `updates` is from his cast.
function bladeAgain(updates)
    after(updates, function(d)
        local he = last_info[BEROALD]
        if he == nil then
            return
        end
        d:delay(0.2)
        local blade = d:spawn_bnpc(BLADE, he.x, he.y, he.z, he.rotation)
        d:hold_bnpc(blade)
        d:delay(0)
        after(BLADE_LANDS, function(d2)
            -- (Unseen till it strikes, and gone as it does: retail's FadeOut, Appear and 9504 in the same instant.)
            d2:delay(0.1)
            d2:fade_out_bnpc(blade)
            d2:appear_bnpc(blade, 0, 0, false, false)
            d2:actor_use_action(blade, ACTION_FAST_BLADE_2)
            d2:delay(0)
            after(BLADE_GONE, function(d3) d3:despawn_bnpc(blade) end)
        end)
    end)
end

-- After each Shield Bash: Fast Blade, or, once he's hurt enough, Sanguine Blade.
function special(director)
    local he = last_info[BEROALD]
    if phase ~= SEQUENCE_BEROALD or he == nil then
        return
    end
    if he.hp * 100 > he.max_hp * SANGUINE_BELOW then
        if math.random() < YELL_CHANCE then
            director:yell(BEROALD, YELL_FAST_BLADE)
        end
        director:use_action(BEROALD, ACTION_FAST_BLADE, BEROALD)
        bladeAgain(BLADE_AFTER)
        return
    end
    if math.random() < YELL_CHANCE then
        director:yell(BEROALD, YELL_SANGUINE)
    end
    director:use_action(BEROALD, ACTION_SANGUINE, BEROALD)
    director:delay_timeline(BEROALD, SANGUINE_LONGER)
end

function onActorCast(director, layout_id, action_id)
    if over or layout_id ~= BEROALD or phase ~= SEQUENCE_BEROALD then
        return
    end
    if action_id == ACTION_SHIELD_BASH then
        after(SPECIAL_AFTER, special)
    elseif action_id == ACTION_BLOODSTAIN then
        after(YELL_BLOODSTAIN_AFTER, function(d)
            if phase == SEQUENCE_BEROALD and math.random() < YELL_CHANCE then
                d:yell(BEROALD, YELL_BLOODSTAIN)
            end
        end)
    end
end

-- He's nearly done for, and turns on Musosai.
function onMusosai(director)
    sequence(director, SEQUENCE_ON_MUSOSAI)
    director:hold_bnpc(BEROALD)
    director:set_targetable(MUSOSAI_BY, true)
    director:set_targetable(BEROALD, false)
    after(1, function(d)
        d:aim_bnpc(BEROALD, MUSOSAI_BY)
        d:sweep_bnpc(BEROALD, BEROALD_TO_MUSOSAI.x, BEROALD_TO_MUSOSAI.y, BEROALD_TO_MUSOSAI.z, RUN, 0.5)
    end)
    talks({ { 8, SPEAKER_BEROALD, 124 } })
    for _, updates in ipairs(SWINGS_AT_MUSOSAI) do
        after(updates, function(d) d:use_action(BEROALD, ACTION_AUTO, MUSOSAI_BY) end)
    end
    after(LAST_BLADE_AFTER, function(d) d:use_action(BEROALD, ACTION_FAST_BLADE, BEROALD) end)
    bladeAgain(LAST_BLADE_AFTER + BLADE_AFTER)
    after(LAST_BLADE_LANDS, function(d)
        sequence(d, SEQUENCE_LAST_BLADE)
        talks({ { TALK_AFTER, SPEAKER_MUSOSAI_BY, 125 } })
        after(REBUKE_AFTER, rebuke)
    end)
end

function rebuke(director)
    timers = {}
    sequence(director, SEQUENCE_REBUKE)
    director:set_health_floor(BEROALD, 0)
    director:yell(MUSOSAI_BY, YELL_REBUKE)
    director:use_action(MUSOSAI_BY, ACTION_REBUKE, MUSOSAI_BY)
    talks({ { TALK_AFTER, SPEAKER_MUSOSAI_BY, 126 } })
    after(FALLS_AFTER, function(d)
        if BATTLE.alive[BEROALD] then
            d:kill_bnpc(BEROALD)
        end
    end)
    after(OVER_AFTER, function(d)
        sequence(d, SEQUENCE_OVER)
        d:command(COMMAND_DONE, { COMMAND_DONE_ARG })
        talks({ { TALK_AFTER, SPEAKER_ANNOUNCER, 127 } })
        after(WON_AFTER, won)
    end)
end

function won(director)
    if over then
        return
    end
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
    last_info = info or {}
    runTimers(director)
    if over then
        return
    end
    mutter(director)
    local musosai = health[MUSOSAI]
    if phase >= SEQUENCE_TESTED and phase < SEQUENCE_TEST_OVER and musosai ~= nil and musosai <= TEST_OVER_BELOW then
        testOver(director)
    end
    local beroald = health[BEROALD]
    -- (Not in the middle of a cast: in all three wins his last 9507 had landed 4.1 to 6.0 s before. Bob's run of 2026-12-29 had
    -- him run off under it, its half-circle left where he had been.)
    local he = last_info[BEROALD]
    if phase == SEQUENCE_BEROALD and beroald ~= nil and beroald <= ON_MUSOSAI_BELOW
            and not (he ~= nil and he.casting) then
        onMusosai(director)
    end
    BATTLE:update(director, health, player_health, info)
end

function onActorDeath(director, layout_id, position)
    if over then
        return
    end
    BATTLE:died(director, layout_id)
    if not standing[layout_id] then
        return
    end
    standing[layout_id] = nil
    if phase == SEQUENCE_ARCHERS and allDown(ARCHERS) then
        BATTLE:atDefeated(archersDown)
    elseif phase == SEQUENCE_AXES and allDown(AXES) then
        BATTLE:atDefeated(axesDown)
    end
end

-- Losing sends you back to where you entered, still on the same step of the quest, so you can try again.
function onPlayerDeath(director)
    lost(director)
end

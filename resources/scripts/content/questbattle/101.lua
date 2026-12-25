-- Quest battle 101: The Reason Roaille (GaiUse418_00088, the main scenario's, patch 2.4, level 50.)
-- It takes place in territory 410 (ContentFinderCondition 387), its NPCs layer QB_GaiUse418_001 of territory_410. On
-- your side eight from the start (3494 to 3501, a captain and one of each of seven classes) and three ninjas who come later
-- (3512 and two 3513); against you the one who leads them (3506), whose health never goes under 1, and wave after wave
-- of his. Layout IDs, levels, HP, positions, display flags, looks, the start spot and whom each goes for first are
-- retail's: Bob's Chronofoil captures 5458beb9 (a White Mage), 7c9fbc6d (a Paladin) and 2541c877 (a Summoner), three
-- wins, and 19a5a856, its first 12 seconds, all of 2026-12-25 (`questkit chronofoil --battle`.)
--
-- Retail's flow, the same in all three wins (seconds from scene 60000 or from the sequence before):
--   0       sequence 2; talks 65 and 66 at 3.1 and 8.1; everyone sets off 4.5 s in
--   the machine by the boss (3507) down: sequence 3 at once and six more 0.3 s later; talks 67 and 68 3.1 and 7.1 s
--           after; it said NpcYell 2340 as a hit took it under 70 % (68.9, 67.7 and 67.0 % then)
--   10.1 s after 3: sequence 4, the two grappling machines (3509) 0.3 s later: as soon as they're within reach each
--           seizes one of yours, the captain and the second gladiator, who do nothing and lose 500 a tick till their
--           machine falls (its action's and the engine's), and say 2358 and 2359 as they're let go
--   8.1 s after 4: sequence 5; talk 69 1.1 s and NpcYell 2341 (the second gladiator) 2.1 s after
--   four of sequence 3's six down (sequence 5 past): sequence 6, six more 0.4 s later (the colossus, 3510, and its
--           healer, 3511, among them); talks 70, 71 and 72 3.1, 8.1 and 13.1 s after
--   the colossus at half its health (49.0 to 49.8 %): sequence 7, four more 0.4 s later
--   15.1 s after 7, or the colossus down before that (the third run): sequence 8, the ninjas 0.3 s later; talks 73 and
--           74 3.1 and 8.1 s after
--   the colossus down (after 8): sequence 9, seven more 0.4 s later, three machines (3508) among them; 5.9 to 6.6 s
--           after it the first ninja casts 3207 at the same spot every time, and 0.4 s after it lands EObj 2004967
--           is there, to the end; talk 75 9.0 to 9.3 s after
--   all seven of those down, whoever else still stands: sequence 10, the boss out of it (ActorControl 32 [1], 31 [1],
--           untargetable); sequence 11 and "Duty Complete" 0.1 to 0.8 s after, then the battle's scene 11
--   won, the quest goes to 255 and the player back to where they went in.
-- Yours can fall and the fight goes on: in the third run the conjurer and the lancer did (NpcYell 2360 each) and the
-- third gladiator (2361.)
--
-- Not seen on retail, so guessed: the captain's fall loses the battle (he was never under 38 %); what the other five of
-- the first eight say as they fall (nothing here).

START_POSITION = { x = -205.727, y = 70.784, z = -127.512 }
START_ROTATION = -2.7562
OPENING_SCENE_FLAGS = 0xF8412EFB

CAPTAIN = 5068294
PALADIN = 5068295
LANCER = 5068296
ARCHER = 5068297
CONJURER = 5068298
GLADIATOR = 5068299
PUGILIST = 5068300
THAUMATURGE = 5068301
NINJA = 5069516
NINJA_2 = 5069517
NINJA_3 = 5069518

BOSS = 5068285
REAPER = 5068286
GRAPPLER_CAPTAIN = 5069486
GRAPPLER_PALADIN = 5069487
COLOSSUS = 5069501
HEALER = 5069503
FIRST_CONJURER = 5068290

ALLIES = { CAPTAIN, PALADIN, LANCER, ARCHER, CONJURER, GLADIATOR, PUGILIST, THAUMATURGE }
NINJAS = { NINJA, NINJA_2, NINJA_3 }
-- Each wave, and whom each of it goes for first (the target its spawn named; nil is the player.)
FIRST = {
    { BOSS, CAPTAIN }, { REAPER, PALADIN }, { 5068287, LANCER }, { 5068288, ARCHER }, { FIRST_CONJURER, CONJURER },
    { 5068291, GLADIATOR }, { 5068292, PUGILIST }, { 5068293, THAUMATURGE },
}
SECOND = {
    { 5069490, LANCER }, { 5069491, ARCHER }, { 5069492, CONJURER }, { 5069493, GLADIATOR }, { 5069494, PUGILIST },
    { 5069495, THAUMATURGE },
}
GRAPPLERS = { { GRAPPLER_CAPTAIN, CAPTAIN }, { GRAPPLER_PALADIN, PALADIN } }
THIRD = {
    { COLOSSUS, CONJURER }, { HEALER, PALADIN }, { 5069505, LANCER }, { 5069506, GLADIATOR }, { 5069507, LANCER },
    { 5069508, GLADIATOR },
}
FOURTH = { { 5069512, PALADIN }, { 5069513, PALADIN }, { 5069514, PALADIN }, { 5069515, PALADIN } }
LAST = {
    { 5069521, PALADIN }, { 5069522, nil }, { 5069523, NINJA }, { 5069524, NINJA_2 }, { 5069525, NINJA_2 },
    { 5069526, NINJA_3 }, { 5069527, nil },
}
-- Those standing about in the opening scene (event NPCs), gone as the fight starts.
WATCHING = { 5357438, 5357446, 5357447, 5357449, 5357450 }

QUEST_SEQUENCE_AFTER_WIN = 255
SEQUENCE_FIGHTING = 2
SEQUENCE_SECOND = 3
SEQUENCE_GRAPPLERS = 4
SEQUENCE_SEIZED = 5
SEQUENCE_THIRD = 6
SEQUENCE_FOURTH = 7
SEQUENCE_NINJAS = 8
SEQUENCE_LAST = 9
SEQUENCE_ALL_DOWN = 10
SEQUENCE_WON = 11
SEQUENCE_FAILED = 0xFE
FINISH_SCENE = 11
FINISH_SCENE_FLAGS = 0xF8412EFB
FAIL_DELAY_UPDATES = 12

SECOND_DOWN_FOR_THIRD = 4
COLOSSUS_FOURTH = 50
REAPER_YELL_BELOW = 70
BOSS_LEAST_HEALTH = 1
SETS_OFF_AFTER = 4.5
NINJAS_STAND = 5.3
CONTROL_DOWN_1 = 32
CONTROL_DOWN_2 = 31

-- What the first ninja does as the last wave comes, and what it leaves there (layout 5346846; its SpawnObject's second
-- argument, event state and flags.)
ACTION_KANASHIBARI = 3207
KANASHIBARI_SPOT = { x = -184.71, y = 72.51, z = -147.84 }
EOBJ_KANASHIBARI = 2004967
EOBJ_KANASHIBARI_ARG = 10001
EOBJ_KANASHIBARI_STATE = 1
EOBJ_KANASHIBARI_FLAGS = 5

SPEAKER_CAPTAIN = { layout = CAPTAIN, name = 3119, icon = 73132 }
SPEAKER_PALADIN = { layout = PALADIN, name = 3120, icon = 73131 }
SPEAKER_BOSS = { layout = BOSS, name = 3112, icon = 73166 }
SPEAKER_NINJA = { layout = NINJA, name = 3127, icon = 73167 }

YELL_REAPER = 2340
YELL_SEIZED = 2341
-- Whom each grappler holds, and what they say as it falls.
FREED = { [GRAPPLER_CAPTAIN] = { CAPTAIN, 2358 }, [GRAPPLER_PALADIN] = { PALADIN, 2359 } }
YELL_FALLEN = { [CONJURER] = 2360, [LANCER] = 2360, [GLADIATOR] = 2361 }

-- Timers, in updates (half a second each). A timer of n fires n / 2 s after it's set by another timer or in onUpdate,
-- (n - 1) / 2 s after it's set before the next update (onCommence, onActorDeath.)
TALKS_FIRST = { { 7, SPEAKER_CAPTAIN, 65 }, { 17, SPEAKER_BOSS, 66 } }
TALKS_SECOND = { { 7, SPEAKER_CAPTAIN, 67 }, { 15, SPEAKER_BOSS, 68 } }
TALKS_SEIZED = { { 2, SPEAKER_CAPTAIN, 69 } }
TALKS_THIRD = { { 7, SPEAKER_PALADIN, 70 }, { 17, SPEAKER_BOSS, 71 }, { 27, SPEAKER_CAPTAIN, 72 } }
TALKS_NINJAS = { { 6, SPEAKER_NINJA, 73 }, { 16, SPEAKER_CAPTAIN, 74 } }
TALKS_LAST = { { 19, SPEAKER_NINJA, 75 } }
WAVE_AFTER = 1
GRAPPLERS_AFTER = 21
SEIZED_AFTER = 16
YELL_SEIZED_AFTER = 4
NINJAS_AFTER = 30
KANASHIBARI_AFTER = 13
KANASHIBARI_LEFT_AFTER = 5
WON_AFTER = 1
LEAVE_AFTER_FADE = 3

ACTION_CURE = 120
ACTION_STONESKIN = 129
ACTION_CURE_II = 135
ACTION_REGEN = 3197
ACTION_SUIYAKU = 3202
-- Every Cure of theirs in the three wins but one went to one of their side at half its health or less (71 of them, the
-- player never under 63 %.) The two gladiators' came only once their machine had let them go.
HURT = 50
PALADINS_CURES = {
    [CAPTAIN] = { { action = ACTION_CURE, targets = "allies", below = HURT, every = 5.7 } },
    [PALADIN] = { { action = ACTION_CURE, targets = "allies", below = HURT, every = 5.7 } },
}

BATTLE = Battle.new()
BATTLE:ally(CAPTAIN, { role = "dps", split = false, focus = { "boss" }, range = 3 })
BATTLE:ally(PALADIN, { role = "dps", split = false, focus = { "mine", "adds", "boss" }, order = "oldest", range = 3 })
for _, melee in ipairs({ LANCER, GLADIATOR, PUGILIST }) do
    BATTLE:ally(melee, { role = "dps", split = false, focus = { "mine", "adds", "boss" }, order = "nearest",
        range = 3 })
end
for _, ranged in ipairs({ ARCHER, THAUMATURGE }) do
    BATTLE:ally(ranged, { role = "dps", split = false, focus = { "mine", "adds", "boss" }, order = "nearest",
        range = 15 })
end
BATTLE:ally(CONJURER, {
    role = "dps",
    split = false,
    focus = { "mine", "adds", "boss" },
    order = "nearest",
    range = 15,
    heals = {
        { action = ACTION_CURE_II, targets = "allies", below = 16, every = 60 },
        { action = ACTION_CURE, targets = "allies", below = HURT, every = 5.7 },
        { action = ACTION_STONESKIN, targets = "allies", below = 101, every = 30, wait = 60 },
    },
})
BATTLE:ally(NINJA, {
    role = "dps",
    split = false,
    focus = { "mine", "adds", "boss" },
    order = "nearest",
    range = 3,
    heals = { { action = ACTION_SUIYAKU, targets = "allies", below = HURT, every = 36, wait = 18 } },
})
for _, ninja in ipairs({ NINJA_2, NINJA_3 }) do
    BATTLE:ally(ninja, { role = "dps", split = false, focus = { "mine", "adds", "boss" }, order = "nearest",
        range = 3 })
end
for _, wave in ipairs({ FIRST, SECOND, GRAPPLERS, THIRD, FOURTH, LAST }) do
    for _, enemy in ipairs(wave) do
        BATTLE:enemy(enemy[1], { group = enemy[1] == BOSS and "boss" or "adds", attacks = enemy[2] })
    end
end
-- Their healers: the first wave's Cure and Cure II'd whoever of theirs was at 32 % and under, the colossus's began with
-- its Rehabilitation 8.2 to 10.8 s after they came out, then the same.
BATTLE:enemy(FIRST_CONJURER, {
    attacks = CONJURER,
    range = 15,
    heals = {
        { action = ACTION_CURE_II, targets = "allies", below = 20, every = 10 },
        { action = ACTION_CURE, targets = "allies", below = 35, every = 6 },
    },
})
BATTLE:enemy(HEALER, {
    attacks = PALADIN,
    range = 15,
    heals = {
        { action = ACTION_REGEN, targets = { COLOSSUS }, below = 101, every = 600, wait = 17 },
        { action = ACTION_CURE_II, targets = "allies", below = 25, every = 10, wait = 22 },
        { action = ACTION_CURE, targets = "allies", below = 40, every = 7, wait = 22 },
    },
})

local over = false
local fail_in = nil
local phase = 1
local standing = {}
local timers = {}
local second_down = 0
local reaper_yelled = false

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

function talks(lines)
    for _, line in ipairs(lines) do
        local speaker, text = line[2], line[3]
        after(line[1], function(d) d:battle_talk(speaker.layout, speaker.name, text, speaker.icon) end)
    end
end

function sequence(director, value)
    phase = value
    director:set_sequence(value)
end

function layoutsOf(wave)
    local layouts = {}
    for _, enemy in ipairs(wave) do
        table.insert(layouts, enemy[1])
    end
    return layouts
end

-- A wave's, counted from now (one down before the rest are out doesn't end it), out a moment later.
function bringOut(wave)
    local layouts = layoutsOf(wave)
    for _, layout in ipairs(layouts) do
        standing[layout] = true
    end
    after(WAVE_AFTER, function(d) BATTLE:spawn(d, layouts) end)
end

function downOf(wave)
    local down = 0
    for _, enemy in ipairs(wave) do
        if not standing[enemy[1]] then
            down = down + 1
        end
    end
    return down
end

function onSetup(director)
    director:set_sequence(1)
    for _, layout in ipairs(WATCHING) do
        director:spawn_bnpc(layout)
    end
    BATTLE:spawn(director, ALLIES)
    BATTLE:spawn(director, layoutsOf(FIRST))
    for _, enemy in ipairs(FIRST) do
        standing[enemy[1]] = true
    end
    director:set_health_floor(BOSS, BOSS_LEAST_HEALTH)
end

function onCommence(director)
    sequence(director, SEQUENCE_FIGHTING)
    for _, layout in ipairs(WATCHING) do
        director:fade_out_bnpc(layout)
    end
    after(LEAVE_AFTER_FADE, function(d)
        for _, layout in ipairs(WATCHING) do
            d:despawn_bnpc(layout)
        end
    end)
    for _, layout in ipairs(ALLIES) do
        director:root_bnpc(layout, SETS_OFF_AFTER)
    end
    for _, enemy in ipairs(FIRST) do
        director:root_bnpc(enemy[1], SETS_OFF_AFTER)
    end
    talks(TALKS_FIRST)
end

-- The second wave's grapplers, and the two they seize.
function grapplers(director)
    sequence(director, SEQUENCE_GRAPPLERS)
    bringOut(GRAPPLERS)
    after(SEIZED_AFTER, function(d)
        sequence(d, SEQUENCE_SEIZED)
        talks(TALKS_SEIZED)
        after(YELL_SEIZED_AFTER, function(d2)
            if BATTLE.alive[PALADIN] then
                d2:yell(PALADIN, YELL_SEIZED)
            end
        end)
        thirdWave(d)
    end)
end

function thirdWave(director)
    if phase ~= SEQUENCE_SEIZED or downOf(SECOND) < SECOND_DOWN_FOR_THIRD then
        return
    end
    sequence(director, SEQUENCE_THIRD)
    bringOut(THIRD)
    talks(TALKS_THIRD)
end

function ninjasCome(director)
    if phase ~= SEQUENCE_FOURTH then
        return
    end
    sequence(director, SEQUENCE_NINJAS)
    after(WAVE_AFTER, function(d)
        BATTLE:spawn(d, NINJAS)
        for _, layout in ipairs(NINJAS) do
            d:root_bnpc(layout, NINJAS_STAND)
        end
    end)
    talks(TALKS_NINJAS)
    lastWave(director)
end

function fourthWave(director)
    if phase ~= SEQUENCE_THIRD then
        return
    end
    sequence(director, SEQUENCE_FOURTH)
    bringOut(FOURTH)
    after(NINJAS_AFTER, ninjasCome)
end

function lastWave(director)
    if phase ~= SEQUENCE_NINJAS or standing[COLOSSUS] then
        return
    end
    sequence(director, SEQUENCE_LAST)
    bringOut(LAST)
    talks(TALKS_LAST)
    after(KANASHIBARI_AFTER, function(d)
        if not BATTLE.alive[NINJA] then
            return
        end
        local spot = KANASHIBARI_SPOT
        d:aim_action(NINJA, ACTION_KANASHIBARI, spot.x, spot.y, spot.z)
        d:use_action(NINJA, ACTION_KANASHIBARI, 5069523)
        after(KANASHIBARI_LEFT_AFTER, function(d2)
            d2:spawn_eobj(EOBJ_KANASHIBARI, spot, EOBJ_KANASHIBARI_ARG, EOBJ_KANASHIBARI_STATE,
                EOBJ_KANASHIBARI_FLAGS)
        end)
    end)
end

function won(director)
    if over then
        return
    end
    over = true
    timers = {}
    director:hold_bnpc(BOSS)
    director:bnpc_control(BOSS, CONTROL_DOWN_1, { 1 })
    director:bnpc_control(BOSS, CONTROL_DOWN_2, { 1 })
    director:set_targetable(BOSS, false)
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
    runTimers(director)
    if over then
        return
    end
    local reaper = health[REAPER]
    if not reaper_yelled and reaper ~= nil and reaper > 0 and reaper < REAPER_YELL_BELOW then
        reaper_yelled = true
        director:yell(REAPER, YELL_REAPER)
    end
    local colossus = health[COLOSSUS]
    if colossus ~= nil and colossus <= COLOSSUS_FOURTH then
        fourthWave(director)
    end
    BATTLE:update(director, health, player_health, info)
end

function onActorDeath(director, layout_id, position)
    if over then
        return
    end
    BATTLE:died(director, layout_id)
    if layout_id == CAPTAIN then
        lost(director)
        return
    end
    if YELL_FALLEN[layout_id] ~= nil then
        director:yell(layout_id, YELL_FALLEN[layout_id])
    end
    -- Whom it held says so, and Cures from here on.
    local freed = FREED[layout_id]
    if freed ~= nil and BATTLE.alive[freed[1]] then
        director:yell(freed[1], freed[2])
        BATTLE.roles[freed[1]].heals = PALADINS_CURES[freed[1]]
    end
    if not standing[layout_id] then
        return
    end
    standing[layout_id] = nil
    if layout_id == REAPER and phase == SEQUENCE_FIGHTING then
        sequence(director, SEQUENCE_SECOND)
        bringOut(SECOND)
        talks(TALKS_SECOND)
        after(GRAPPLERS_AFTER, grapplers)
    elseif layout_id == COLOSSUS then
        -- (Killed in one go from over half: its fourth wave comes with the ninjas.)
        fourthWave(director)
        ninjasCome(director)
        lastWave(director)
    elseif phase == SEQUENCE_SEIZED then
        thirdWave(director)
    elseif phase == SEQUENCE_LAST and downOf(LAST) == #LAST then
        phase = SEQUENCE_ALL_DOWN
        director:set_sequence(SEQUENCE_ALL_DOWN)
        after(WON_AFTER, won)
    end
end

-- Losing sends you back to where you entered, still on the same step of the quest, so you can try again.
function onPlayerDeath(director)
    lost(director)
end

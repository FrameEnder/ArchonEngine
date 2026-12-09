-- Quest battle 6: Violators Will Be Shot (ClsArc003_00068, the Archers' level 15 quest.)
-- It takes place in territory 228, a copy of the North Shroud (its TerritoryType's level is fst_f1/f1f4), so its NPCs
-- live in the fst_f1f4 drop-in (layer QB_ClsArc003_001, the name of the client's own layer there, which holds the
-- battle's walls, lines and event range.) Layout IDs, levels, HP, positions, links, flags and the start spot are
-- retail's (Bob's Chronofoil capture 18cc0a29 of 2026-12-09, `questkit chronofoil --battle 0.27`, lost, and `0.29`,
-- won; an archer at level 15):
--   * out from the start: eight of them (BNpcBases 1426 and 1427, level 12) along the way, each taking the player on
--     as they come close or are shot;
--   * as the player comes by (302.5, 45.9), going east from the start: the boss (3818956, BNpcBase 1451, level 16,
--     1204 HP) and five more by him, 100 yalms on. What brings them out isn't known: both runs had them as the player
--     was within a yalm of there (4.4 s in, and 75.6 s in, after a trip east 8 yalms further north and a walk back
--     3 yalms away that brought nothing, nor did standing 75 yalms from them), and the territory has no event range
--     there; the script takes 2 yalms of the spot;
--   * the player in the client's event range by the camp (layout 4246562; both runs within its box): sequence 3, and
--     0.4 s later the ally (4246724, BNpcBase 1454, level 18, riding in);
--   * 5.7 s after sequence 3 (5.6 and 5.9): sequence 5 (retail never sends 4), and the boss's five come for the player
--     and the ally (all six pulled at once, both runs); the ally's battle talk 94 6.3 s later, 95 5 s after it;
--   * the boss's health at 0: sequence 8 and "Duty Complete" at once (46.16 s: its death came 2 s later), then the
--     battle's scene 8 (0x2001); the quest moves to sequence 5.
-- Nothing else needs to fall: in the won run every one of the first eight was still up.
-- The enemies' NpcYells (942 and 943, one each as most of them take the fight up) aren't said: retail's didn't come
-- with anything the script hears (`unscripted` in the fixtures).

-- Where retail puts the player and which way they face: their SpawnPlayer in the capture.
START_POSITION = { x = 288.02, y = -11.62, z = 53.59 }
START_ROTATION = -2.963
-- The opening scene, as retail played it here.
OPENING_SCENE_FLAGS = 0x2001

BNPC_BOSS = 3818956
BNPC_ALLY = 4246724
FIRST_GROUP = { 3818961, 3818962, 3818963, 3818964, 3818966, 3818967, 3818968, 4246639 }
-- The boss's five, and whom each went for at sequence 5 (retail: two after the ally, the rest after the player.)
BOSS_GROUP = {
    { 4246569, nil }, { 4246640, nil }, { 4246567, nil }, { 4246638, BNPC_ALLY }, { 4246568, BNPC_ALLY },
}

-- The boss's group comes out as the player comes within this many yalms of where both runs had them out.
BOSS_GROUP_AT = { x = 302.45, z = 45.85 }
BOSS_GROUP_WITHIN = 2
-- The client's event range by the camp (layout 4246562): its centre, half sizes and turn, from the territory's LGB.
CAMP_RANGE = { x = 365.544, z = 61.372, half_x = 7.404, half_z = 7.258, rotation = 0.57 }

QUEST_SEQUENCE_AFTER_WIN = 5
SEQUENCE_FIGHTING = 2
SEQUENCE_CAMP = 3
SEQUENCE_PULLED = 5
SEQUENCE_WON = 8
SEQUENCE_FAILED = 0xFE
FINISH_SCENE = 8
FINISH_SCENE_FLAGS = 0x2001
FAIL_DELAY_UPDATES = 12

-- Timers, in updates (half a second each.)
ALLY_AFTER = 1
PULLED_AFTER = 11
TALK_94_AFTER = 13
TALK_95_AFTER = 10

SPEAKER_ALLY = { layout = BNPC_ALLY, name = 517, icon = 0 }
TALK_ALLY_FIRST = 94
TALK_ALLY_SECOND = 95

BATTLE = Battle.new()
-- The ally went for the lesser enemies (BNpcBase 1426 every time), nearest first.
BATTLE:ally(BNPC_ALLY, { role = "dps", split = false, focus = { "adds" }, order = "nearest" })
BATTLE:enemy(BNPC_BOSS, { group = "boss", passive = true })
for _, layout in ipairs(FIRST_GROUP) do
    BATTLE:enemy(layout, { group = "adds", passive = true })
end
for _, enemy in ipairs(BOSS_GROUP) do
    BATTLE:enemy(enemy[1], { group = "adds", attacks = enemy[2], passive = true })
end

local over = false
local fail_in = nil
local phase = 1
local boss_group_out = false
local timers = {}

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

function playerNearBossGroupSpot(info)
    local player = info and info.player
    if player == nil then
        return false
    end
    local dx, dz = player.x - BOSS_GROUP_AT.x, player.z - BOSS_GROUP_AT.z
    return dx * dx + dz * dz <= BOSS_GROUP_WITHIN * BOSS_GROUP_WITHIN
end

function playerInCampRange(info)
    local player = info and info.player
    if player == nil then
        return false
    end
    local dx, dz = player.x - CAMP_RANGE.x, player.z - CAMP_RANGE.z
    local c, s = math.cos(CAMP_RANGE.rotation), math.sin(CAMP_RANGE.rotation)
    local lx, lz = dx * c - dz * s, dx * s + dz * c
    return math.abs(lx) <= CAMP_RANGE.half_x and math.abs(lz) <= CAMP_RANGE.half_z
end

function bossGroupLayouts()
    local layouts = { BNPC_BOSS }
    for _, enemy in ipairs(BOSS_GROUP) do
        table.insert(layouts, enemy[1])
    end
    return layouts
end

function onSetup(director)
    director:set_sequence(1)
    BATTLE:spawn(director, FIRST_GROUP)
end

function onCommence(director)
    phase = SEQUENCE_FIGHTING
    director:set_sequence(SEQUENCE_FIGHTING)
end

-- The player at the camp: the ally rides in, then the boss's group comes for them.
function camp(director)
    phase = SEQUENCE_CAMP
    director:set_sequence(SEQUENCE_CAMP)
    after(ALLY_AFTER, function(d)
        BATTLE:spawn(d, { BNPC_ALLY })
    end)
    after(PULLED_AFTER, function(d)
        phase = SEQUENCE_PULLED
        d:set_sequence(SEQUENCE_PULLED)
        BATTLE:engage(d, { BNPC_BOSS }, nil)
        for _, enemy in ipairs(BOSS_GROUP) do
            BATTLE:engage(d, { enemy[1] }, enemy[2])
        end
        after(TALK_94_AFTER, function(d2)
            talk(d2, SPEAKER_ALLY, TALK_ALLY_FIRST)
            after(TALK_95_AFTER, function(d3) talk(d3, SPEAKER_ALLY, TALK_ALLY_SECOND) end)
        end)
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
    if not boss_group_out and phase >= SEQUENCE_FIGHTING and playerNearBossGroupSpot(info) then
        boss_group_out = true
        BATTLE:spawn(director, bossGroupLayouts())
    end
    if phase == SEQUENCE_FIGHTING and boss_group_out and playerInCampRange(info) then
        camp(director)
    end
    BATTLE:update(director, health, player_health, info)
end

function onActorDeath(director, layout_id, position)
    if over then
        return
    end
    BATTLE:died(director, layout_id)
    -- The win came with the boss's health at 0 on retail, before its death animation.
    if layout_id == BNPC_BOSS then
        over = true
        timers = {}
        director:set_sequence(SEQUENCE_WON)
        director:complete_quest_battle(QUEST_SEQUENCE_AFTER_WIN, false, FINISH_SCENE, FINISH_SCENE_FLAGS)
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

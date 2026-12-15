-- Quest battle 89: Guardian of Eorzea's (GaiUse315_01456, quest 1456), in territory 379, whose level isn't known, so
-- its NPCs live in a drop-in of its own (`territory_379.json`, layer QB_89). Layout IDs, levels, HP, positions,
-- looks, the start spot and every time below are retail's: Bob's Chronofoil capture 440a1109 of 2026-12-15
-- (`questkit chronofoil --battle 0.12`: one run, won 66 s after the fight began by a level 50 Summoner.) One run:
-- nothing here was seen twice, and what a second would settle is in known-issues.md.
--   * Out from the start: the first of them (4755440, BNpcBase 3101, BNpcName 2872, level 50, 9009 HP) and seven
--     event NPCs watching (ENpcBases 1009062 to 1009067 and 1009436.) The opening scene 1 (0xF8412FFF), then scene
--     60000 with sequence 2: he takes the player on.
--   * 3.06 s after: his battle talk 159. 7.05 s after: NpcYell 2240 from 1009436.
--   * His health under 70 % (69.8 % by the hit that did it): sequence 3 in that instant. He stands down:
--     ActorControl 32 `[1]` and 31 `[1]` from him, untargetable (54 `[0]`), off the player's enemy list, and nothing
--     takes his health down (the Summoner's damage over time had 25 s to). NpcYell 2241 (1009066) 0.67 s after, his
--     talk 160 at 3.06, NpcYell 2242 (1009067) at 4.66, talks 161 (1009065), 162 (1009064), 163 and 164 (1009436) at
--     7.05, 11.08, 15.07 and 19.06 (4.0 s apart, as long as each shows.)
--   * 20.08 s after sequence 3: sequence 4. 1009436 fades (607 `[itself, 1, 0, 100]`, 0.04 s after) and is let go
--     with no DeleteActor; 1.37 s after the sequence the second (4755441, BNpcBase 3102, BNpcName 2873, level 50,
--     3857 HP) is out a yalm from where it had stood, after the player. 5.05 s after the sequence the first takes it
--     up again: 32 `[0]`, 31 `[0]`, 412 `[34]`, targetable, and a swing in that instant.
--   * His health under 40 % (43.7 % to 36.0 % by the hit that did it): sequence 5 in that instant, and he stands
--     down as before, his cast cut (CancelCast 540.) The second fights on. Talks 165 (1009063), 166 (1009062) and
--     167 (his) 3.06, 7.04 and 11.08 s after; sequence 6 12.05 s after, and he takes it up with no wait.
--   * The second down: its talk 170 in that instant.
--   * His talk 168 as a hit took him from 31.4 % to 15.7 %, 169 as the next took him to 4.4 %: under 30 % and under
--     10 % here, a guess within those.
--   * His health at 0: 2.09 s later scene 60001 with sequence 7 ("Duty Complete"), then the battle's scene 7
--     (0xF8402EFB); the quest to sequence 255, and out.
-- Lost (no lost run recorded): your health at 0, sequence 0xFE and out 6 s later, as every quest battle.

-- Where retail puts the player and which way they face: ZoneInit's spot and their SpawnPlayer.
START_POSITION = { x = 129.25, y = -6.33, z = -539.27 }
START_ROTATION = 2.836
-- The opening scene, as retail played it here.
OPENING_SCENE_FLAGS = 0xF8412FFF

BNPC_FIRST = 4755440
BNPC_SECOND = 4755441
-- The one of those watching who comes out as the second.
ENPC_SECOND = 4868546
ENPC_YELLS_FIRST = 4759678
ENPC_YELLS_SECOND = 4759679
ENPC_TALK_161 = 4759677
ENPC_TALK_162 = 4759676
ENPC_TALK_165 = 4759674
ENPC_TALK_166 = 4759673
WATCHING = {
    ENPC_SECOND, ENPC_YELLS_SECOND, ENPC_YELLS_FIRST, ENPC_TALK_161, ENPC_TALK_162, ENPC_TALK_165, ENPC_TALK_166,
}

QUEST_SEQUENCE_AFTER_WIN = 255
SEQUENCE_FIGHTING = 2
SEQUENCE_FIRST_PAUSE = 3
SEQUENCE_SECOND_OUT = 4
SEQUENCE_SECOND_PAUSE = 5
SEQUENCE_LAST = 6
SEQUENCE_WON = 7
SEQUENCE_FAILED = 0xFE
FINISH_SCENE = 7
FINISH_SCENE_FLAGS = 0xF8402EFB
FAIL_DELAY_UPDATES = 12

-- His health, in percent, as he stands down and as he says his last two lines.
FIRST_PAUSE_BELOW = 70
SECOND_PAUSE_BELOW = 40
TALK_168_BELOW = 30
TALK_169_BELOW = 10

-- Standing down and taking it up again, as retail's ActorControls from him had it.
CONTROL_DOWN_1 = 32
CONTROL_DOWN_2 = 31
CONTROL_UP = 412
CONTROL_UP_PARAM = 34
-- CancelCast's message for the cast his standing down cut.
CAST_CUT = 540

-- Timers, in updates (half a second each), from the sequence each follows.
TALK_159_AFTER = 6
YELL_2240_AFTER = 14
-- After sequence 3.
FIRST_PAUSE = {
    yells = { { 1, ENPC_YELLS_FIRST, 2241 }, { 9, ENPC_YELLS_SECOND, 2242 } },
    talks = { { 6, "first", 160 }, { 14, "e161", 161 }, { 22, "e162", 162 }, { 30, "second_watching", 163 },
              { 38, "second_watching", 164 } },
    ends_after = 40,
}
-- After sequence 4.
SECOND_OUT_AFTER = 3
FIRST_UP_AFTER = 10
-- After sequence 5.
SECOND_PAUSE = {
    talks = { { 6, "e165", 165 }, { 14, "e166", 166 }, { 22, "first", 167 } },
    ends_after = 24,
}
-- The win, after his health reached 0 (2.09 s.)
WON_AFTER_DEATH = 4

-- Who's talking (DirectorPopupMessage), with retail's names and portraits. Those watching aren't battle NPCs: kind
-- 3, under their ENpcResident.
SPEAKERS = {
    first = { layout = BNPC_FIRST, name = 2872, icon = 73168 },
    second = { layout = BNPC_SECOND, name = 2873, icon = 73171 },
    second_watching = { layout = ENPC_SECOND, name = 1009436, icon = 73171, kind = 3 },
    e161 = { layout = ENPC_TALK_161, name = 1009065, icon = 73169, kind = 3 },
    e162 = { layout = ENPC_TALK_162, name = 1009064, icon = 73170, kind = 3 },
    e165 = { layout = ENPC_TALK_165, name = 1009063, icon = 73172, kind = 3 },
    e166 = { layout = ENPC_TALK_166, name = 1009062, icon = 73173, kind = 3 },
}
TALK_FIRST = 159
TALK_SECOND_DOWN = 170
TALK_168 = 168
TALK_169 = 169

BATTLE = Battle.new()
BATTLE:enemy(BNPC_FIRST, { group = "first", passive = true })
BATTLE:enemy(BNPC_SECOND, { group = "second" })

local over = false
local fail_in = nil
local phase = 1
local standing_down = false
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

function talk(director, who, text)
    local speaker = SPEAKERS[who]
    director:battle_talk(speaker.layout, speaker.name, text, speaker.icon, nil, speaker.kind)
end

function sequence(director, number)
    phase = number
    director:set_sequence(number)
end

-- He stands down: out of the fight, untouchable, whatever he was casting cut.
function standDown(director)
    standing_down = true
    director:stop_cast(BNPC_FIRST, CAST_CUT)
    director:hold_bnpc(BNPC_FIRST)
    director:set_invulnerable(BNPC_FIRST, true)
    director:bnpc_control(BNPC_FIRST, CONTROL_DOWN_1, { 1 })
    director:bnpc_control(BNPC_FIRST, CONTROL_DOWN_2, { 1 })
    director:set_targetable(BNPC_FIRST, false)
end

-- And takes it up again, his timeline's points `after` this sequence beginning.
function takeUp(director)
    standing_down = false
    director:bnpc_control(BNPC_FIRST, CONTROL_DOWN_1, { 0 })
    director:bnpc_control(BNPC_FIRST, CONTROL_DOWN_2, { 0 })
    director:bnpc_control(BNPC_FIRST, CONTROL_UP, { CONTROL_UP_PARAM })
    director:set_targetable(BNPC_FIRST, true)
    director:set_invulnerable(BNPC_FIRST, false)
    director:hold_bnpc(BNPC_FIRST, false)
    BATTLE:engage(director, { BNPC_FIRST }, nil)
    director:restart_timeline(BNPC_FIRST, phase)
end

function say(director, lines)
    for _, yell in ipairs(lines.yells or {}) do
        after(yell[1], function(d) d:yell(yell[2], yell[3]) end)
    end
    for _, line in ipairs(lines.talks) do
        after(line[1], function(d) talk(d, line[2], line[3]) end)
    end
end

function firstPause(director)
    if over or phase ~= SEQUENCE_FIGHTING then
        return
    end
    sequence(director, SEQUENCE_FIRST_PAUSE)
    standDown(director)
    say(director, FIRST_PAUSE)
    after(FIRST_PAUSE.ends_after, secondOut)
end

function secondOut(director)
    sequence(director, SEQUENCE_SECOND_OUT)
    director:fade_out_bnpc(ENPC_SECOND)
    after(SECOND_OUT_AFTER, function(d)
        d:let_go_unseen(ENPC_SECOND)
        BATTLE:spawn(d, { BNPC_SECOND })
    end)
    after(FIRST_UP_AFTER, takeUp)
end

function secondPause(director)
    if over or phase ~= SEQUENCE_SECOND_OUT or standing_down then
        return false
    end
    sequence(director, SEQUENCE_SECOND_PAUSE)
    standDown(director)
    say(director, SECOND_PAUSE)
    after(SECOND_PAUSE.ends_after, function(d)
        sequence(d, SEQUENCE_LAST)
        takeUp(d)
    end)
    return true
end

function won(director)
    over = true
    timers = {}
    director:set_sequence(SEQUENCE_WON)
    director:complete_quest_battle(QUEST_SEQUENCE_AFTER_WIN, false, FINISH_SCENE, FINISH_SCENE_FLAGS)
end

function onSetup(director)
    director:set_sequence(1)
    BATTLE:spawn(director, { BNPC_FIRST })
    for _, layout in ipairs(WATCHING) do
        director:spawn_bnpc(layout)
    end
end

function onCommence(director)
    sequence(director, SEQUENCE_FIGHTING)
    BATTLE:engage(director, { BNPC_FIRST }, nil)
    after(TALK_159_AFTER, function(d) talk(d, "first", TALK_FIRST) end)
    after(YELL_2240_AFTER, function(d)
        if phase == SEQUENCE_FIGHTING then
            d:yell(ENPC_SECOND, 2240)
        end
    end)
end

BATTLE:onHealth(BNPC_FIRST, FIRST_PAUSE_BELOW, firstPause)
BATTLE:onHealth(BNPC_FIRST, TALK_168_BELOW, function(d) talk(d, "first", TALK_168) end)
BATTLE:onHealth(BNPC_FIRST, TALK_169_BELOW, function(d) talk(d, "first", TALK_169) end)

local second_pause_done = false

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
    -- Under 40 % once the second is out and he has taken the fight up again (a hit that takes him under it before
    -- then waits for that.)
    local his = health and health[BNPC_FIRST]
    if not second_pause_done and his ~= nil and his <= SECOND_PAUSE_BELOW and secondPause(director) then
        second_pause_done = true
    end
end

function onActorDeath(director, layout_id, position)
    if over then
        return
    end
    BATTLE:died(director, layout_id)
    if layout_id == BNPC_SECOND then
        talk(director, "second", TALK_SECOND_DOWN)
    elseif layout_id == BNPC_FIRST then
        timers = {}
        after(WON_AFTER_DEATH, won)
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

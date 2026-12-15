-- Quest: When the Cold Sets In
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 77411363 (2026-12-15) (fixture tools/questkit/fixtures/1459-77411363.json) and Bob's Chronofoil capture 7e2f73f6 (2026-12-15) (fixture tools/questkit/fixtures/1459-7e2f73f6.json) and Bob's Chronofoil capture 440a1109 (2026-12-15) (fixture tools/questkit/fixtures/1459.json):
-- Sequence 0:
--   ACTOR0 (Haurchefant): scene 0 (HIDE_HOTBAR, a yield), 1 (SET_BASE | HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Drillemont): scene 2 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR2 (mistreated merchant): scene 4 (HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   walking into EVENTRANGE0: scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 3120, vars 01 00 00 00 00 00, notices [[2, [1, 2]]]
--   defeating 3119 -> sequence 4, vars 00 00 00 00 00 00, notices [[2, [2, 2]]]
-- Sequence 4:
--   ACTOR10 (House Durendaire knight): scene 18 (HIDE_HOTBAR), 19 (SET_BASE | HIDE_HOTBAR) -> sequence 5, notices [[3, []]]
-- Sequence 5:
--   ACTOR10 (House Durendaire knight): scene 29 (HIDE_HOTBAR) -> sequence 6, notices [[4, []]]
-- Sequence 6:
--   ACTOR1 (Drillemont): scene 39 (HIDE_HOTBAR) -> sequence 7, notices [[5, []]]
-- Sequence 7:
--   ACTOR0 (Haurchefant): scene 49 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[6, []]]
-- Sequence 255:
--   ACTOR12 (Slafborn): scene 51 (HIDE_HOTBAR, a yield) -> completed
-- The 2 enemies of sequence 3 count in any order (UI8AL).

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- Which step of the quest this event is (the sequence notes above), the scene after a progress bar, and the reward
-- the player picked (the scenes after it show it.)
step = nil
after_bar = nil
chosen = 0

function play(player, scene, flags, params)
    current_scene = scene
    player:play_scene(scene, flags, params or {})
end

-- Quest variables: UI8A..F are bytes 0..5, H is the high nibble and L the low one.
function getVar(player, byte, high)
    local value = player:get_quest_var(EVENT_ID, byte)
    if high then
        return value >> 4
    end
    return value & 0x0F
end

function setVar(player, byte, high, nibble)
    local value = player:get_quest_var(EVENT_ID, byte)
    if high then
        value = (value & 0x0F) | (nibble << 4)
    else
        value = (value & 0xF0) | nibble
    end
    player:set_quest_var(EVENT_ID, byte, value)
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        step = 3
        play(player, 4, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR10 then
        step = 7
        play(player, 18, HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR10 then
        step = 8
        play(player, 29, HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR1 then
        step = 9
        play(player, 39, HIDE_HOTBAR)
        return
    elseif sequence == 7 and BASE_ID == ACTOR0 then
        step = 10
        play(player, 49, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR12 then
        step = 11
        play(player, 51, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEnterTrigger(player, arg)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 3 and arg == EVENTRANGE0 then
        step = 4
        play(player, 6, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The enemies of sequence 3, in any order: UI8AL counts them.
KILLS_3 = { [ENEMY1] = true, [ENEMY0] = true }

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 3 and KILLS_3[layout_id] then
        local count = getVar(player, 0, false) + 1
        if count >= 2 then
            player:event_notice(EVENT_ID, 2, { 2, 2 })
            player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
            player:quest_sequence(EVENT_ID, 4)
        else
            setVar(player, 0, false, count)
            player:event_notice(EVENT_ID, 2, { count, 2 })
        end
    end
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    if step == 1 and scene == 0 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 1, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 4 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 6 then
        player:spawn_quest_bnpc(ENEMY1)
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 7 and scene == 18 then
        play(player, 19, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 7 and scene == 19 then
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 8 and scene == 29 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 6)
    elseif step == 9 and scene == 39 then
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 7)
    elseif step == 10 and scene == 49 then
        player:event_notice(EVENT_ID, 6, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 11 and scene == 51 then
        if results[1] ~= 1 then
            -- The reward window closed: the quest stays open.
            if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
                player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
            end
            player:finish_event()
            return
        end
        chosen = results[2] or 0
        player:finish_event()
        player:finish_quest(EVENT_ID, chosen)
        return
    end

    player:finish_event()
end

function onYield(scene, id, results, player)
    sceneFinished(scene, results, player)
end

function onReturn(scene, results, player)
    sceneFinished(scene, results, player)
end

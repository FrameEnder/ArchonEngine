-- Quest: Extending Fences
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 0088d0dc (2026-11-30) (fixture tools/questkit/fixtures/157.json):
-- Sequence 0:
--   ACTOR0 (Luquelot): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1
-- Sequence 1:
--   defeating ENEMY0, vars 01 10 00 00 00 00, notices [[0, [1, 6, 21664]]]
--   defeating ENEMY0, vars 02 20 00 00 00 00, notices [[0, [2, 6, 21664]]]
--   defeating ENEMY0, vars 03 30 00 00 00 00, notices [[0, [3, 6, 21664]]]
--   defeating ENEMY0, vars 04 40 00 00 00 00, notices [[0, [4, 6, 21664]]]
--   defeating ENEMY0, vars 05 50 00 00 00 00, notices [[0, [5, 6, 21664]]]
--   defeating ENEMY0 -> sequence 255, vars 00 60 00 00 00 00, notices [[0, [6, 6, 21664]]]
-- Sequence 255:
--   ACTOR0 (Luquelot): scene 1 (HIDE_HOTBAR), 100 (HIDE_HOTBAR, a yield) -> completed
-- The 6 enemies of sequence 1 count in any order (UI8AL).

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
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 8
        play(player, 1, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The enemies of sequence 1, in any order: UI8AL counts them.
KILLS_1 = { [ENEMY0] = true }

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 1 and KILLS_1[base_id] then
        local count = getVar(player, 0, false) + 1
        if count >= 6 then
            player:event_notice(EVENT_ID, 0, { 6, 6, 21664 })
            player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
            player:set_quest_var(EVENT_ID, 1, 0x60) -- UI8B
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, getVar(player, 1, true) + 1)
            player:event_notice(EVENT_ID, 0, { count, 6, 21664 })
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
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 8 and scene == 1 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 100, HIDE_HOTBAR)
        return
    elseif step == 8 and scene == 100 then
        if results[1] ~= 1 then
            -- The reward window closed: the quest stays open.
            if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
                player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
            end
            player:finish_event()
            return
        end
        chosen = results[2] or 0
        player:npc_trade_taken()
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

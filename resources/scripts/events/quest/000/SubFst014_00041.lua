-- Quest: Covered in Roses
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 0088d0dc (2026-11-30) (fixture tools/questkit/fixtures/41.json):
-- Sequence 0:
--   ACTOR0 (Samiane): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT0 (Azeyma rose hip): scene 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 100 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 10 00 00 00 80, notices [[0, [1, 6, 25302]]]
--   EOBJECT1 (Azeyma rose hip): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 98 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 02 20 00 00 00 c0, notices [[0, [2, 6, 25302]]]
--   EOBJECT2 (Azeyma rose hip): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 96 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 03 30 00 00 00 e0, notices [[0, [3, 6, 25302]]]
--   EOBJECT3 (Azeyma rose hip): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 94 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 04 40 00 00 00 f0, notices [[0, [4, 6, 25302]]]
--   EOBJECT4 (Azeyma rose hip): scene 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 92 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 05 50 00 00 00 f8, notices [[0, [5, 6, 25302]]]
--   EOBJECT5 (Azeyma rose hip): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 90 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, vars 00 60 00 00 00 00, notices [[0, [6, 6, 25302]]]
-- Sequence 255:
--   ACTOR0 (Samiane): scene 7 (HIDE_HOTBAR), 88 (HIDE_HOTBAR, a yield) -> completed
-- The 6 talks of sequence 1 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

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

-- BitFlag8: flag 1 is the top bit of UI8F, as retail sets it.
function hasFlag(player, flag)
    return (player:get_quest_var(EVENT_ID, 5) & (0x80 >> (flag - 1))) ~= 0
end

function setFlag(player, flag)
    player:set_quest_var(EVENT_ID, 5, player:get_quest_var(EVENT_ID, 5) | (0x80 >> (flag - 1)))
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT0 and not hasFlag(player, 1) then
        step = 2
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT1 and not hasFlag(player, 2) then
        step = 3
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT2 and not hasFlag(player, 3) then
        step = 4
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT3 and not hasFlag(player, 4) then
        step = 5
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT4 and not hasFlag(player, 5) then
        step = 6
        play(player, 5, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT5 and not hasFlag(player, 6) then
        step = 7
        play(player, 6, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 8
        play(player, 7, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventActionCast(player)
    if after_bar ~= nil then
        local scene = after_bar
        after_bar = nil
        play(player, scene.scene, scene.flags)
        return
    end
    player:finish_event()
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
    elseif step == 2 and scene == 1 then
        after_bar = { scene = 100, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 2 and scene == 100 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 6, 25302 })
        if count >= 6 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x60)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, count) -- UI8BH: moves with the count
            setFlag(player, 1)
        end
    elseif step == 3 and scene == 2 then
        after_bar = { scene = 98, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 3 and scene == 98 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 6, 25302 })
        if count >= 6 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x60)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, count) -- UI8BH: moves with the count
            setFlag(player, 2)
        end
    elseif step == 4 and scene == 3 then
        after_bar = { scene = 96, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 4 and scene == 96 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 6, 25302 })
        if count >= 6 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x60)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, count) -- UI8BH: moves with the count
            setFlag(player, 3)
        end
    elseif step == 5 and scene == 4 then
        after_bar = { scene = 94, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 5 and scene == 94 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 6, 25302 })
        if count >= 6 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x60)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, count) -- UI8BH: moves with the count
            setFlag(player, 4)
        end
    elseif step == 6 and scene == 5 then
        after_bar = { scene = 92, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 6 and scene == 92 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 6, 25302 })
        if count >= 6 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x60)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, count) -- UI8BH: moves with the count
            setFlag(player, 5)
        end
    elseif step == 7 and scene == 6 then
        after_bar = { scene = 90, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 7 and scene == 90 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 6, 25302 })
        if count >= 6 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x60)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, count) -- UI8BH: moves with the count
            setFlag(player, 6)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 8 and scene == 7 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 88, HIDE_HOTBAR)
        return
    elseif step == 8 and scene == 88 then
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

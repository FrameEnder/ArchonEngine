-- Quest: Helm Me You Love Me
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and scenes and effects from Bob's Chronofoil capture of 2026-11-16 (fixture tools/questkit/fixtures/865.json):
-- Sequence 0:
--   ACTOR0 (Bloeidin): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 00 30 00 00 00
-- Sequence 1:
--   key item 2000672 on EOBJECT0 (kobold bomb): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 11 00 20 00 00 80, notices [[0, [1, 3]]]
--   key item 2000672 on EOBJECT2 (kobold bomb): scene 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 21 01 10 00 00 a0, notices [[0, [2, 3]]]
--   key item 2000672 on EOBJECT1 (kobold bomb): scene 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, vars 00 00 00 00 00 00, notices [[0, [3, 3]]]
-- Sequence 2:
--   EOBJECT3 (destination): scene 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_WAITING2_MIDDLE), 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 1892 -> sequence 3, vars 00 10 00 00 00 00, notices [[1, [21002]]]
-- Sequence 3:
--   ACTOR0 (Bloeidin): scene 10 (HIDE_HOTBAR, a yield), 11 (HIDE_HOTBAR) -> sequence 255, notices [[2, []]]
-- Sequence 255:
--   ACTOR1 (Blaugybal): scene 12 (HIDE_HOTBAR, a yield), 13 (HIDE_HOTBAR, a yield) -> completed
-- The 3 key item uses of sequence 1 work in any order: UI8AH counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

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
    elseif sequence == 2 and BASE_ID == EOBJECT3 then
        step = 5
        play(player, 8, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR0 then
        step = 7
        play(player, 10, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 8
        play(player, 12, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT0 and not hasFlag(player, 1) then
        step = 2
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT2 and not hasFlag(player, 3) then
        step = 3
        play(player, 7, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT1 and not hasFlag(player, 2) then
        step = 4
        play(player, 5, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 2 and layout_id == ENEMY0 then
        player:event_notice(EVENT_ID, 1, { 21002 })
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 3)
    end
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
        play(player, 1, HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:set_quest_var(EVENT_ID, 2, 0x30) -- UI8C
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 3 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 0, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, true, count)
            setVar(player, 2, true, 3 - count) -- UI8CH: moves with the count
            setVar(player, 0, false, 1) -- UI8AL
            setFlag(player, 1)
        end
    elseif step == 3 and scene == 7 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 0, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, true, count)
            setVar(player, 2, true, 3 - count) -- UI8CH: moves with the count
            setVar(player, 1, false, 1) -- UI8BL
            setFlag(player, 3)
        end
    elseif step == 4 and scene == 5 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 0, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, true, count)
            setVar(player, 2, true, 3 - count) -- UI8CH: moves with the count
            setFlag(player, 2)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 5 and scene == 8 then
        after_bar = { scene = 9, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_WAITING2_MIDDLE)
        return
    elseif step == 5 and scene == 9 then
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 7 and scene == 10 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 11, HIDE_HOTBAR)
        return
    elseif step == 7 and scene == 11 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 8 and scene == 12 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 13, HIDE_HOTBAR)
        return
    elseif step == 8 and scene == 13 then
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

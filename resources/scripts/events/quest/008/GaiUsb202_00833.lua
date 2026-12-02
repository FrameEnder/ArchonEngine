-- Quest: Who Moved My Headcheese
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 1277d60a (2026-12-02, game 2026.11.25):
-- Sequence 0:
--   ACTOR0 (Kuzai Tazai): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 50 00 00 00 00
-- Sequence 1:
--   EOBJECT4 (destination): scene 10 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000650 on EOBJECT4 (destination): scene 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 40 00 00 00 08, notices [[0, [1, 5]]]
--   EOBJECT3 (destination): scene 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000650 on EOBJECT3 (destination): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 02 30 00 00 00 18, notices [[0, [2, 5]]]
--   EOBJECT2 (destination): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000650 on EOBJECT2 (destination): scene 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 03 20 00 00 00 38, notices [[0, [3, 5]]]
--   EOBJECT1 (destination): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000650 on EOBJECT1 (destination): scene 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 04 10 00 00 00 78, notices [[0, [4, 5]]]
--   EOBJECT0 (destination): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000650 on EOBJECT0 (destination): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, vars 00 00 00 00 00 00, notices [[0, [5, 5]]]
-- Sequence 2:
--   EOBJECT5 (destination): scene 12 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_WAITING_SHOR), 13 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 329, vars 01 00 00 00 00 00, notices [[1, [1, 2]]]
--   defeating 328 -> sequence 255, vars 00 00 00 00 00 00, notices [[1, [2, 2]]]
-- Sequence 255:
--   ACTOR0 (Kuzai Tazai): scene 24 (HIDE_HOTBAR, a yield) -> completed
-- The 5 key item uses of sequence 1 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.
-- The 2 enemies of sequence 2 count in any order (UI8AL).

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
    elseif sequence == 1 and BASE_ID == EOBJECT4 then
        step = 2
        play(player, 10, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT3 then
        step = 4
        play(player, 8, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT2 then
        step = 6
        play(player, 6, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT1 then
        step = 8
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT0 then
        step = 10
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == EOBJECT5 then
        step = 12
        play(player, 12, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 15
        play(player, 24, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT4 and not hasFlag(player, 5) then
        step = 3
        play(player, 11, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT3 and not hasFlag(player, 4) then
        step = 5
        play(player, 9, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT2 and not hasFlag(player, 3) then
        step = 7
        play(player, 7, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT1 and not hasFlag(player, 2) then
        step = 9
        play(player, 5, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT0 and not hasFlag(player, 1) then
        step = 11
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The enemies of sequence 2, in any order: UI8AL counts them.
KILLS_2 = { [ENEMY1] = true, [ENEMY0] = true }

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 2 and KILLS_2[layout_id] then
        local count = getVar(player, 0, false) + 1
        if count >= 2 then
            player:event_notice(EVENT_ID, 1, { 2, 2 })
            player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            player:event_notice(EVENT_ID, 1, { count, 2 })
        end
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
        player:set_quest_var(EVENT_ID, 1, 0x50) -- UI8B
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 10 then
    elseif step == 3 and scene == 11 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 5 - count) -- UI8BH: moves with the count
            setFlag(player, 5)
        end
    elseif step == 4 and scene == 8 then
    elseif step == 5 and scene == 9 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 5 - count) -- UI8BH: moves with the count
            setFlag(player, 4)
        end
    elseif step == 6 and scene == 6 then
    elseif step == 7 and scene == 7 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 5 - count) -- UI8BH: moves with the count
            setFlag(player, 3)
        end
    elseif step == 8 and scene == 4 then
    elseif step == 9 and scene == 5 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 5 - count) -- UI8BH: moves with the count
            setFlag(player, 2)
        end
    elseif step == 10 and scene == 2 then
    elseif step == 11 and scene == 3 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 5 - count) -- UI8BH: moves with the count
            setFlag(player, 1)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 12 and scene == 12 then
        after_bar = { scene = 13, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_WAITING_SHOR)
        return
    elseif step == 12 and scene == 13 then
        player:spawn_quest_bnpc(ENEMY1)
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 15 and scene == 24 then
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

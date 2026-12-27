-- Quest: Walking the Planks
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 0088d0dc (2026-11-30) (fixture tools/questkit/fixtures/386.json):
-- Sequence 0:
--   ACTOR0 (Waltheof): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT1 (Mun-Tuy beans): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 98 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 10 10 01 00 00 40, notices [[0, [1, 3, 22628]]]
--   EOBJECT2 (plate mail): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 96 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 20 11 01 10 00 60, notices [[0, [2, 3, 48008]]]
--   EOBJECT0 (crayfish balls): scene 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 100 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, vars 00 00 11 10 00 00, notices [[0, [3, 3, 21003]]]
-- Sequence 2:
--   ACTOR1 (Berthe): scene 4 (HIDE_HOTBAR), 94 (HIDE_HOTBAR), vars 11 00 01 10 00 00, notices [[1, [1, 3]]]
--   ACTOR2 (Kyleigh): scene 5 (HIDE_HOTBAR), 92 (HIDE_HOTBAR), vars 21 10 00 10 00 00, notices [[1, [2, 3]]]
--   ACTOR3 (Daranmert): scene 6 (HIDE_HOTBAR), 90 (HIDE_HOTBAR) -> sequence 255, vars 00 00 00 00 00 00, notices [[1, [3, 3]]]
-- Sequence 255:
--   ACTOR0 (Waltheof): scene 7 (HIDE_HOTBAR, a yield) -> completed
-- The 3 talks of sequence 1 work in any order: UI8AH counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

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

-- By hand (2026-12-02): sequence 2's three deliveries in any order. Each takes its item (ACTOR1's in UI8CH, ACTOR2's
-- in UI8CL, ACTOR3's in UI8DH, where sequence 1 put them), leaves the actor's mark (UI8AL, UI8BH; ACTOR3's wasn't
-- seen, the quest moving on with it: UI8BL) and counts in UI8AH with notice 1; the third: sequence 255, everything
-- cleared. The transcription set each variable to what the recorded order gave it (retail's values); these rules give
-- the same for that order.
function delivered(player, mark, item)
    local count = getVar(player, 0, true) + 1
    player:npc_trade_taken()
    player:event_notice(EVENT_ID, 1, { count, 3 })
    if count >= 3 then
        for byte = 0, 5 do
            if player:get_quest_var(EVENT_ID, byte) ~= 0 then
                player:set_quest_var(EVENT_ID, byte, 0)
            end
        end
        player:quest_sequence(EVENT_ID, 255)
        return
    end
    setVar(player, 0, true, count)
    setVar(player, mark[1], mark[2], 1)
    setVar(player, item[1], item[2], 0)
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT1 and not hasFlag(player, 2) then
        step = 2
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT2 and not hasFlag(player, 3) then
        step = 3
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT0 and not hasFlag(player, 1) then
        step = 4
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR1 and getVar(player, 0, false) == 0 then
        step = 5
        play(player, 4, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 and getVar(player, 1, true) == 0 then
        step = 6
        play(player, 5, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR3 and getVar(player, 1, false) == 0 then
        step = 7
        play(player, 6, HIDE_HOTBAR)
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
    elseif step == 2 and scene == 2 then
        after_bar = { scene = 98, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 2 and scene == 98 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 0, { 1, 3, 22628 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x11)
            player:set_quest_var(EVENT_ID, 3, 0x10)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, true, count)
            setVar(player, 1, true, 1) -- UI8BH
            setVar(player, 2, false, 1) -- UI8CL
            setFlag(player, 2)
        end
    elseif step == 3 and scene == 3 then
        after_bar = { scene = 96, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 3 and scene == 96 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 0, { 2, 3, 48008 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x11)
            player:set_quest_var(EVENT_ID, 3, 0x10)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, true, count)
            setVar(player, 1, false, 1) -- UI8BL
            setVar(player, 3, true, 1) -- UI8DH
            setFlag(player, 3)
        end
    elseif step == 4 and scene == 1 then
        after_bar = { scene = 100, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 4 and scene == 100 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 0, { 3, 3, 21003 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x11)
            player:set_quest_var(EVENT_ID, 3, 0x10)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, true, count)
            setVar(player, 2, true, 1) -- UI8CH: its item, by hand (2026-12-02; sequence 2 begins with it there)
            setFlag(player, 1)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 5 and scene == 4 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 94, HIDE_HOTBAR)
        return
    elseif step == 5 and scene == 94 then
        delivered(player, { 0, false }, { 2, true })
    elseif step == 6 and scene == 5 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 92, HIDE_HOTBAR)
        return
    elseif step == 6 and scene == 92 then
        delivered(player, { 1, true }, { 2, false })
    elseif step == 7 and scene == 6 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 90, HIDE_HOTBAR)
        return
    elseif step == 7 and scene == 90 then
        delivered(player, { 1, false }, { 3, true })
    elseif step == 8 and scene == 7 then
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

-- Quest: Brave New Companions
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7e2f73f6 (2026-12-15) (fixture tools/questkit/fixtures/1460-7e2f73f6.json) and Bob's Chronofoil capture 77411363 (2026-12-15) (fixture tools/questkit/fixtures/1460-77411363.json) and Bob's Chronofoil capture 440a1109 (2026-12-15) (fixture tools/questkit/fixtures/1460.json):
-- Sequence 0:
--   ACTOR0 (Slafborn): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Tataru): scene 2 (HIDE_HOTBAR) -> sequence 2, vars 00 80 00 00 00 00, notices [[0, [23154]]]
-- Sequence 2:
--   ACTOR8 (Yuyuhase): scene 22 (HIDE_HOTBAR, a yield), 23 (HIDE_HOTBAR), vars 01 70 00 00 00 02, notices [[1, [1, 8]]]
--   ACTOR4 (Laurentius): scene 10 (HIDE_HOTBAR, a yield), 11 (HIDE_HOTBAR), vars 02 60 00 00 00 22, notices [[1, [2, 8]]]
--   ACTOR9 (Ilberd): scene 25 (HIDE_HOTBAR, a yield), 26 (HIDE_HOTBAR), vars 03 50 00 00 00 23, notices [[1, [3, 8]]]
--   ACTOR6 (Aergmhus): scene 16 (HIDE_HOTBAR, a yield), 17 (HIDE_HOTBAR), vars 04 40 00 00 00 2b, notices [[1, [4, 8]]]
--   ACTOR7 (Ephemie): scene 19 (HIDE_HOTBAR, a yield), 20 (HIDE_HOTBAR), vars 05 30 00 00 00 2f, notices [[1, [5, 8]]]
--   ACTOR3 (Wilred): scene 7 (HIDE_HOTBAR, a yield), 8 (HIDE_HOTBAR), vars 06 20 00 00 00 6f, notices [[1, [6, 8]]]
--   ACTOR2 (Riol): scene 4 (HIDE_HOTBAR, a yield), 5 (HIDE_HOTBAR), vars 07 10 00 00 00 ef, notices [[1, [7, 8]]]
--   ACTOR5 (Alianne): scene 13 (HIDE_HOTBAR, a yield), 14 (HIDE_HOTBAR) -> sequence 3, vars 00 00 00 00 00 00, notices [[1, [8, 8]]]
-- Sequence 3:
--   ACTOR10 (Alphinaud): scene 29 (HIDE_HOTBAR), 30 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[2, []]], zone 351
-- Sequence 255:
--   ACTOR11 (Minfilia): scene 39 (SET_BASE | HIDE_HOTBAR), 40 (HIDE_HOTBAR, a yield), 41 (SET_BASE | HIDE_HOTBAR, a yield) -> completed
-- The 8 talks of sequence 2 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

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
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR8 and not hasFlag(player, 7) then
        step = 3
        play(player, 22, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR4 and not hasFlag(player, 3) then
        step = 4
        play(player, 10, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR9 and not hasFlag(player, 8) then
        step = 5
        play(player, 25, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR6 and not hasFlag(player, 5) then
        step = 6
        play(player, 16, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR7 and not hasFlag(player, 6) then
        step = 7
        play(player, 19, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR3 and not hasFlag(player, 2) then
        step = 8
        play(player, 7, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 and not hasFlag(player, 1) then
        step = 9
        play(player, 4, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR5 and not hasFlag(player, 4) then
        step = 10
        play(player, 13, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR10 then
        step = 11
        play(player, 29, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR11 then
        step = 12
        play(player, 39, SET_BASE | HIDE_HOTBAR)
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
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        player:event_notice(EVENT_ID, 0, { 23154 })
        player:set_quest_var(EVENT_ID, 1, 0x80) -- UI8B
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 22 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 23, HIDE_HOTBAR)
        return
    elseif step == 3 and scene == 23 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, { count, 8 })
        if count >= 8 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 8 - count) -- UI8BH: moves with the count
            setFlag(player, 7)
        end
    elseif step == 4 and scene == 10 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 11, HIDE_HOTBAR)
        return
    elseif step == 4 and scene == 11 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, { count, 8 })
        if count >= 8 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 8 - count) -- UI8BH: moves with the count
            setFlag(player, 3)
        end
    elseif step == 5 and scene == 25 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 26, HIDE_HOTBAR)
        return
    elseif step == 5 and scene == 26 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, { count, 8 })
        if count >= 8 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 8 - count) -- UI8BH: moves with the count
            setFlag(player, 8)
        end
    elseif step == 6 and scene == 16 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 17, HIDE_HOTBAR)
        return
    elseif step == 6 and scene == 17 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, { count, 8 })
        if count >= 8 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 8 - count) -- UI8BH: moves with the count
            setFlag(player, 5)
        end
    elseif step == 7 and scene == 19 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 20, HIDE_HOTBAR)
        return
    elseif step == 7 and scene == 20 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, { count, 8 })
        if count >= 8 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 8 - count) -- UI8BH: moves with the count
            setFlag(player, 6)
        end
    elseif step == 8 and scene == 7 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 8, HIDE_HOTBAR)
        return
    elseif step == 8 and scene == 8 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, { count, 8 })
        if count >= 8 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 8 - count) -- UI8BH: moves with the count
            setFlag(player, 2)
        end
    elseif step == 9 and scene == 4 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 5, HIDE_HOTBAR)
        return
    elseif step == 9 and scene == 5 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, { count, 8 })
        if count >= 8 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 8 - count) -- UI8BH: moves with the count
            setFlag(player, 1)
        end
    elseif step == 10 and scene == 13 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 14, HIDE_HOTBAR)
        return
    elseif step == 10 and scene == 14 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, { count, 8 })
        if count >= 8 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 8 - count) -- UI8BH: moves with the count
            setFlag(player, 4)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 11 and scene == 29 then
        play(player, 30, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 11 and scene == 30 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 255)
        player:finish_event()
        -- (The zone's layer filter moves on here: the server warps the player where they stand, as retail.)
        return
    elseif step == 12 and scene == 39 then
        play(player, 40, HIDE_HOTBAR)
        return
    elseif step == 12 and scene == 40 then
        if results[1] ~= 1 then
            -- The reward window closed: the quest stays open.
            if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
                player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
            end
            player:finish_event()
            return
        end
        chosen = results[2] or 0
        play(player, 41, SET_BASE | HIDE_HOTBAR, { chosen })
        return
    elseif step == 12 and scene == 41 then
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

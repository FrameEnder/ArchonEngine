-- Quest: Recruiting the Realm
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 77411363 (2026-12-15) (fixture tools/questkit/fixtures/1457-77411363.json) and Bob's Chronofoil capture 7e2f73f6 (2026-12-15) (fixture tools/questkit/fixtures/1457-7e2f73f6.json) and Bob's Chronofoil capture 440a1109 (2026-12-15) (fixture tools/questkit/fixtures/1457.json):
-- Sequence 0:
--   ACTOR0 (Alphinaud): scene 0 (HIDE_HOTBAR, a yield), 1 (SET_BASE | HIDE_HOTBAR) -> accepted, sequence 1, zone 351
-- Sequence 1:
--   ACTOR1 (Alphinaud): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR3 (Reyner): scene 4 (HIDE_HOTBAR), vars 01 00 00 00 00 40, notices [[1, [1, 5]]]
--   ACTOR4 (Carvallain): scene 6 (HIDE_HOTBAR), vars 02 00 00 00 00 60, notices [[1, [2, 5]]]
--   ACTOR5 (Rhoswen): scene 8 (HIDE_HOTBAR), vars 03 00 00 00 00 70, notices [[1, [3, 5]]]
--   ACTOR6 (H'naanza): scene 10 (HIDE_HOTBAR), vars 04 00 00 00 00 78, notices [[1, [4, 5]]]
--   ACTOR2 (Riol): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, vars 00 00 00 00 00 00, notices [[1, [5, 5]]]
-- Sequence 3:
--   ACTOR7 (Alphinaud): scene 12 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 4, notices [[2, []]]
-- Sequence 4:
--   ACTOR8 (Alphinaud): scene 13 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 5, notices [[3, []]]
-- Sequence 5:
--   ACTOR9 (Laurentius): scene 14 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 00 00 00 00 80, notices [[4, [1, 4]]]
--   ACTOR11 (Ceinguled): scene 17 (HIDE_HOTBAR), vars 02 00 00 00 00 a0, notices [[4, [2, 4]]]
--   ACTOR12 (Ursandel): scene 19 (HIDE_HOTBAR), vars 03 00 00 00 00 b0, notices [[4, [3, 4]]]
--   ACTOR10 (Alianne): scene 15 (HIDE_HOTBAR) -> sequence 6, vars 00 00 00 00 00 00, notices [[4, [4, 4]]]
-- Sequence 6:
--   ACTOR14 (Alphinaud): scene 22 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 7, notices [[5, []]]
-- Sequence 7:
--   ACTOR15 (Alphinaud): scene 25 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 8, notices [[6, []]]
-- Sequence 8:
--   ACTOR16 (Wilred): scene 26 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 00 00 00 00 80, notices [[7, [1, 5]]]
--   ACTOR17 (Ourcen): scene 27 (HIDE_HOTBAR), vars 02 00 00 00 00 c0, notices [[7, [2, 5]]]
--   ACTOR20 (Yellow Moon): scene 33 (HIDE_HOTBAR), vars 03 00 00 00 00 c8, notices [[7, [3, 5]]]
--   ACTOR18 (Syntgoht): scene 29 (HIDE_HOTBAR), vars 04 00 00 00 00 e8, notices [[7, [4, 5]]]
--   ACTOR19 (Landebert): scene 31 (HIDE_HOTBAR) -> sequence 9, vars 00 00 00 00 00 00, notices [[7, [5, 5]]]
-- Sequence 9:
--   ACTOR15 (Alphinaud): scene 35 (SET_BASE | HIDE_HOTBAR), 36 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[8, []]]
-- Sequence 255:
--   ACTOR0 (Alphinaud): scene 38 (HIDE_HOTBAR, a yield) -> completed
-- The 5 talks of sequence 2 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.
-- The 4 talks of sequence 5 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.
-- The 5 talks of sequence 8 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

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
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR3 and not hasFlag(player, 2) then
        step = 3
        play(player, 4, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR4 and not hasFlag(player, 3) then
        step = 4
        play(player, 6, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR5 and not hasFlag(player, 4) then
        step = 5
        play(player, 8, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR6 and not hasFlag(player, 5) then
        step = 6
        play(player, 10, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 and not hasFlag(player, 1) then
        step = 7
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR7 then
        step = 8
        play(player, 12, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR8 then
        step = 9
        play(player, 13, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR9 and not hasFlag(player, 1) then
        step = 10
        play(player, 14, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR11 and not hasFlag(player, 3) then
        step = 11
        play(player, 17, HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR12 and not hasFlag(player, 4) then
        step = 12
        play(player, 19, HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR10 and not hasFlag(player, 2) then
        step = 13
        play(player, 15, HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR14 then
        step = 14
        play(player, 22, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 7 and BASE_ID == ACTOR15 then
        step = 15
        play(player, 25, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 8 and BASE_ID == ACTOR16 and not hasFlag(player, 1) then
        step = 16
        play(player, 26, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 8 and BASE_ID == ACTOR17 and not hasFlag(player, 2) then
        step = 17
        play(player, 27, HIDE_HOTBAR)
        return
    elseif sequence == 8 and BASE_ID == ACTOR20 and not hasFlag(player, 5) then
        step = 18
        play(player, 33, HIDE_HOTBAR)
        return
    elseif sequence == 8 and BASE_ID == ACTOR18 and not hasFlag(player, 3) then
        step = 19
        play(player, 29, HIDE_HOTBAR)
        return
    elseif sequence == 8 and BASE_ID == ACTOR19 and not hasFlag(player, 4) then
        step = 20
        play(player, 31, HIDE_HOTBAR)
        return
    elseif sequence == 9 and BASE_ID == ACTOR15 then
        step = 21
        play(player, 35, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 22
        play(player, 38, HIDE_HOTBAR)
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
        play(player, 1, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
        player:finish_event()
        -- (The zone's layer filter moves on here: the server warps the player where they stand, as retail.)
        return
    elseif step == 2 and scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 4 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setFlag(player, 2)
        end
    elseif step == 4 and scene == 6 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setFlag(player, 3)
        end
    elseif step == 5 and scene == 8 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setFlag(player, 4)
        end
    elseif step == 6 and scene == 10 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setFlag(player, 5)
        end
    elseif step == 7 and scene == 3 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setFlag(player, 1)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 8 and scene == 12 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 9 and scene == 13 then
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 10 and scene == 14 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 4, { count, 4 })
        if count >= 4 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 6)
        else
            setVar(player, 0, false, count)
            setFlag(player, 1)
        end
    elseif step == 11 and scene == 17 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 4, { count, 4 })
        if count >= 4 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 6)
        else
            setVar(player, 0, false, count)
            setFlag(player, 3)
        end
    elseif step == 12 and scene == 19 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 4, { count, 4 })
        if count >= 4 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 6)
        else
            setVar(player, 0, false, count)
            setFlag(player, 4)
        end
    elseif step == 13 and scene == 15 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 4, { count, 4 })
        if count >= 4 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 6)
        else
            setVar(player, 0, false, count)
            setFlag(player, 2)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 14 and scene == 22 then
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 7)
    elseif step == 15 and scene == 25 then
        player:event_notice(EVENT_ID, 6, {})
        player:quest_sequence(EVENT_ID, 8)
    elseif step == 16 and scene == 26 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 7, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 9)
        else
            setVar(player, 0, false, count)
            setFlag(player, 1)
        end
    elseif step == 17 and scene == 27 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 7, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 9)
        else
            setVar(player, 0, false, count)
            setFlag(player, 2)
        end
    elseif step == 18 and scene == 33 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 7, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 9)
        else
            setVar(player, 0, false, count)
            setFlag(player, 5)
        end
    elseif step == 19 and scene == 29 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 7, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 9)
        else
            setVar(player, 0, false, count)
            setFlag(player, 3)
        end
    elseif step == 20 and scene == 31 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 7, { count, 5 })
        if count >= 5 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 9)
        else
            setVar(player, 0, false, count)
            setFlag(player, 4)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 21 and scene == 35 then
        play(player, 36, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 21 and scene == 36 then
        player:event_notice(EVENT_ID, 8, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 22 and scene == 38 then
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

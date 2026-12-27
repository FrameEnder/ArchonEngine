-- Quest: Carline Memories
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7b52c5a7 (2026-12-09) (fixture tools/questkit/fixtures/1482.json):
-- Sequence 0:
--   ACTOR0 (deputy postmoogle): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 10 00 00 00 00
-- Sequence 1:
--   ACTOR1 (Mother Miounne): scene 2 (HIDE_HOTBAR, a yield), 3 (HIDE_HOTBAR) -> sequence 2, vars 00 00 00 00 00 00, notices [[0, []]]
-- Sequence 2:
--   EOBJECT1 (carline): scene 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 00 11 00 00 00 40, notices [[1, [1, 2, 25008]]]
--   EOBJECT0 (carline): scene 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 10 22 00 00 00 c0, notices [[1, [2, 2, 25008]]]
--   EOBJECT3 (carline): scene 12 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 13 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 11 23 00 00 00 d0, notices [[2, [1, 2, 25008]]]
--   EOBJECT2 (carline): scene 10 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, vars 00 40 00 00 00 00, notices [[2, [2, 2, 25008]]]
-- Sequence 3:
--   ACTOR1 (Mother Miounne): scene 14 (HIDE_HOTBAR, a yield), 15 (HIDE_HOTBAR) -> sequence 4, vars 00 00 00 00 00 00, notices [[3, []]]
-- Sequence 4:
--   EOBJECT4 (destination): scene 16 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_WAITING3_LONG), 17 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 255, notices [[4, []]]
-- Sequence 255:
--   ACTOR1 (Mother Miounne): scene 19 (SET_BASE | HIDE_HOTBAR, a yield) -> completed
-- The 4 talks of sequence 2 work in any order: UI8BL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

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

-- One of sequence 2's four is found: `flag` its BitFlag8, `pair` which of the two todos it's of (EOBJECT0 and
-- EOBJECT1 the first, EOBJECT2 and EOBJECT3 the second; each asks for two.) The client's script reads UI8BH as the
-- first pair's count and UI8AL as the second's; retail also kept the count of all four in UI8BL and set UI8AH to 1
-- as the first pair was done (Bob's Chronofoil capture 7b52c5a7: EOBJECT1, EOBJECT0, EOBJECT3, EOBJECT2, vars
-- 00 11 .. 40, 10 22 .. c0, 11 23 .. d0.) The notice names how many of its pair are found. Any order here; what
-- UI8AH is when the second pair is done first wasn't seen (it's left alone.)
function found(player, flag, pair)
    local all = getVar(player, 1, false) + 1
    local of_pair
    if pair == 1 then
        of_pair = getVar(player, 1, true) + 1
    else
        of_pair = getVar(player, 0, false) + 1
    end
    player:event_notice(EVENT_ID, pair, { of_pair, 2, 25008 })
    if all >= 4 then
        player:set_quest_var(EVENT_ID, 0, 0x00)
        player:set_quest_var(EVENT_ID, 1, 0x40)
        player:set_quest_var(EVENT_ID, 2, 0x00)
        player:set_quest_var(EVENT_ID, 3, 0x00)
        player:set_quest_var(EVENT_ID, 4, 0x00)
        player:set_quest_var(EVENT_ID, 5, 0x00)
        player:quest_sequence(EVENT_ID, 3)
        return
    end
    setVar(player, 1, false, all)
    if pair == 1 then
        setVar(player, 1, true, of_pair)
        if of_pair >= 2 then
            setVar(player, 0, true, 1)
        end
    else
        setVar(player, 0, false, of_pair)
    end
    setFlag(player, flag)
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
    elseif sequence == 2 and BASE_ID == EOBJECT1 and not hasFlag(player, 2) then
        step = 3
        play(player, 7, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == EOBJECT0 and not hasFlag(player, 1) then
        step = 4
        play(player, 5, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == EOBJECT3 and not hasFlag(player, 4) then
        step = 5
        play(player, 12, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == EOBJECT2 and not hasFlag(player, 3) then
        step = 6
        play(player, 10, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR1 then
        step = 7
        play(player, 14, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == EOBJECT4 then
        step = 8
        play(player, 16, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 9
        play(player, 19, SET_BASE | HIDE_HOTBAR)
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
        play(player, 1, HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 3, HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 3 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 0, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 7 then
        after_bar = { scene = 8, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 3 and scene == 8 then
        found(player, 2, 1)
    elseif step == 4 and scene == 5 then
        after_bar = { scene = 6, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 4 and scene == 6 then
        found(player, 1, 1)
    elseif step == 5 and scene == 12 then
        after_bar = { scene = 13, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 5 and scene == 13 then
        found(player, 4, 2)
    elseif step == 6 and scene == 10 then
        after_bar = { scene = 11, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 6 and scene == 11 then
        found(player, 3, 2)
    elseif step == 7 and scene == 14 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 15, HIDE_HOTBAR)
        return
    elseif step == 7 and scene == 15 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 3, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 8 and scene == 16 then
        after_bar = { scene = 17, flags = SET_BASE | HIDE_HOTBAR | INVINCIBLE }
        player:event_action(EVENT_ACTION_WAITING3_LONG)
        return
    elseif step == 8 and scene == 17 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 9 and scene == 19 then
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

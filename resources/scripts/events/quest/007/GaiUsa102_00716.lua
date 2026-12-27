-- Quest: Roof Riders
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture c55dbc93 (2026-12-26) (fixture tools/questkit/fixtures/716.json):
-- Sequence 0:
--   ACTOR0 (Blaisette): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT2 (young leaf): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 01 00 00 00 20, notices [[0, [1, 4, 32403]]]
--   EOBJECT3 (young leaf): scene 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 02 02 00 00 00 30, notices [[0, [2, 4, 32403]]]
--   EOBJECT0 (small cane): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 03 12 00 00 00 b0, notices [[0, [3, 4, 32403]]]
--   EOBJECT1 (young leaf): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, vars 00 13 00 00 00 00, notices [[0, [4, 4, 32403]]]
-- Sequence 2:
--   ACTOR0 (Blaisette): scene 10 (HIDE_HOTBAR, answered), 11 (HIDE_HOTBAR) -> sequence 255, vars 00 10 00 00 00 00, notices [[1, [32404]]]
-- Sequence 255:
--   ACTOR1 (Dellexia): scene 12 (HIDE_HOTBAR, answered), 13 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: four to search in any order, a BitFlag8 for each (IsAcceptEvent: 1
-- to 4), counted in UI8AL. The first gives ITEM0, kept in UI8BH, the others ITEM1, in UI8BL (one and three on
-- retail.)
SEARCHES = {
    [EOBJECT0] = { scene = 2, flag = 1, item0 = true },
    [EOBJECT1] = { scene = 4, flag = 2, item0 = false },
    [EOBJECT2] = { scene = 6, flag = 3, item0 = false },
    [EOBJECT3] = { scene = 8, flag = 4, item0 = false },
}
TOTAL = 4
-- The key items' icons the notices carried on retail.
FOUND_ICON = 32403
ITEM2_ICON = 32404

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- The scene after a progress bar.
after_bar = nil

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

-- Every variable as the next sequence starts with it: none but UI8B, the key items carried on.
function nextSequence(player, sequence, items)
    for byte = 0, 5 do
        player:set_quest_var(EVENT_ID, byte, byte == 1 and items or 0)
    end
    player:quest_sequence(EVENT_ID, sequence)
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    local search = SEARCHES[BASE_ID]

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, 0, HIDE_HOTBAR)
    elseif sequence == 1 and search ~= nil and not hasFlag(player, search.flag) then
        play(player, search.scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
    elseif sequence == 2 and BASE_ID == ACTOR0 then
        play(player, 10, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        play(player, 12, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onEventActionCast(player)
    if after_bar ~= nil then
        local scene = after_bar
        after_bar = nil
        play(player, scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function found(player, search)
    local count = getVar(player, 0, false) + 1
    player:event_notice(EVENT_ID, 0, { count, TOTAL, FOUND_ICON })
    setVar(player, 1, search.item0, getVar(player, 1, search.item0) + 1)
    if count >= TOTAL then
        nextSequence(player, 2, player:get_quest_var(EVENT_ID, 1))
        return
    end
    setVar(player, 0, false, count)
    setFlag(player, search.flag)
end

-- The reward's scene: a window that was closed leaves the quest open.
function reward(player, results)
    if results[1] == 1 then
        player:npc_trade_taken()
        player:finish_event()
        player:finish_quest(EVENT_ID, results[2] or 0)
        return
    end
    if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
        player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
    end
    player:finish_event()
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil
    local search = SEARCHES[BASE_ID]

    if scene == 0 then
        if results[1] == 1 then
            play(player, 1, HIDE_HOTBAR)
            return
        end
    elseif scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif search ~= nil and scene == search.scene then
        after_bar = scene + 1
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif search ~= nil and scene == search.scene + 1 then
        found(player, search)
    elseif scene == 10 then
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 11, HIDE_HOTBAR)
            return
        end
    elseif scene == 11 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, { ITEM2_ICON })
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8BH: ITEM2
        player:quest_sequence(EVENT_ID, 255)
    elseif scene == 12 then
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 13, HIDE_HOTBAR)
            return
        end
    elseif scene == 13 then
        reward(player, results)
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

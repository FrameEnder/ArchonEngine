-- Quest: Potsherds for Posterity
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/731.json):
-- Sequence 0:
--   ACTOR0 (Rolandaix): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT3 (muddy potsherd): scene 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 10 00 10 00 01 10, notices [[0, [1, 8, 22603]]]
--   EOBJECT1 (muddy potsherd): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 20 10 10 00 02 50, notices [[0, [2, 8, 22603]]]
--   EOBJECT2 (muddy potsherd): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 30 11 10 00 03 70, notices [[0, [3, 8, 22603]]]
--   EOBJECT4 (muddy potsherd): scene 10 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 40 11 11 00 04 78, notices [[0, [4, 8, 22603]]]
--   EOBJECT5 (muddy potsherd): scene 12 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 13 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 50 11 11 10 05 7c, notices [[0, [5, 8, 22603]]]
--   EOBJECT0 (muddy potsherd): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 61 11 11 10 06 fc, notices [[0, [6, 8, 22603]]]
--   EOBJECT6 (muddy potsherd): scene 14 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 15 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 71 11 11 11 07 fe, notices [[0, [7, 8, 22603]]]
--   EOBJECT7 (muddy potsherd): scene 16 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 17 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, vars 00 80 00 00 00 00, notices [[0, [8, 8, 22603]]]
-- Sequence 255:
--   ACTOR0 (Rolandaix): scene 18 (HIDE_HOTBAR, answered), 19 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: eight to search in any order, each with its own count (`byte`,
-- `high`) and BitFlag8 (IsAcceptEvent: 1 to 8); UI8AH is the to-do list's count and UI8EL how many of ITEM0 are
-- held, which UI8BH is in the last sequence (GetEventItems.)
SEARCHES = {
    [EOBJECT0] = { scene = 2, flag = 1, byte = 0, high = false },
    [EOBJECT1] = { scene = 4, flag = 2, byte = 1, high = true },
    [EOBJECT2] = { scene = 6, flag = 3, byte = 1, high = false },
    [EOBJECT3] = { scene = 8, flag = 4, byte = 2, high = true },
    [EOBJECT4] = { scene = 10, flag = 5, byte = 2, high = false },
    [EOBJECT5] = { scene = 12, flag = 6, byte = 3, high = true },
    [EOBJECT6] = { scene = 14, flag = 7, byte = 3, high = false },
    [EOBJECT7] = { scene = 16, flag = 8, byte = 4, high = true },
}
TOTAL = 8
-- The key item's icon the notices carried on retail.
ITEM0_ICON = 22603

-- By hand (2026-12-26), from the client's script: eight to search in any order, each with its own count (`byte`,
-- `high`) and BitFlag8 (IsAcceptEvent: 1 to 8); UI8AH is the to-do list's count and UI8EL how many of ITEM0 are
-- held, which UI8BH is in the last sequence (GetEventItems.)
SEARCHES = {
    [EOBJECT0] = { scene = 2, flag = 1, byte = 0, high = false },
    [EOBJECT1] = { scene = 4, flag = 2, byte = 1, high = true },
    [EOBJECT2] = { scene = 6, flag = 3, byte = 1, high = false },
    [EOBJECT3] = { scene = 8, flag = 4, byte = 2, high = true },
    [EOBJECT4] = { scene = 10, flag = 5, byte = 2, high = false },
    [EOBJECT5] = { scene = 12, flag = 6, byte = 3, high = true },
    [EOBJECT6] = { scene = 14, flag = 7, byte = 3, high = false },
    [EOBJECT7] = { scene = 16, flag = 8, byte = 4, high = true },
}
TOTAL = 8
-- The key item's icon the notices carried on retail.
ITEM0_ICON = 22603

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
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, 18, HIDE_HOTBAR)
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
    local count = getVar(player, 0, true) + 1
    player:event_notice(EVENT_ID, 0, { count, TOTAL, ITEM0_ICON })
    if count >= TOTAL then
        nextSequence(player, 255, TOTAL << 4)
        return
    end
    setVar(player, search.byte, search.high, 1)
    setFlag(player, search.flag)
    setVar(player, 4, false, count)
    setVar(player, 0, true, count)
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
    elseif scene == 18 then
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 19, HIDE_HOTBAR)
            return
        end
    elseif scene == 19 then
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

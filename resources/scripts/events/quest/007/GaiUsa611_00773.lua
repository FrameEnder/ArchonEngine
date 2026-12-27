-- Quest: Masher for a Day
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/773.json):
-- Sequence 0:
--   ACTOR0 (Erimmont): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT2 (dragon pepper): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_UPPER_MIDDLE), 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 10 01 00 10 00 20, notices [[2, [25011]]]
--   EOBJECT1 (Shroud pepper): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_UPPER_MIDDLE), 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 20 11 01 10 00 60, notices [[1, [25007]]]
--   EOBJECT0 (perilla leaf): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_UPPER_MIDDLE), 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, vars 00 11 10 00 00 00, notices [[0, [25201]]]
-- Sequence 2:
--   EOBJECT3 (Mun-Tuy gyle-fat): scene 8 (HIDE_HOTBAR, answered), 9 (HIDE_HOTBAR) -> sequence 3, vars 00 00 00 00 00 00, notices [[3, []]]
-- Sequence 3:
--   ACTOR1 (Geoffrey): scene 10 (HIDE_HOTBAR) -> sequence 255, vars 00 10 00 00 00 00, notices [[4, [25054]]]
-- Sequence 255:
--   ACTOR2 (Aedoc): scene 11 (HIDE_HOTBAR, answered), 12 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: three to pick in any order, each with its own count (`byte`,
-- `high`), BitFlag8 (IsAcceptEvent: 1 to 3), notice and key item, held in `held` (GetEventItems); UI8AH counts them.
SEARCHES = {
    [EOBJECT0] = { scene = 2, flag = 1, notice = 0, icon = 25201, byte = 0, high = false, held = { 2, true } },
    [EOBJECT1] = { scene = 4, flag = 2, notice = 1, icon = 25007, byte = 1, high = true, held = { 2, false } },
    [EOBJECT2] = { scene = 6, flag = 3, notice = 2, icon = 25011, byte = 1, high = false, held = { 3, true } },
}
TOTAL = 3
-- ITEM3's icon the notice carried on retail, as the ones above.
ITEM3_ICON = 25054

-- By hand (2026-12-26), from the client's script: three to pick in any order, each with its own count (`byte`,
-- `high`), BitFlag8 (IsAcceptEvent: 1 to 3), notice and key item, held in `held` (GetEventItems); UI8AH counts them.
SEARCHES = {
    [EOBJECT0] = { scene = 2, flag = 1, notice = 0, icon = 25201, byte = 0, high = false, held = { 2, true } },
    [EOBJECT1] = { scene = 4, flag = 2, notice = 1, icon = 25007, byte = 1, high = true, held = { 2, false } },
    [EOBJECT2] = { scene = 6, flag = 3, notice = 2, icon = 25011, byte = 1, high = false, held = { 3, true } },
}
TOTAL = 3
-- ITEM3's icon the notice carried on retail, as the ones above.
ITEM3_ICON = 25054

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

-- Every variable as the next sequence starts with it: none but UI8B and UI8C, the key items carried on.
function nextSequence(player, sequence, items, more)
    for byte = 0, 5 do
        player:set_quest_var(EVENT_ID, byte, byte == 1 and items or byte == 2 and more or 0)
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
    elseif sequence == 2 and BASE_ID == EOBJECT3 then
        play(player, 8, HIDE_HOTBAR)
    elseif sequence == 3 and BASE_ID == ACTOR1 then
        play(player, 10, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR2 then
        play(player, 11, HIDE_HOTBAR)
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
    player:event_notice(EVENT_ID, search.notice, { search.icon })
    if count >= TOTAL then
        nextSequence(player, 2, 0x11, 0x10) -- UI8BH, UI8BL and UI8CH: one of each
        return
    end
    setVar(player, search.byte, search.high, 1)
    setFlag(player, search.flag)
    setVar(player, search.held[1], search.held[2], 1)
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
        player:event_action(EVENT_ACTION_PROCESS_UPPER_MIDDLE)
        return
    elseif search ~= nil and scene == search.scene + 1 then
        found(player, search)
    elseif scene == 8 then
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 9, HIDE_HOTBAR)
            return
        end
    elseif scene == 9 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 3, {})
        nextSequence(player, 3, 0, 0)
    elseif scene == 10 then
        player:event_notice(EVENT_ID, 4, { ITEM3_ICON })
        nextSequence(player, 255, 0x10, 0) -- UI8BH: ITEM3
    elseif scene == 11 then
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 12, HIDE_HOTBAR)
            return
        end
    elseif scene == 12 then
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

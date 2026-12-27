-- Quest: Some Seedy Business
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture c55dbc93 (2026-12-26) (fixture tools/questkit/fixtures/970.json):
-- Sequence 0:
--   ACTOR0 (Jeulerand): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 10 00 00 00 00
-- Sequence 1:
--   ACTOR1 (Dellexia): scene 2 (HIDE_HOTBAR, answered), 3 (HIDE_HOTBAR) -> sequence 2, vars 00 00 00 00 00 00, notices [[0, []]]
-- Sequence 2:
--   EOBJECT1 (sylvan lily seed): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 10 10 10 00 00 40, notices [[1, [1, 3, 25919]]]
--   EOBJECT2 (sylvan lily seed): scene 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_GATHER_SHORT), 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 20 11 20 00 00 60, notices [[1, [2, 3, 25919]]]
--   EOBJECT0 (sylvan lily seed): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_GATHER_SHORT), 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, vars 00 30 00 00 00 00, notices [[1, [3, 3, 25919]]]
-- Sequence 255:
--   ACTOR2 (Kain): scene 10 (HIDE_HOTBAR, answered), 11 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: three to search in any order, each with its own count (`byte`,
-- `high`), BitFlag8 (IsAcceptEvent: 1 to 3), bar and the enemy it brings out; UI8AH is the to-do list's count and
-- UI8CH how many of ITEM1 are held, which UI8BH is in the last sequence (GetEventItems.) Each counts as it's found:
-- the enemies needn't be fought. EOBJECT0 was the last on retail, so its count was never sent: UI8AL, the one left,
-- as 713's and 723's.
SEARCHES = {
    [EOBJECT0] = { scene = 4, flag = 1, byte = 0, high = false, bar = EVENT_ACTION_GATHER_SHORT, enemy = ENEMY0 },
    [EOBJECT1] = { scene = 6, flag = 2, byte = 1, high = true, bar = EVENT_ACTION_SEARCH, enemy = ENEMY1 },
    [EOBJECT2] = { scene = 8, flag = 3, byte = 1, high = false, bar = EVENT_ACTION_GATHER_SHORT, enemy = ENEMY2 },
}
TOTAL = 3
-- The key item's icon the notices carried on retail.
ITEM1_ICON = 25919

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
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        play(player, 2, HIDE_HOTBAR)
    elseif sequence == 2 and search ~= nil and not hasFlag(player, search.flag) then
        play(player, search.scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR2 then
        play(player, 10, HIDE_HOTBAR)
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
    player:spawn_quest_bnpc(search.enemy)
    player:event_notice(EVENT_ID, 1, { count, TOTAL, ITEM1_ICON })
    if count >= TOTAL then
        nextSequence(player, 255, TOTAL << 4)
        return
    end
    setVar(player, search.byte, search.high, 1)
    setFlag(player, search.flag)
    setVar(player, 2, true, count)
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
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8BH: ITEM0
        player:quest_sequence(EVENT_ID, 1)
    elseif scene == 2 then
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 3, HIDE_HOTBAR)
            return
        end
    elseif scene == 3 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 0, {})
        nextSequence(player, 2, 0)
    elseif search ~= nil and scene == search.scene then
        after_bar = scene + 1
        player:event_action(search.bar)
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

-- Quest: Harder than Rock
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 01779132 (2026-12-09) (fixture tools/questkit/fixtures/554.json):
-- Sequence 0:
--   ACTOR0 (Hamon): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT4 (faded gil coins): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 10 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 10 00 01 10 00 08, notices [[0, [1, 5, 25917]]]
--   EOBJECT2 (faded gil coins): scene 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 20 01 01 20 00 28, notices [[0, [2, 5, 25917]]]
--   EOBJECT3 (faded gil coins): scene 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 30 01 11 30 00 38, notices [[0, [3, 5, 25917]]]
--   EOBJECT0 (faded gil coins): scene 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 41 01 11 40 00 b8, notices [[0, [4, 5, 25917]]]
--   EOBJECT1 (faded gil coins): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, vars 00 50 00 00 00 00, notices [[0, [5, 5, 25917]]]
-- Sequence 2:
--   ACTOR0 (Hamon): scene 11 (HIDE_HOTBAR, a yield), 12 (HIDE_HOTBAR) -> sequence 3, vars 00 00 00 00 00 00, notices [[1, []]]
-- Sequence 3:
--   action ACTION0 on EOBJECT5 (trial stone): scene 14 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 131, vars 11 00 00 00 00 80, notices [[2, [1, 4]]]
--   action ACTION0 on EOBJECT6 (trial stone): scene 16 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 131, vars 21 10 00 00 00 c0, notices [[2, [2, 4]]]
--   action ACTION0 on EOBJECT7 (trial stone): scene 18 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 131, vars 31 11 00 00 00 e0, notices [[2, [3, 4]]]
--   action ACTION0 on EOBJECT8 (trial stone): scene 20 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 131 -> sequence 255, vars 00 00 00 00 00 00, notices [[2, [4, 4]]]
-- Sequence 255:
--   ACTOR0 (Hamon): scene 21 (SET_BASE | HIDE_HOTBAR), 22 (HIDE_HOTBAR, a yield) -> completed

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

-- Sequence 1, in any order (the client's IsAcceptEvent): each pile of faded gil coins' scene, the bar and the scene
-- after it; the pile's nibble and flag (BitFlag8 1-5) mark it searched, UI8AH counts the piles (todo 0) and UI8DH
-- the coins held (the client's GetEventItems); the last leaves UI8BH at 5, the coins for sequence 2 (retail's vars.)
-- The notice's third number is retail's (Bob's capture 01779132).
COINS = {
    { eobject = "EOBJECT0", scene = 1, byte = 0, high = false }, -- UI8AL
    { eobject = "EOBJECT1", scene = 3, byte = 1, high = true }, -- UI8BH
    { eobject = "EOBJECT2", scene = 5, byte = 1, high = false }, -- UI8BL
    { eobject = "EOBJECT3", scene = 7, byte = 2, high = true }, -- UI8CH
    { eobject = "EOBJECT4", scene = 9, byte = 2, high = false }, -- UI8CL
}
COINS_NOTICE = 25917

-- Sequence 3, in any order: ACTION0 on each trial stone, the scene that sends its enemy, and the kill in the stone's
-- nibble and flag (BitFlag8 1-4); UI8AH counts them (todo 2.)
STONES = {
    { eobject = "EOBJECT5", scene = 14, enemy = "ENEMY0", byte = 0, high = false }, -- UI8AL
    { eobject = "EOBJECT6", scene = 16, enemy = "ENEMY1", byte = 1, high = true }, -- UI8BH
    { eobject = "EOBJECT7", scene = 18, enemy = "ENEMY2", byte = 1, high = false }, -- UI8BL
    { eobject = "EOBJECT8", scene = 20, enemy = "ENEMY3", byte = 2, high = true }, -- UI8CH
}

-- The coins or stone this event is at (an index into COINS or STONES.)
spot = nil

function clearVars(player)
    for byte = 0, 5 do
        player:set_quest_var(EVENT_ID, byte, 0)
    end
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 then
        for n, coins in ipairs(COINS) do
            if BASE_ID == _G[coins.eobject] and not hasFlag(player, n) then
                step = 2
                spot = n
                play(player, coins.scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
                return
            end
        end
    elseif sequence == 2 and BASE_ID == ACTOR0 then
        step = 7
        play(player, 11, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 16
        play(player, 21, SET_BASE | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onActionResult(action_id, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 3 and action_id == ACTION0 then
        for n, stone in ipairs(STONES) do
            if BASE_ID == _G[stone.eobject] and not hasFlag(player, n) then
                step = 8
                spot = n
                play(player, stone.scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
                return
            end
        end
    end
    player:finish_event()
end

function onBNpcKill(base_id, layout_id, player)
    if player:get_quest_sequence(EVENT_ID) ~= 3 then
        return
    end
    for n, stone in ipairs(STONES) do
        if layout_id == _G[stone.enemy] and not hasFlag(player, n) then
            local done = getVar(player, 0, true) + 1
            player:event_notice(EVENT_ID, 2, { done, #STONES })
            if done == #STONES then
                clearVars(player)
                player:quest_sequence(EVENT_ID, 255)
                return
            end
            setVar(player, 0, true, done)
            setVar(player, stone.byte, stone.high, 1)
            setFlag(player, n)
            return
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
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and spot ~= nil and scene == COINS[spot].scene then
        after_bar = { scene = COINS[spot].scene + 1, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 2 and spot ~= nil and scene == COINS[spot].scene + 1 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 0, { count, #COINS, COINS_NOTICE })
        if count == #COINS then
            clearVars(player)
            setVar(player, 1, true, count) -- UI8BH: the coins, for sequence 2
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, true, count)
            setVar(player, 3, true, count) -- UI8DH: the coins
            setVar(player, COINS[spot].byte, COINS[spot].high, 1)
            setFlag(player, spot)
        end
    elseif step == 7 and scene == 11 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 12, HIDE_HOTBAR)
        return
    elseif step == 7 and scene == 12 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 8 and spot ~= nil and scene == STONES[spot].scene then
        player:spawn_quest_bnpc(_G[STONES[spot].enemy])
    elseif step == 16 and scene == 21 then
        play(player, 22, HIDE_HOTBAR)
        return
    elseif step == 16 and scene == 22 then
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

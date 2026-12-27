-- Quest: An Apple a Day
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/768.json):
-- Sequence 0:
--   ACTOR0 (Deidra): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Fawkes): scene 2 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   EOBJECT4 (sprite apple): scene 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_UPPER_MIDDLE), 12 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 10 01 00 01 00 08, notices [[1, [1, 6, 25308]]]
--   EOBJECT0 (sprite apple): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_UPPER_MIDDLE), 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 21 01 00 02 00 88, notices [[1, [2, 6, 25308]]]
--   EOBJECT1 (sprite apple): scene 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_UPPER_MIDDLE), 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 9, vars 31 01 10 03 00 c8, notices [[1, [3, 6, 25308]]]
--   EOBJECT2 (sprite apple): scene 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_UPPER_MIDDLE), 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 41 11 10 04 00 e8, notices [[1, [4, 6, 25308]]]
--   EOBJECT3 (sprite apple): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_UPPER_MIDDLE), 10 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 9, vars 51 11 11 05 00 f8, notices [[1, [5, 6, 25308]]]
--   EOBJECT5 (sprite apple): scene 13 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_UPPER_MIDDLE), 14 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 9 -> sequence 255, vars 00 60 00 00 00 00, notices [[1, [6, 6, 25308]]]
-- Sequence 255:
--   ACTOR1 (Fawkes): scene 15 (HIDE_HOTBAR, answered), 16 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: six to pick in any order, a BitFlag8 for each (IsAcceptEvent: 1 to
-- 6). Three give theirs at once, the other three bring out an enemy first and give theirs with its fall; each has a
-- count of its own (`byte`, `high`). UI8AH is the to-do list's count and UI8DL how many of ITEM0 are held, which
-- UI8BH is in the last sequence (GetEventItems.) One picked again brings its enemy out again if it's gone.
SEARCHES = {
    [EOBJECT0] = { scene = 3, flag = 1, byte = 0, high = false },
    [EOBJECT1] = { scene = 5, flag = 2, enemy = ENEMY0 },
    [EOBJECT2] = { scene = 7, flag = 3, byte = 1, high = true },
    [EOBJECT3] = { scene = 9, flag = 4, enemy = ENEMY1 },
    [EOBJECT4] = { scene = 11, flag = 5, byte = 1, high = false },
    [EOBJECT5] = { scene = 13, flag = 6, enemy = ENEMY2 },
}
KILLS = {
    [ENEMY0] = { flag = 2, byte = 2, high = true },
    [ENEMY1] = { flag = 4, byte = 2, high = false },
    [ENEMY2] = { flag = 6, byte = 3, high = true },
}
TOTAL = 6
-- The key item's icon the notices carried on retail.
ITEM0_ICON = 25308

-- By hand (2026-12-26), from the client's script: six to pick in any order, a BitFlag8 for each (IsAcceptEvent: 1 to
-- 6). Three give theirs at once, the other three bring out an enemy first and give theirs with its fall; each has a
-- count of its own (`byte`, `high`). UI8AH is the to-do list's count and UI8DL how many of ITEM0 are held, which
-- UI8BH is in the last sequence (GetEventItems.) One picked again brings its enemy out again if it's gone.
SEARCHES = {
    [EOBJECT0] = { scene = 3, flag = 1, byte = 0, high = false },
    [EOBJECT1] = { scene = 5, flag = 2, enemy = ENEMY0 },
    [EOBJECT2] = { scene = 7, flag = 3, byte = 1, high = true },
    [EOBJECT3] = { scene = 9, flag = 4, enemy = ENEMY1 },
    [EOBJECT4] = { scene = 11, flag = 5, byte = 1, high = false },
    [EOBJECT5] = { scene = 13, flag = 6, enemy = ENEMY2 },
}
KILLS = {
    [ENEMY0] = { flag = 2, byte = 2, high = true },
    [ENEMY1] = { flag = 4, byte = 2, high = false },
    [ENEMY2] = { flag = 6, byte = 3, high = true },
}
TOTAL = 6
-- The key item's icon the notices carried on retail.
ITEM0_ICON = 25308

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
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        play(player, 15, HIDE_HOTBAR)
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

function found(player, from)
    local count = getVar(player, 0, true) + 1
    player:event_notice(EVENT_ID, 1, { count, TOTAL, ITEM0_ICON })
    if count >= TOTAL then
        nextSequence(player, 255, TOTAL << 4)
        return
    end
    setVar(player, from.byte, from.high, 1)
    setFlag(player, from.flag)
    setVar(player, 3, false, count)
    setVar(player, 0, true, count)
end

function onBNpcKill(base_id, layout_id, player)
    local kill = KILLS[layout_id]
    if player:get_quest_sequence(EVENT_ID) == 2 and kill ~= nil and not hasFlag(player, kill.flag) then
        found(player, kill)
    end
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
    elseif scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif search ~= nil and scene == search.scene then
        after_bar = scene + 1
        player:event_action(EVENT_ACTION_PROCESS_UPPER_MIDDLE)
        return
    elseif search ~= nil and scene == search.scene + 1 then
        if search.enemy ~= nil then
            player:spawn_quest_bnpc(search.enemy)
        else
            found(player, search)
        end
    elseif scene == 15 then
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 16, HIDE_HOTBAR)
            return
        end
    elseif scene == 16 then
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

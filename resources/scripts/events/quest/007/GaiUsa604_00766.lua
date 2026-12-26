-- Quest: Savage Snares
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/766.json):
-- Sequence 0:
--   ACTOR0 (Balan): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT2 (iron leg trap): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 79, vars 10 01 00 00 00 20, notices [[0, [1, 3]]]
--   EOBJECT0 (iron leg trap): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 81, vars 21 01 00 00 00 a0, notices [[0, [2, 3]]]
--   EOBJECT1 (iron leg trap): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 311 -> sequence 255, vars 00 00 00 00 00 00, notices [[0, [3, 3]]]
-- Sequence 255:
--   ACTOR0 (Balan): scene 8 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: three traps to search in any order, each bringing out its enemy;
-- the kill is what counts, in the enemy's own count (`byte`, `high`) with its trap's BitFlag8 (IsAcceptEvent: 1 to
-- 3), and UI8AH is the to-do list's count. A trap searched again brings its enemy out again if it's gone.
SEARCHES = {
    [EOBJECT0] = { scene = 2, flag = 1, enemy = ENEMY0 },
    [EOBJECT1] = { scene = 4, flag = 2, enemy = ENEMY1 },
    [EOBJECT2] = { scene = 6, flag = 3, enemy = ENEMY2 },
}
KILLS = {
    [ENEMY0] = { flag = 1, byte = 0, high = false },
    [ENEMY1] = { flag = 2, byte = 1, high = true },
    [ENEMY2] = { flag = 3, byte = 1, high = false },
}
TOTAL = 3

-- By hand (2026-12-26), from the client's script: three traps to search in any order, each bringing out its enemy;
-- the kill is what counts, in the enemy's own count (`byte`, `high`) with its trap's BitFlag8 (IsAcceptEvent: 1 to
-- 3), and UI8AH is the to-do list's count. A trap searched again brings its enemy out again if it's gone.
SEARCHES = {
    [EOBJECT0] = { scene = 2, flag = 1, enemy = ENEMY0 },
    [EOBJECT1] = { scene = 4, flag = 2, enemy = ENEMY1 },
    [EOBJECT2] = { scene = 6, flag = 3, enemy = ENEMY2 },
}
KILLS = {
    [ENEMY0] = { flag = 1, byte = 0, high = false },
    [ENEMY1] = { flag = 2, byte = 1, high = true },
    [ENEMY2] = { flag = 3, byte = 1, high = false },
}
TOTAL = 3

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
        play(player, 8, HIDE_HOTBAR)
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

function onBNpcKill(base_id, layout_id, player)
    local kill = KILLS[layout_id]
    if player:get_quest_sequence(EVENT_ID) ~= 1 or kill == nil or hasFlag(player, kill.flag) then
        return
    end

    local count = getVar(player, 0, true) + 1
    player:event_notice(EVENT_ID, 0, { count, TOTAL })
    if count >= TOTAL then
        nextSequence(player, 255, 0)
        return
    end
    setVar(player, kill.byte, kill.high, 1)
    setFlag(player, kill.flag)
    setVar(player, 0, true, count)
end

-- The reward's scene: a window that was closed leaves the quest open.
function reward(player, results)
    if results[1] == 1 then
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
        player:spawn_quest_bnpc(search.enemy)
    elseif scene == 8 then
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

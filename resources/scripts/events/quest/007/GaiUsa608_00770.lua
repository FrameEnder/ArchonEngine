-- Quest: Wretched Hive of Villainy
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/770.json):
-- Sequence 0:
--   ACTOR0 (Faucertaux): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   defeating ENEMY1, vars 10 10 00 00 00 00, notices [[1, []]]
--   defeating ENEMY2, vars 20 11 00 00 00 00, notices [[2, []]]
--   defeating ENEMY0 -> sequence 255, vars 00 00 00 00 00 00, notices [[0, []]]
-- Sequence 255:
--   ACTOR0 (Faucertaux): scene 2 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: one of each of three kinds to defeat, in any order, each with its
-- own count (`byte`, `high`) and notice; UI8AH counts the kinds done. The Quest sheet names each kind (BNpcName 52,
-- 83 and 172), so the server only tells of those (`quest_counts_kill_of`.)
KILLS = {
    [ENEMY0] = { notice = 0, byte = 0, high = false },
    [ENEMY1] = { notice = 1, byte = 1, high = true },
    [ENEMY2] = { notice = 2, byte = 1, high = false },
}
TOTAL = 3

-- By hand (2026-12-26), from the client's script: one of each of three kinds to defeat, in any order, each with its
-- own count (`byte`, `high`) and notice; UI8AH counts the kinds done. The Quest sheet names each kind (BNpcName 52,
-- 83 and 172), so the server only tells of those (`quest_counts_kill_of`.)
KILLS = {
    [ENEMY0] = { notice = 0, byte = 0, high = false },
    [ENEMY1] = { notice = 1, byte = 1, high = true },
    [ENEMY2] = { notice = 2, byte = 1, high = false },
}
TOTAL = 3

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil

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

-- Every variable as the next sequence starts with it: none but UI8B, the key items carried on.
function nextSequence(player, sequence, items)
    for byte = 0, 5 do
        player:set_quest_var(EVENT_ID, byte, byte == 1 and items or 0)
    end
    player:quest_sequence(EVENT_ID, sequence)
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, 0, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, 2, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onBNpcKill(base_id, layout_id, player)
    local kill = KILLS[base_id]
    if player:get_quest_sequence(EVENT_ID) ~= 1 or kill == nil or getVar(player, kill.byte, kill.high) >= 1 then
        return
    end

    local count = getVar(player, 0, true) + 1
    player:event_notice(EVENT_ID, kill.notice, {})
    if count >= TOTAL then
        nextSequence(player, 255, 0)
        return
    end
    setVar(player, kill.byte, kill.high, 1)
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

    if scene == 0 then
        if results[1] == 1 then
            play(player, 1, HIDE_HOTBAR)
            return
        end
    elseif scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif scene == 2 then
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

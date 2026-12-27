-- Quest: The Trees Have Eyes
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/728.json):
-- Sequence 0:
--   ACTOR0 (Ianna): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   defeating ENEMY0, vars 00 01 00 00 00 00, notices [[0, [1, 4, 25919]]]
--   defeating ENEMY0, vars 00 02 00 00 00 00, notices [[0, [2, 4, 25919]]]
--   defeating ENEMY0, vars 00 03 00 00 00 00, notices [[0, [3, 4, 25919]]]
--   defeating ENEMY0, vars 10 04 00 00 00 00, notices [[0, [4, 4, 25919]]]
--   defeating ENEMY1, vars 10 04 10 00 00 00, notices [[1, [1, 2, 22627]]]
--   defeating ENEMY1 -> sequence 2, vars 00 42 00 00 00 00, notices [[1, [2, 2, 22627]]]
-- Sequence 2:
--   EOBJECT0 (withered treant): scene 2 (HIDE_HOTBAR, answered), 3 (HIDE_HOTBAR) -> sequence 3, vars 00 20 00 00 00 00, notices [[2, []]]
-- Sequence 3:
--   EOBJECT0 (withered treant): scene 4 (HIDE_HOTBAR, answered), 5 (HIDE_HOTBAR) -> sequence 4, vars 00 00 00 00 00 00, notices [[3, []]]
-- Sequence 4:
--   emote 19 on EOBJECT0 (withered treant): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, notices [[4, []]]
-- Sequence 255:
--   ACTOR0 (Ianna): scene 14 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: two kinds to defeat in either order, each with its own count
-- (`byte`, `high`), notice and key item; UI8AH counts the kinds done. In the next sequence UI8BH and UI8BL are how
-- many of ITEM0 and ITEM1 are held (GetEventItems.) The Quest sheet names both (BNpcName 3 and 23), so the server
-- only tells of those (`quest_counts_kill_of`.) EOBJECT1 and EOBJECT2 can't be targeted (IsTargetingPossible); their
-- scenes, a talk to EOBJECT0 in sequence 4 (8) and another emote (10) are all empty.
KILLS = {
    [ENEMY0] = { notice = 0, icon = 25919, byte = 1, high = false, total = 4 },
    [ENEMY1] = { notice = 1, icon = 22627, byte = 2, high = true, total = 2 },
}
KINDS = 2
EMOTE = 19

-- By hand (2026-12-26), from the client's script: two kinds to defeat in either order, each with its own count
-- (`byte`, `high`), notice and key item; UI8AH counts the kinds done. In the next sequence UI8BH and UI8BL are how
-- many of ITEM0 and ITEM1 are held (GetEventItems.) The Quest sheet names both (BNpcName 3 and 23), so the server
-- only tells of those (`quest_counts_kill_of`.) EOBJECT1 and EOBJECT2 can't be targeted (IsTargetingPossible); their
-- scenes, a talk to EOBJECT0 in sequence 4 (8) and another emote (10) are all empty.
KILLS = {
    [ENEMY0] = { notice = 0, icon = 25919, byte = 1, high = false, total = 4 },
    [ENEMY1] = { notice = 1, icon = 22627, byte = 2, high = true, total = 2 },
}
KINDS = 2
EMOTE = 19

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
    elseif sequence == 2 and BASE_ID == EOBJECT0 then
        play(player, 2, HIDE_HOTBAR)
    elseif sequence == 3 and BASE_ID == EOBJECT0 then
        play(player, 4, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, 14, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onEmote(emote, target, player)
    if player:get_quest_sequence(EVENT_ID) == 4 and emote == EMOTE and BASE_ID == EOBJECT0 then
        play(player, 9, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onBNpcKill(base_id, layout_id, player)
    local kill = KILLS[base_id]
    if player:get_quest_sequence(EVENT_ID) ~= 1 or kill == nil then
        return
    end
    local count = getVar(player, kill.byte, kill.high) + 1
    if count > kill.total then
        return
    end

    player:event_notice(EVENT_ID, kill.notice, { count, kill.total, kill.icon })
    if count == kill.total then
        local done = getVar(player, 0, true) + 1
        if done >= KINDS then
            nextSequence(player, 2, 0x42) -- UI8BH and UI8BL: four of ITEM0, two of ITEM1
            return
        end
        setVar(player, 0, true, done)
    end
    setVar(player, kill.byte, kill.high, count)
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
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 3, HIDE_HOTBAR)
            return
        end
    elseif scene == 3 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 2, {})
        nextSequence(player, 3, 0x20) -- UI8BH: ITEM1
    elseif scene == 4 then
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 5, HIDE_HOTBAR)
            return
        end
    elseif scene == 5 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 3, {})
        nextSequence(player, 4, 0)
    elseif scene == 9 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif scene == 14 then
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

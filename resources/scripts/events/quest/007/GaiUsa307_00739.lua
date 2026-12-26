-- Quest: Enemy Mine
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/739.json):
-- Sequence 0:
--   ACTOR0 (Auphiliot): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Coeurlclaw poacher): scene 2 (HIDE_HOTBAR), vars 11 00 00 00 00 80, notices [[0, []]]
--   ACTOR2 (Redbelly flyer): scene 3 (HIDE_HOTBAR) -> sequence 255, vars 00 00 00 00 00 00, notices [[1, []]]
-- Sequence 255:
--   ACTOR0 (Auphiliot): scene 4 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: two to talk to in either order, each with its own count (`byte`,
-- `high`), notice and BitFlag8 (IsAcceptEvent: 1 and 2); UI8AH counts them.
TALKS = {
    [ACTOR1] = { scene = 2, flag = 1, notice = 0, byte = 0, high = false },
    [ACTOR2] = { scene = 3, flag = 2, notice = 1, byte = 1, high = true },
}
TOTAL = 2

-- By hand (2026-12-26), from the client's script: two to talk to in either order, each with its own count (`byte`,
-- `high`), notice and BitFlag8 (IsAcceptEvent: 1 and 2); UI8AH counts them.
TALKS = {
    [ACTOR1] = { scene = 2, flag = 1, notice = 0, byte = 0, high = false },
    [ACTOR2] = { scene = 3, flag = 2, notice = 1, byte = 1, high = true },
}
TOTAL = 2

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
    local asked = TALKS[BASE_ID]

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, 0, HIDE_HOTBAR)
    elseif sequence == 1 and asked ~= nil and not hasFlag(player, asked.flag) then
        play(player, asked.scene, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, 4, HIDE_HOTBAR)
    else
        player:finish_event()
    end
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
    local asked = TALKS[BASE_ID]

    if scene == 0 then
        if results[1] == 1 then
            play(player, 1, HIDE_HOTBAR)
            return
        end
    elseif scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif asked ~= nil and scene == asked.scene then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, asked.notice, {})
        if count >= TOTAL then
            nextSequence(player, 255, 0)
        else
            setVar(player, asked.byte, asked.high, 1)
            setFlag(player, asked.flag)
            setVar(player, 0, true, count)
        end
    elseif scene == 4 then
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

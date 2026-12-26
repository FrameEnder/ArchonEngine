-- Quest: Stash Saboteur
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/732.json):
-- Sequence 0:
--   ACTOR0 (Auphiliot): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 00 30 00 00 00
-- Sequence 1:
--   key item 2000586 on EOBJECT2 (storage case): scene 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 10 01 20 00 00 20, notices [[0, [1, 3]]]
--   key item 2000586 on EOBJECT0 (storage case): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 21 01 10 00 00 a0, notices [[0, [2, 3]]]
--   key item 2000586 on EOBJECT1 (storage case): scene 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, vars 00 00 00 00 00 00, notices [[0, [3, 3]]]
-- Sequence 255:
--   ACTOR0 (Auphiliot): scene 8 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: ITEM0 thrown at each of three, in any order, each with its own
-- count (`byte`, `high`) and BitFlag8 (IsAcceptEvent: 1 to 3); UI8AH is the to-do list's count and UI8CH how many of
-- ITEM0 are left (GetEventItems.) Talking to one opens the key items (its scene before the item's: Inventory), not
-- seen on retail.
CASES = {
    [EOBJECT0] = { scene = 2, flag = 1, byte = 0, high = false },
    [EOBJECT1] = { scene = 4, flag = 2, byte = 1, high = true },
    [EOBJECT2] = { scene = 6, flag = 3, byte = 1, high = false },
}
TOTAL = 3

-- By hand (2026-12-26), from the client's script: ITEM0 thrown at each of three, in any order, each with its own
-- count (`byte`, `high`) and BitFlag8 (IsAcceptEvent: 1 to 3); UI8AH is the to-do list's count and UI8CH how many of
-- ITEM0 are left (GetEventItems.) Talking to one opens the key items (its scene before the item's: Inventory), not
-- seen on retail.
CASES = {
    [EOBJECT0] = { scene = 2, flag = 1, byte = 0, high = false },
    [EOBJECT1] = { scene = 4, flag = 2, byte = 1, high = true },
    [EOBJECT2] = { scene = 6, flag = 3, byte = 1, high = false },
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
    local case = CASES[BASE_ID]

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, 0, HIDE_HOTBAR)
    elseif sequence == 1 and case ~= nil and not hasFlag(player, case.flag) then
        play(player, case.scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, 8, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onEventItem(item, target, player)
    local case = CASES[BASE_ID]
    local open = case ~= nil and not hasFlag(player, case.flag)
    if player:get_quest_sequence(EVENT_ID) == 1 and item == ITEM0 and open then
        play(player, case.scene + 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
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
    local case = CASES[BASE_ID]

    if scene == 0 then
        if results[1] == 1 then
            play(player, 1, HIDE_HOTBAR)
            return
        end
    elseif scene == 1 then
        player:accept_quest(EVENT_ID)
        player:set_quest_var(EVENT_ID, 2, TOTAL << 4) -- UI8CH: ITEM0
        player:quest_sequence(EVENT_ID, 1)
    elseif case ~= nil and scene == case.scene + 1 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 0, { count, TOTAL })
        if count >= TOTAL then
            nextSequence(player, 255, 0)
        else
            setVar(player, case.byte, case.high, 1)
            setFlag(player, case.flag)
            setVar(player, 2, true, TOTAL - count)
            setVar(player, 0, true, count)
        end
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

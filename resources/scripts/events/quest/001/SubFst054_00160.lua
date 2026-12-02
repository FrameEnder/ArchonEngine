-- Quest: Slimy Hollows
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 0088d0dc (2026-11-30) (fixture tools/questkit/fixtures/160.json):
-- Sequence 0:
--   ACTOR0 (Finnea): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1, vars 00 00 00 03 00 00
-- Sequence 1:
--   EOBJECT1 (moist depression): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000100 on EOBJECT1 (moist depression): scene 98 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 39, vars 00 01 00 03 00 00
--   defeating 39, vars 10 02 00 02 00 40, notices [[0, [1, 3]]]
--   EOBJECT0 (moist depression): scene 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000100 on EOBJECT0 (moist depression): scene 100 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 39, vars 11 02 00 02 00 40
--   defeating 39, vars 22 02 00 01 00 c0, notices [[0, [2, 3]]]
--   EOBJECT2 (moist depression): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000100 on EOBJECT2 (moist depression): scene 96 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 39, vars 22 02 01 01 00 c0
--   defeating 39 -> sequence 255, vars 00 00 00 00 00 00, notices [[0, [3, 3]]]
-- Sequence 255:
--   ACTOR0 (Finnea): scene 4 (HIDE_HOTBAR, a yield) -> completed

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

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT1 then
        step = 2
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT0 then
        step = 6
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT2 then
        step = 10
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 14
        play(player, 4, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT1 then
        step = 3
        play(player, 98, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT0 then
        step = 7
        play(player, 100, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT2 then
        step = 11
        play(player, 96, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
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

-- By hand (2026-12-02): the objects' enemies, each object's with their own counter and BitFlag8, so the objects work
-- in any order. The transcription set every variable to what the recorded order gave it at each kill (retail's
-- values, the fixture's), which was only right in that order; these rules give the same values for it. Found with
-- Pests in the Pillars (837), whose client script names its counters the same way.
GROUPS = {
    { enemies = { ENEMY0, ENEMY1 }, byte = 0, high = false, flag = 1 }, -- UI8AL
    { enemies = { ENEMY2, ENEMY3 }, byte = 1, high = false, flag = 2 }, -- UI8BL
    { enemies = { ENEMY4, ENEMY5 }, byte = 2, high = false, flag = 3 }, -- UI8CL
}

function onBNpcKill(base_id, layout_id, player)
    if player:get_quest_sequence(EVENT_ID) ~= 1 then
        return
    end
    local group = nil
    for _, candidate in ipairs(GROUPS) do
        for _, enemy in ipairs(candidate.enemies) do
            if enemy == layout_id then
                group = candidate
            end
        end
    end
    if group == nil or hasFlag(player, group.flag) then
        return
    end
    local count = getVar(player, group.byte, group.high) + 1
    if count < #group.enemies then
        setVar(player, group.byte, group.high, count)
        return
    end
    local done = getVar(player, 0, true) + 1 -- UI8AH: the objects done
    player:event_notice(EVENT_ID, 0, { done, #GROUPS })
    if done >= #GROUPS then
        for byte = 0, 5 do
            if player:get_quest_var(EVENT_ID, byte) ~= 0 then
                player:set_quest_var(EVENT_ID, byte, 0)
            end
        end
        player:quest_sequence(EVENT_ID, 255)
        return
    end
    setVar(player, group.byte, group.high, count)
    setVar(player, 0, true, done)
    setVar(player, 3, false, #GROUPS - done) -- UI8DL: the items left
    setFlag(player, group.flag)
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
        player:set_quest_var(EVENT_ID, 3, 0x03) -- UI8D
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
    elseif step == 3 and scene == 98 then
        player:spawn_quest_bnpc(ENEMY3)
        player:spawn_quest_bnpc(ENEMY2)
    elseif step == 6 and scene == 1 then
    elseif step == 7 and scene == 100 then
        player:spawn_quest_bnpc(ENEMY1)
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 10 and scene == 3 then
    elseif step == 11 and scene == 96 then
        player:spawn_quest_bnpc(ENEMY5)
        player:spawn_quest_bnpc(ENEMY4)
    elseif step == 14 and scene == 4 then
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

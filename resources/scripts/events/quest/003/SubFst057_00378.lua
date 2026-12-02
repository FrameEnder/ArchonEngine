-- Quest: Look, but Won't Touch
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 0088d0dc (2026-11-30) (fixture tools/questkit/fixtures/378.json):
-- Sequence 0:
--   ACTOR0 (Roseline): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT1 (diremite eggs): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 98 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 10, vars 10 01 00 00 00 40, notices [[0, [1, 2]]]
--   EOBJECT0 (diremite eggs): scene 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 100 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 10 -> sequence 255, vars 00 00 00 00 00 00, notices [[0, [2, 2]]]
-- Sequence 255:
--   ACTOR0 (Roseline): scene 3 (HIDE_HOTBAR, a yield) -> completed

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
        step = 4
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 6
        play(player, 3, HIDE_HOTBAR)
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
    { enemies = { ENEMY0 }, byte = 0, high = false, flag = 1 }, -- UI8AL (not seen: the quest moved on with it)
    { enemies = { ENEMY1 }, byte = 1, high = false, flag = 2 }, -- UI8BL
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
    setFlag(player, group.flag)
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
    elseif step == 2 and scene == 2 then
        after_bar = { scene = 98, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 2 and scene == 98 then
        player:spawn_quest_bnpc(ENEMY1)
    elseif step == 4 and scene == 1 then
        after_bar = { scene = 100, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 4 and scene == 100 then
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 6 and scene == 3 then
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

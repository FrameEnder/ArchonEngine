-- Quest: Dashing through the Starlight
--
-- The Starlight Celebration of 2026's first quest (festival 258; docs/src/fork/events.md).
--
-- Transcribed by questkit from the client's quest script (kawari-questdump, the harness) and scenes and effects from
-- Bob's Chronofoil captures 1e72789c and 0b3334f2 (2026-12-29, two characters; fixture
-- tools/questkit/fixtures/5464.json):
-- Sequence 0:
--   ACTOR0 (Amh Garanjy): scene 0 (HIDE_HOTBAR, answered), 1 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> accepted,
--   sequence 1
-- Sequence 1:
--   ACTOR4 (Geva): scene 6 (HIDE_HOTBAR), vars 11 00 00 00 00 40, notices [[1, []]]
--   ACTOR3 (Beatin): scene 4 (HIDE_HOTBAR) -> sequence 2, vars 00 00 00 00 00 00, notices [[0, []]]
-- Sequence 2:
--   ACTOR1 (Starlight Stalls guide): scene 10 (HIDE_HOTBAR, a yes or no the client itself ends with a no) -> sequence
--   255, notices [[2, []]], zone 1384
-- Sequence 255:
--   ACTOR5 (Laurenssen): scene 14 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), 15 (SET_BASE | HIDE_HOTBAR | INVINCIBLE, answered)
--   -> completed (below level 15: events/quest/EndLevel.lua)
-- The two talks of sequence 1 work in any order: UI8AH counts them, each sets its BitFlag8 (Geva's 2, Beatin's 1) and
-- its own variable (Geva's UI8AL; Beatin's UI8BH by the client's IsTodoChecked, he was the last both times.)

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

STALLS = 1384

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- Which step of the quest this event is (the sequence notes above.)
step = nil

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

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR4 and not hasFlag(player, 2) then
        step = 2
        play(player, 6, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR3 and not hasFlag(player, 1) then
        step = 3
        play(player, 4, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR1 then
        step = 4
        play(player, 10, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR5 then
        step = 5
        play(player, 14, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    -- The client ended the scene itself (a No, a window closed): nothing moves on.
    if player.scene_error_code == SCENE_CANCELLED then
        player:finish_event()
        return
    end

    if step == 1 and scene == 0 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 1, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 6 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 1, {})
        if count >= 2 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, true, count)
            setVar(player, 0, false, 1) -- UI8AL
            setFlag(player, 2)
        end
    elseif step == 3 and scene == 4 then
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 0, {})
        if count >= 2 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, true, count)
            setVar(player, 1, true, 1) -- UI8BH
            setFlag(player, 1)
        end
    elseif step == 4 and scene == 10 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 255)
        player:finish_event()
        player:change_territory_pop_range(STALLS, POPRANGE0)
        return
    elseif step == 5 and scene == 14 then
        play(player, 15, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 5 and scene == 15 then
        if results[1] ~= 1 then
            -- The reward window closed: the quest stays open.
            if #results > 2 and player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
                player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
            end
            player:finish_event()
            return
        end
        player:finish_event()
        player:finish_quest(EVENT_ID, results[2] or 0)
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

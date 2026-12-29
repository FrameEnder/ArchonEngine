-- Quest: Sleigh Bells Ring
--
-- The Starlight Celebration of 2026's second quest (festival 258; docs/src/fork/events.md).
--
-- Transcribed by questkit from the client's quest script (kawari-questdump, the harness) and scenes and effects from
-- Bob's Chronofoil captures 1e72789c and 0b3334f2 (2026-12-29, two characters; fixture
-- tools/questkit/fixtures/5465.json):
-- Sequence 0:
--   ACTOR0 (Laurenssen): scene 0 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, answered), 1 (the same) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR9 (saturnine Starlight celebrant): scene 10 (HIDE_HOTBAR) -> sequence 2, vars 00 30 00 00 00 00 (three of
--   ITEM0), notices [[0, [53492]]]
-- Sequence 2, any order:
--   ACTOR5 (helpful boy): scene 20 (HIDE_HOTBAR, answered: the trade), 21, vars 01 20 00 00 00 80, notices [[1, [1,
--   3]]]
--   ACTOR6 (helpful girl): scene 23, 24, vars 02 10 00 00 00 c0, notices [[1, [2, 3]]]
--   ACTOR4 (Aitken): scene 26, 27 -> sequence 3, vars cleared, notices [[1, [3, 3]]]
-- Sequence 3:
--   ACTOR9: scene 36 (HIDE_HOTBAR), 37 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 4, notices [[2, []]], moved to
--   POPRANGE0 in the same zone
-- Sequence 4, in the Central Shroud:
--   ACTOR11 (Laurenssen): scene 47 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 5, notices [[3, []]], on the sleigh
--   (mount 447) with the quest's effect (QuestEffect 334)
-- Sequence 5, any order: the sleigh's own action (ACTION0, 48515, its MountAction) near a child, answered as it lands:
--   ACTOR14 (excitable boy): scene 53 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), UI8BL, flag 1
--   ACTOR15 (placid girl): scene 55, UI8AL, flag 2
--   ACTOR16 (Aitken): scene 57, UI8BH, flag 3; UI8AH counts, notices [[4, [n, 3]]]; the third -> sequence 6, vars
--   cleared
-- Sequence 6:
--   ACTOR11: scene 62 (NO_DEFAULT_CAMERA | HIDE_HOTBAR; its yield 232 takes the player off the sleigh, the server's
--   answer), 63 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> the effect over, sequence 255, notices [[5, []]]
-- Sequence 255, in Old Gridania:
--   ACTOR19 (Amh Garanjy): scene 65 (HIDE_HOTBAR, answered) -> completed
--
-- Not on retail's recordings, from the client's script: getting off the sleigh in sequence 5 ends its effect, and
-- ACTOR11's scene 60 then has a line for it (another while it's on) and takes the player off a mount of their own: he
-- puts them back on it. The sleigh standing by him (ACTOR13) answers a talk only without the effect, with an empty
-- scene (61): it does the same here. Both are guesses, as are their flags (his other scenes').

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- Which step of the quest this event is (the sequence notes above.)
step = nil

SLEIGH = 447

-- Who hears the bell in sequence 5: their scene, the BitFlag8 they set and their variable (byte, high nibble).
LISTENERS = {
    [ACTOR14] = { scene = 53, flag = 1, byte = 1, high = false }, -- UI8BL
    [ACTOR15] = { scene = 55, flag = 2, byte = 0, high = false }, -- UI8AL
    [ACTOR16] = { scene = 57, flag = 3, byte = 1, high = true }, -- UI8BH
}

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

-- What the three of sequence 2 say once they've had theirs (the client's script; nobody asked them on retail.)
AFTER_HAND_IN = {
    [ACTOR5] = { scene = 22, flag = 1 },
    [ACTOR6] = { scene = 25, flag = 2 },
    [ACTOR4] = { scene = 28, flag = 3 },
}

-- Onto the sleigh, as retail did it: the mount, then the quest's effect.
function board(player)
    player:mount(SLEIGH)
    player:start_quest_effect(EVENT_ID, SLEIGH)
end

-- All six variables cleared, as each part ends.
function clearVars(player)
    for byte = 0, 5 do
        player:set_quest_var(EVENT_ID, byte, 0x00)
    end
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR9 then
        step = 2
        play(player, 10, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR5 and not hasFlag(player, 1) then
        step = 3
        play(player, 20, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR6 and not hasFlag(player, 2) then
        step = 4
        play(player, 23, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR4 and not hasFlag(player, 3) then
        step = 5
        play(player, 26, HIDE_HOTBAR)
        return
    elseif sequence == 2 and AFTER_HAND_IN[BASE_ID] ~= nil and hasFlag(player, AFTER_HAND_IN[BASE_ID].flag) then
        play(player, AFTER_HAND_IN[BASE_ID].scene, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR9 then
        step = 6
        play(player, 36, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR11 then
        step = 7
        play(player, 47, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR11 then
        step = 10
        play(player, 60, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR13 and not player:has_quest_effect(EVENT_ID) then
        step = 10
        play(player, 61, HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR11 then
        step = 8
        play(player, 62, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR19 then
        step = 9
        play(player, 65, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- As the client's IsActionTarget: the bell, near a child who hasn't heard it.
function isActionTarget(action, player)
    local listener = LISTENERS[BASE_ID]
    return listener ~= nil and action == ACTION0 and player:get_quest_sequence(EVENT_ID) == 5
        and not hasFlag(player, listener.flag)
end

function onActionResult(action, target, player)
    if isActionTarget(action, player) then
        step = 11
        play(player, LISTENERS[BASE_ID].scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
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
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 10 then
        player:event_notice(EVENT_ID, 0, { 53492 })
        player:set_quest_var(EVENT_ID, 1, 0x30) -- UI8B
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 20 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 21, HIDE_HOTBAR)
        return
    elseif step == 3 and scene == 21 then
        player:npc_trade_taken()
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 3 })
        if count >= 3 then
            clearVars(player)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 3 - count) -- UI8BH: moves with the count
            setFlag(player, 1)
        end
    elseif step == 4 and scene == 23 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 24, HIDE_HOTBAR)
        return
    elseif step == 4 and scene == 24 then
        player:npc_trade_taken()
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 3 })
        if count >= 3 then
            clearVars(player)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 3 - count) -- UI8BH: moves with the count
            setFlag(player, 2)
        end
    elseif step == 5 and scene == 26 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 27, HIDE_HOTBAR)
        return
    elseif step == 5 and scene == 27 then
        player:npc_trade_taken()
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 3 })
        if count >= 3 then
            clearVars(player)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 3 - count) -- UI8BH: moves with the count
            setFlag(player, 3) -- (the client's IsAcceptEvent; his was the last hand-in both times)
        end
    elseif step == 6 and scene == 36 then
        play(player, 37, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 6 and scene == 37 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
        player:finish_event()
        player:move_to_pop_range(POPRANGE0, true)
        return
    elseif step == 7 and scene == 47 then
        player:event_notice(EVENT_ID, 3, {})
        board(player)
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 10 then
        if not player:has_quest_effect(EVENT_ID) then
            board(player)
        end
    elseif step == 11 then
        local listener = LISTENERS[BASE_ID]
        local count = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 4, { count, 3 })
        if count >= 3 then
            clearVars(player)
            player:quest_sequence(EVENT_ID, 6)
        else
            setVar(player, 0, true, count)
            setVar(player, listener.byte, listener.high, 1)
            setFlag(player, listener.flag)
        end
    elseif step == 8 and scene == 62 then
        play(player, 63, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 8 and scene == 63 then
        player:event_notice(EVENT_ID, 5, {})
        player:end_quest_effect(EVENT_ID)
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 9 and scene == 65 then
        if results[1] ~= 1 then
            -- The reward window closed (four results; a "no" before it gives none): the quest
            -- stays open.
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

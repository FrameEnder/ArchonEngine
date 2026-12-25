-- Quest: Help Me, Lord of the Dance
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 2e60b331 (2026-12-25) (fixture tools/questkit/fixtures/1427.json):
-- Sequence 0:
--   ACTOR0 (P'molminn): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR2 (Sosotta): scene 4 (HIDE_HOTBAR), vars 01 00 00 00 00 40, notices [[0, [1, 3]]]
--   ACTOR1 (willowy woman): scene 2 (HIDE_HOTBAR), vars 02 00 00 00 00 c0, notices [[0, [2, 3]]]
--   ACTOR3 (luscious lady): scene 6 (HIDE_HOTBAR) -> sequence 2, vars 00 00 00 00 00 00, notices [[0, [3, 3]]]
-- Sequence 2:
--   ACTOR4 (Guillaunaux): scene 9 (HIDE_HOTBAR) -> sequence 255, notices [[1, []]]
-- Sequence 255:
--   ACTOR4 (Guillaunaux): scene 13 (HIDE_HOTBAR)
--   emote 11 on ACTOR4 (Guillaunaux): scene 14 (SET_BASE | INVIS_ENPC | HIDE_HOTBAR | DISABLE_SKIP, answered) -> completed
-- The 3 talks of sequence 1 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

-- By hand (2026-12-25), from the client's script and the order of the Quest sheet's listeners (not seen on retail):
-- what everyone says while they aren't the next step, by sequence (in sequence 1 the three asked say theirs once
-- they've been asked), and ACTOR4's answer to an emote other than the one he wants.
TALKS = {
    [1] = { [ACTOR0] = 8, [ACTOR1] = 3, [ACTOR2] = 5, [ACTOR3] = 7 },
    [2] = { [ACTOR0] = 10, [ACTOR1] = 11, [ACTOR3] = 12 },
    [255] = { [ACTOR0] = 16, [ACTOR1] = 17, [ACTOR3] = 18 },
}
WRONG_EMOTE_SCENE = 15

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
    elseif sequence == 1 and BASE_ID == ACTOR2 and not hasFlag(player, 2) then
        step = 2
        play(player, 4, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR1 and not hasFlag(player, 1) then
        step = 3
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR3 and not hasFlag(player, 3) then
        step = 4
        play(player, 6, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR4 then
        step = 5
        play(player, 9, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR4 then
        step = 6
        play(player, 13, HIDE_HOTBAR)
        return
    elseif sequence ~= nil and TALKS[sequence] ~= nil and TALKS[sequence][BASE_ID] ~= nil then
        play(player, TALKS[sequence][BASE_ID], HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEmote(emote, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 255 and emote == 11 and BASE_ID == ACTOR4 then
        step = 7
        play(player, 14, SET_BASE | INVIS_ENPC | HIDE_HOTBAR | DISABLE_SKIP)
        return
    elseif sequence == 255 and BASE_ID == ACTOR4 then
        play(player, WRONG_EMOTE_SCENE, HIDE_HOTBAR)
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
        play(player, 1, HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 4 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, false, count)
            setFlag(player, 2)
        end
    elseif step == 3 and scene == 2 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, false, count)
            setFlag(player, 1)
        end
    elseif step == 4 and scene == 6 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 0, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 2)
        else
            setVar(player, 0, false, count)
            setFlag(player, 3)  -- not seen on retail (its step was the last): the one the client checks
        end
    elseif step == 5 and scene == 9 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 6 and scene == 13 then
    elseif step == 7 and scene == 14 then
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

-- Quest: Saw That One Coming
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and scenes and effects from Bob's Chronofoil capture of 2026-11-22 (fixture tools/questkit/fixtures/1425.json):
-- Sequence 0:
--   ACTOR0 (Eral): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Yedythe): scene 2 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR2 (Beatin): scene 3 (HIDE_HOTBAR) -> sequence 3, vars 00 30 00 00 00 00, notices [[1, [22633]]]
-- Sequence 3:
--   ACTOR5 (bashful boy): scene 11 (HIDE_HOTBAR, a yield), 12 (HIDE_HOTBAR), vars 01 20 00 00 00 20, notices [[2, [1, 3]]]
--   ACTOR4 (gleeful girl): scene 8 (HIDE_HOTBAR, a yield), 9 (HIDE_HOTBAR), vars 02 10 00 00 00 60, notices [[2, [2, 3]]]
--   ACTOR3 (bubbly boy): scene 5 (HIDE_HOTBAR, a yield), 6 (HIDE_HOTBAR) -> sequence 255, vars 00 00 00 00 00 00, notices [[2, [3, 3]]]
-- Sequence 255:
--   ACTOR1 (Yedythe): scene 15 (SET_BASE | INVIS_ENPC | HIDE_HOTBAR | DISABLE_SKIP, a yield) -> completed
-- The 3 talks of sequence 3 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.
--
-- By hand, from the listing (2026-11-22): each child takes one ITEM0 by NpcTrade (scenes 5, 8, 11, gated on 1 by the
-- transcription); UI8BH is the ITEM0s still held (3 from Beatin, GetEventItems'), so 3 less the children given one,
-- whatever the order (retail's run left 2, then 1). Their BitFlag8s are IsAcceptEvent's: ACTOR3 1, ACTOR4 2, ACTOR5 3.
-- Finishing the quest unlocks 28 (retail's ToggleUnlock), the server's finish_quest (RECORDED_QUEST_UNLOCKS).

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
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        step = 3
        play(player, 3, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR5 and not hasFlag(player, 3) then
        step = 4
        play(player, 11, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR4 and not hasFlag(player, 2) then
        step = 5
        play(player, 8, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR3 and not hasFlag(player, 1) then
        step = 6
        play(player, 5, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 7
        play(player, 15, SET_BASE | INVIS_ENPC | HIDE_HOTBAR | DISABLE_SKIP)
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
    elseif step == 2 and scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 3 then
        player:event_notice(EVENT_ID, 1, { 22633 })
        player:set_quest_var(EVENT_ID, 1, 0x30) -- UI8B
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 11 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 12, HIDE_HOTBAR)
        return
    elseif step == 4 and scene == 12 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 2, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 3 - count) -- UI8BH: the ITEM0s still held
            setFlag(player, 3)
        end
    elseif step == 5 and scene == 8 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 9, HIDE_HOTBAR)
        return
    elseif step == 5 and scene == 9 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 2, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 3 - count) -- UI8BH: the ITEM0s still held
            setFlag(player, 2)
        end
    elseif step == 6 and scene == 5 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 6, HIDE_HOTBAR)
        return
    elseif step == 6 and scene == 6 then
        local count = getVar(player, 0, false) + 1
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 2, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setVar(player, 1, true, 3 - count) -- UI8BH: the ITEM0s still held
            setFlag(player, 1)
        end
    elseif step == 7 and scene == 15 then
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

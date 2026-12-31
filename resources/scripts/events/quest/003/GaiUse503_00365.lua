-- Quest: Best-laid Schemes
--
-- Transcribed by questkit from the client's quest script (kawari-questdump, 2026-12-31) and Bob's Chronofoil captures
-- 837181a7, fd5c5ef8 and e3667b09 (2026-12-31, the whole quest each: a White Mage, a Paladin and a Summoner; fixtures
-- tools/questkit/fixtures/365.json, 365-fd5c5ef8.json and 365-e3667b09.json), the same in all three
-- (837181a7 broke off the crate's bar once and searched it again):
-- Sequence 0:
--   ACTOR0 (Ilberd): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT1 (wooden crate): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH_SHORT), 5 (as 4)
--     -> sequence 2, UI8BH 1 (the ITEM0 carried: the client's GetEventItems), notices [[0, [21003]]]
-- Sequence 2:
--   ACTOR2 (Yuyuhase): scene 9 (HIDE_HOTBAR, NpcTrade of ITEM0, answered), 10 (SET_BASE | HIDE_HOTBAR) -> ITEM0 taken,
--     sequence 3, UI8BH 0, notices [[1, []]]
-- Sequence 3:
--   ACTOR5 (Riol): scene 15 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[2, []]]
-- Sequence 255:
--   ACTOR6 (Tataru): scene 16 (HIDE_HOTBAR, answered) -> completed
-- The others' lines are in resources/data/quest_side_talks.json.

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
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        step = 3
        play(player, 9, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR5 then
        step = 4
        play(player, 15, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR6 then
        step = 5
        play(player, 16, HIDE_HOTBAR)
        return
    end
    player:finish_event()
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
        play(player, 1, HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 4 then
        after_bar = { scene = 5, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH_SHORT)
        return
    elseif step == 2 and scene == 5 then
        player:event_notice(EVENT_ID, 0, { 21003 })
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 9 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 10, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 3 and scene == 10 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 15 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 5 and scene == 16 then
        if results[1] ~= 1 then
            -- The reward window closed (four results; a "no" before it gives none): the quest
            -- stays open.
            if #results > 2 and player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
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

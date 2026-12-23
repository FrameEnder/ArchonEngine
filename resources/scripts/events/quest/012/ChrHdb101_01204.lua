-- Quest: The Rise and Fall of Gentlemen
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 76e7c0c8 (2026-12-19) (fixture tools/questkit/fixtures/1204.json):
-- Sequence 0:
--   ACTOR0 (Wymond): scene 0 (HIDE_HOTBAR), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Nashu Mhakaracca): scene 2 (SET_BASE | HIDE_HOTBAR), 3 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   completing FATE0 -> sequence 3, vars 00 10 00 00 00 00, notices [[1, [26151]]]
-- Sequence 3:
--   ACTOR1 (Nashu Mhakaracca): scene 6 (HIDE_HOTBAR), 7 (HIDE_HOTBAR) -> sequence 255, vars 00 00 00 00 00 00, notices [[2, []]]
-- Sequence 255:
--   ACTOR3 (Nashu Mhakaracca): scene 8 (HIDE_HOTBAR), 9 (SET_BASE | HIDE_HOTBAR), 10 (SET_BASE | HIDE_HOTBAR) -> completed
-- By hand: scene 8's wrong answers (the talk ends), and NpcTradeTaken as the key item is handed over.
--
-- Sequence 2 is the FATE: ITEM0 (UI8BH) comes from completing FATE0 (555, Southern Thanalan) as one of those who
-- fought in it. Retail sent the notice and the quest's update with the FATE's state 7, ahead of the FATE's own
-- rewards (`onFateCompleted`, docs/src/fork/fates.md.)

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
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 2, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR1 then
        step = 4
        play(player, 6, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR3 then
        step = 5
        play(player, 8, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onFateCompleted(fate_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 2 and fate_id == FATE0 then
        player:event_notice(EVENT_ID, 1, { 26151 })
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 3)
    end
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
        play(player, 3, HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 4 and scene == 6 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 7, HIDE_HOTBAR)
        return
    elseif step == 4 and scene == 7 then
        player:npc_trade_taken() -- as retail, ahead of the notice
        player:event_notice(EVENT_ID, 2, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 5 and scene == 8 then
        -- A question with four answers. The client's scene ends itself (CancelEventScene: error code 50) for any
        -- answer but the second, and the talk is over; Bob gave two of those before the right one.
        if player.scene_error_code ~= 0 then
            player:finish_event()
            return
        end
        play(player, 9, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 5 and scene == 9 then
        play(player, 10, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 5 and scene == 10 then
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

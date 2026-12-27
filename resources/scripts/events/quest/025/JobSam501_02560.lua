-- Quest: Master Musosai
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 5f05f877 (2026-12-27, game 2026.11.25) (fixture tools/questkit/fixtures/2560.json):
-- Sequence 0:
--   ACTOR0 (Musosai): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR0 (Musosai): scene 2 (HIDE_HOTBAR), 3 (SET_BASE | HIDE_HOTBAR, answered), into the quest battle, zone 666
-- Sequence 2:
--   ACTOR0 (Musosai): scene 6 (HIDE_HOTBAR) -> sequence 255, notices [[1, []]]
-- Sequence 255:
--   ACTOR1 (Musosai): scene 7 (SET_BASE | HIDE_HOTBAR, answered) -> completed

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
    elseif sequence == 1 and BASE_ID == ACTOR0 then
        step = 2
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR0 then
        step = 3
        play(player, 6, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 4
        play(player, 7, SET_BASE | HIDE_HOTBAR)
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
        play(player, 1, HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        play(player, 3, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 3 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        player:finish_event()
        player:join_quest_battle(QUESTBATTLE0, TERRITORYTYPE0)
        return
    elseif step == 3 and scene == 6 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 4 and scene == 7 then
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

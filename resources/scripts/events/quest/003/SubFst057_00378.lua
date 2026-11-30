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

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 1 and layout_id == ENEMY1 then
        player:event_notice(EVENT_ID, 0, { 1, 2 })
        player:set_quest_var(EVENT_ID, 0, 0x10) -- UI8A
        player:set_quest_var(EVENT_ID, 1, 0x01) -- UI8B
        player:set_quest_var(EVENT_ID, 5, 0x40) -- UI8F
    elseif sequence == 1 and layout_id == ENEMY0 then
        player:event_notice(EVENT_ID, 0, { 2, 2 })
        player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:set_quest_var(EVENT_ID, 5, 0x00) -- UI8F
        player:quest_sequence(EVENT_ID, 255)
    end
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

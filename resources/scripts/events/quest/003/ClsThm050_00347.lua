-- Quest: The Threat of Intimacy
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture ec09c9e2 (2026-12-09) (fixture tools/questkit/fixtures/347.json):
-- Sequence 0:
--   ACTOR0 (Cocobuki): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Cocobygo): scene 1 (HIDE_HOTBAR) -> sequence 2, vars 00 10 00 00 00 00, notices [[0, [25919]]]
-- Sequence 2:
--   key item 2000414 on EOBJECT0 (destination): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, vars 00 00 00 00 00 00, notices [[1, []]]
-- Sequence 3:
--   EOBJECT1 (destination): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_WAITING_SHOR), 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 12 -> sequence 4, vars 00 01 00 00 00 00, notices [[2, [25151]]]
-- Sequence 4:
--   ACTOR2 (Fafafono): scene 8 (HIDE_HOTBAR, a yield), 9 (SET_BASE | HIDE_HOTBAR) -> sequence 255, vars 00 00 00 00 00 00, notices [[3, []]]
-- Sequence 255:
--   ACTOR1 (Cocobygo): scene 10 (SET_BASE | HIDE_HOTBAR), 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, a yield) -> completed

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
        play(player, 1, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == EOBJECT1 then
        step = 4
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR2 then
        step = 6
        play(player, 8, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 7
        play(player, 10, SET_BASE | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 2 and item == ITEM0 and BASE_ID == EOBJECT0 then
        step = 3
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 3 and layout_id == ENEMY0 then
        player:event_notice(EVENT_ID, 2, { 25151 })
        player:set_quest_var(EVENT_ID, 1, 0x01) -- UI8B
        player:quest_sequence(EVENT_ID, 4)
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
    elseif step == 2 and scene == 1 then
        player:event_notice(EVENT_ID, 0, { 25919 })
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 3 then
        player:event_notice(EVENT_ID, 1, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 4 then
        after_bar = { scene = 5, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_WAITING_SHOR)
        return
    elseif step == 4 and scene == 5 then
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 6 and scene == 8 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 9, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 6 and scene == 9 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 3, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 7 and scene == 10 then
        play(player, 11, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif step == 7 and scene == 11 then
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

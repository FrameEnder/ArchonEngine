-- Quest: Remembering the Past
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 2e60b331 (2026-12-25) (fixture tools/questkit/fixtures/4779.json):
-- Sequence 0:
--   ACTOR0 (Nananji): scene 0 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, answered), 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Nananji): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), 3 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 2, notices [[0, []]], zone 145
-- Sequence 2:
--   EOBJECT0 (destination): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (10), 5 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   ACTOR3 (Nananji): scene 7 (HIDE_HOTBAR), 8 (SET_BASE | HIDE_HOTBAR) -> sequence 4, notices [[2, []]]
-- Sequence 4:
--   ACTOR4 (Nananji): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), 10 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[3, []]]
-- Sequence 255:
--   ACTOR4 (Nananji): scene 11 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-25): the zone the first cutscene leaves the player in, and ACTOR2's line up there while the object
-- is the next step (the client's scene 6; not seen on retail.)
ZONE = 145
SCENE_WAITING = 6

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
        play(player, 0, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == EOBJECT0 then
        step = 3
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR3 then
        step = 4
        play(player, 7, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR4 then
        step = 5
        play(player, 9, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR4 then
        step = 6
        play(player, 11, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        play(player, SCENE_WAITING, HIDE_HOTBAR)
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
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        play(player, 3, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 2 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
        player:finish_event()
        -- By hand (2026-12-25): up at POPRANGE0, where the cutscene was (retail's ActorSetPos, at -422.6, -31.18,
        -- 50.82, is 1.0 from its middle and faces as it does.)
        player:change_territory_pop_range(ZONE, POPRANGE0)
        return
    elseif step == 3 and scene == 4 then
        after_bar = { scene = 5, flags = SET_BASE | HIDE_HOTBAR | INVINCIBLE }
        player:event_action(EVENTACTION0)
        return
    elseif step == 3 and scene == 5 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 7 then
        play(player, 8, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 4 and scene == 8 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 5 and scene == 9 then
        play(player, 10, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 5 and scene == 10 then
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 6 and scene == 11 then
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

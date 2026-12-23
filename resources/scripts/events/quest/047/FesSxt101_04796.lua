-- Quest: A Land on Fire
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture d9454551 (2026-12-06) (fixture tools/questkit/fixtures/4796.json):
-- Sequence 0:
--   ACTOR0 (neophyte adventurer): scene 0 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, a yield), 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), 2 (0xF8602EFB) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (wandering minstrel): scene 3 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   EOBJECT0 (vantage point): scene 4 (SET_BASE | HIDE_HOTBAR | INVINCIBLE | DISABLE_SKIP), 5 (0xF8C867FF), 6 (SET_BASE | HIDE_HOTBAR | INVINCIBLE), 7 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 3, notices [[1, []]], zone 131
-- Sequence 3:
--   EOBJECT1 (destination): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (12), 10 (0xF8602EFB) -> sequence 255, notices [[2, []]]
-- Sequence 255:
--   ACTOR2 (Clive): scene 11 (HIDE_HOTBAR, a yield) -> completed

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
        play(player, 3, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == EOBJECT0 then
        step = 3
        play(player, 4, SET_BASE | HIDE_HOTBAR | INVINCIBLE | DISABLE_SKIP)
        return
    elseif sequence == 3 and BASE_ID == EOBJECT1 then
        step = 4
        play(player, 9, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR2 then
        step = 5
        play(player, 11, HIDE_HOTBAR)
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
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        play(player, 2, 0xF8602EFB)
        return
    elseif step == 1 and scene == 2 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 4 then
        play(player, 5, 0xF8C867FF)
        return
    elseif step == 3 and scene == 5 then
        play(player, 6, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 3 and scene == 6 then
        play(player, 7, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 3 and scene == 7 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
        player:finish_event()
        player:change_territory_pop_range(131, POPRANGE0)
        return
    elseif step == 4 and scene == 9 then
        after_bar = { scene = 10, flags = 0xF8602EFB }
        player:event_action(12)
        return
    elseif step == 4 and scene == 10 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 5 and scene == 11 then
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

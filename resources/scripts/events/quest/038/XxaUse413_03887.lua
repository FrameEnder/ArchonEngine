-- Quest: In Flagrante Delicto
--
-- Transcribed by questkit from Bob's Chronofoil captures b37aaead, 6b4e5909 and 34aed91c (2026-12-23: a level 53
-- White Mage, a level 52 Paladin and a level 52 Summoner, the same step for step; fixtures 3887, 3887-6b4e5909 and
-- 3887-34aed91c in tools/questkit/fixtures) and the client's script (the harness, the same day), which says who
--     else has
-- something to say and when (`TALKS`, by hand):
-- Sequence 0:
--   ACTOR0: scene 0 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, answered), 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> accepted,
--     sequence 1
-- Sequence 1:
--   ACTOR1: scene 2 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR2: scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   ACTOR4: scene 5 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 4, notices [[2, []]], zone 152
-- Sequence 4:
--   ACTOR5: scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, notices [[3, []]]
-- Sequence 255:
--   ACTOR6: scene 7 (HIDE_HOTBAR, answered) -> completed

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- What everyone else says while they aren't the next step, by sequence (0: before it's accepted.)
TALKS = {
    [2] = { [ACTOR3] = 4 },
}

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
        play(player, 2, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        step = 3
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR4 then
        step = 4
        play(player, 5, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif sequence == 4 and BASE_ID == ACTOR5 then
        step = 5
        play(player, 6, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR6 then
        step = 6
        play(player, 7, HIDE_HOTBAR)
        return
    end
    local talk = TALKS[sequence or 0] and TALKS[sequence or 0][BASE_ID]
    if talk ~= nil then
        play(player, talk, HIDE_HOTBAR)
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
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 3 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 5 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
        player:finish_event()
        -- (By hand: the quest's own pop range. Retail put each of the three runs elsewhere in it.)
        player:move_to_pop_range(POPRANGE0, true)
        return
    elseif step == 5 and scene == 6 then
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 6 and scene == 7 then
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

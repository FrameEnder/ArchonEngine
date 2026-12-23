-- Quest: A Simple Plan
--
-- Transcribed by questkit from Bob's Chronofoil captures b37aaead, 6b4e5909 and 34aed91c (2026-12-23: a level 53
-- White Mage, a level 52 Paladin and a level 52 Summoner, the same step for step; fixtures 82, 82-6b4e5909 and
-- 82-34aed91c in tools/questkit/fixtures) and the client's script (the harness, the same day), which says who else
--     has
-- something to say and when (`TALKS`, by hand):
-- Sequence 0:
--   ACTOR0: scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT0: scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_WAITING2_MIDDLE), 3 (SET_BASE |
--     HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR1: scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, notices [[1, []]]
-- Sequence 255:
--   ACTOR0: scene 15 (SET_BASE | HIDE_HOTBAR), 16 (SET_BASE | HIDE_HOTBAR, answered) -> completed, zone 351

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- What everyone else says while they aren't the next step, by sequence (0: before it's accepted.)
TALKS = {
    [1] = { [ACTOR1] = 4, [ACTOR2] = 5, [ACTOR3] = 6, [ACTOR4] = 7, [ACTOR5] = 8 },
    [2] = { [ACTOR6] = 10, [ACTOR2] = 11, [ACTOR3] = 12, [ACTOR4] = 13, [ACTOR5] = 14 },
    [255] = { [ACTOR7] = 17, [ACTOR2] = 18, [ACTOR3] = 19, [ACTOR4] = 20, [ACTOR5] = 21 },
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
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT0 then
        step = 2
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR1 then
        step = 3
        play(player, 9, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 4
        play(player, 15, SET_BASE | HIDE_HOTBAR)
        return
    end
    local talk = TALKS[sequence or 0] and TALKS[sequence or 0][BASE_ID]
    if talk ~= nil then
        play(player, talk, HIDE_HOTBAR)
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
    elseif step == 2 and scene == 2 then
        after_bar = { scene = 3, flags = SET_BASE | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_WAITING2_MIDDLE)
        return
    elseif step == 2 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 9 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 4 and scene == 15 then
        play(player, 16, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 4 and scene == 16 then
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
        -- (The zone's layer filter moves on here, 105606: the server warps the player where they stand, as retail.)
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

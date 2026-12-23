-- Quest: The Path Infernal
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture d9454551 (2026-12-06) (fixture tools/questkit/fixtures/4798.json):
-- Sequence 0:
--   ACTOR0 (Clive): scene 0 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, a yield), 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Clive): scene 2 (HIDE_HOTBAR), 3 (0xF8602FFF), 4 (SET_BASE | HIDE_HOTBAR | DISABLE_SKIP), 5 (SET_BASE | HIDE_HOTBAR, a yield), into the quest battle, zone 1166
-- Sequence 2:
--   entering the zone: scene 7 (0xF8416EFB) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   ACTOR2 (wandering minstrel): scene 8 (HIDE_HOTBAR) -> sequence 4, notices [[2, []]]
-- Sequence 4:
--   ACTOR3 (Clive): scene 11 (HIDE_HOTBAR) -> sequence 5, unlock 561
-- Sequence 5:
--   walking into EVENTRANGE0: scene 16 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   ACTOR3 (Clive): scene 14 (HIDE_HOTBAR, a yield), 15 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 255, notices [[4, [1, 1]]]
-- Sequence 255:
--   ACTOR6 (wandering minstrel): scene 21 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, a yield) -> completed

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
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR2 then
        step = 4
        play(player, 8, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR3 then
        step = 5
        play(player, 11, HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR3 then
        step = 7
        play(player, 14, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR6 then
        step = 8
        play(player, 21, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEnterTrigger(player, arg)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 5 and arg == EVENTRANGE0 then
        step = 6
        play(player, 16, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEnterTerritory(player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 2 then
        step = 3
        play(player, 7, 0xF8416EFB)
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
        play(player, 3, 0xF8602FFF)
        return
    elseif step == 2 and scene == 3 then
        play(player, 4, SET_BASE | HIDE_HOTBAR | DISABLE_SKIP)
        return
    elseif step == 2 and scene == 4 then
        play(player, 5, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 5 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        player:finish_event()
        player:join_quest_battle(QUESTBATTLE0, TERRITORYTYPE0)
        return
    elseif step == 3 and scene == 7 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 8 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 5 and scene == 11 then
        player:unlock(561)
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 6 and scene == 16 then
    elseif step == 7 and scene == 14 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 15, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 7 and scene == 15 then
        player:event_notice(EVENT_ID, 4, { 1, 1 })
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 8 and scene == 21 then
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

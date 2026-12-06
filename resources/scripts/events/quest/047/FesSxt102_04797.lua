-- Quest: Pain to Recall
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture d9454551 (2026-12-06) (fixture tools/questkit/fixtures/4797.json):
-- Sequence 0:
--   ACTOR0 (Clive): scene 0 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, a yield), 1 (0xF8602FFF) -> accepted, sequence 1, zone 130
-- Sequence 1:
--   ACTOR1 (Clive): scene 2 (0xF8602EFB) -> sequence 2, notices [[0, []]], zone 132
-- Sequence 2:
--   ACTOR2 (Clive): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, notices [[1, []]], unlock 560
-- Sequence 3:
--   walking into EVENTRANGE0: scene 5 (0x40001)
--   ACTOR2 (Clive): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 4, notices [[2, []]]
-- Sequence 4:
--   walking into EVENTRANGE1: scene 8 (0x40001)
--   ACTOR2 (Clive): scene 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 5, notices [[3, []]]
-- Sequence 5:
--   walking into EVENTRANGE2: scene 11 (0x40001)
--   ACTOR2 (Clive): scene 10 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 6, notices [[4, []]]
-- Sequence 6:
--   walking into EVENTRANGE3: scene 15 (0x40001)
--   ACTOR2 (Clive): scene 13 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, a yield), 14 (0xF8602EFB) -> sequence 7, notices [[5, []]], zone 133
-- Sequence 7:
--   ACTOR3 (serpent scout): scene 17 (HIDE_HOTBAR), 18 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[6, []]]
-- Sequence 255:
--   ACTOR4 (Clive): scene 21 (0xF8602FFF, a yield) -> completed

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
        play(player, 2, 0xF8602EFB)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        step = 3
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR2 then
        step = 5
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR2 then
        step = 7
        play(player, 7, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR2 then
        step = 9
        play(player, 10, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR2 then
        step = 11
        play(player, 13, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 7 and BASE_ID == ACTOR3 then
        step = 12
        play(player, 17, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR4 then
        step = 13
        play(player, 21, 0xF8602FFF)
        return
    end
    player:finish_event()
end

function onEnterTrigger(player, arg)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 3 and arg == EVENTRANGE0 then
        step = 4
        play(player, 5, 0x40001)
        return
    elseif sequence == 4 and arg == EVENTRANGE1 then
        step = 6
        play(player, 8, 0x40001)
        return
    elseif sequence == 5 and arg == EVENTRANGE2 then
        step = 8
        play(player, 11, 0x40001)
        return
    elseif sequence == 6 and arg == EVENTRANGE3 then
        step = 10
        play(player, 15, 0x40001)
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
        play(player, 1, 0xF8602FFF)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
        player:finish_event()
        player:change_territory_pop_range(130, POPRANGE0)
        return
    elseif step == 2 and scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
        player:finish_event()
        player:change_territory_pop_range(132, POPRANGE1)
        return
    elseif step == 3 and scene == 3 then
        player:unlock(560)
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 5 then
    elseif step == 5 and scene == 4 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 6 and scene == 8 then
    elseif step == 7 and scene == 7 then
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 8 and scene == 11 then
    elseif step == 9 and scene == 10 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 6)
    elseif step == 10 and scene == 15 then
    elseif step == 11 and scene == 13 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 14, 0xF8602EFB)
        return
    elseif step == 11 and scene == 14 then
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 7)
        player:finish_event()
        player:change_territory_pop_range(133, POPRANGE2)
        return
    elseif step == 12 and scene == 17 then
        play(player, 18, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 12 and scene == 18 then
        player:event_notice(EVENT_ID, 6, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 13 and scene == 21 then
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

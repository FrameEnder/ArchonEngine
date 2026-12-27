-- Quest: Sanding It Down
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil captures 9e8505e7 (unfinished: the client crashed) and 94d71514 (2026-12-08) (fixture tools/questkit/fixtures/1200.json):
-- Sequence 0:
--   ACTOR0 (Rammbroes): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 01 00 00 00 00
-- Sequence 1:
--   ACTOR1 (Serendipity): scene 2 (HIDE_HOTBAR, a yield), 3 (SET_BASE | HIDE_HOTBAR) -> sequence 2, vars 00 10 00 00 00 00, notices [[0, [26001]]], zone 131
-- Sequence 2:
--   ACTOR2 (Biggs): scene 4 (HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   ACTOR3 (experienced adventurer): scene 5 (HIDE_HOTBAR) -> sequence 4, notices [[2, []]]
-- Sequence 4:
--   ACTOR6 (Wedge): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_RESCUE_UNDER_MIDDLE), 10 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 5, notices [[3, []]]
-- Sequence 5:
--   EOBJECT0 (earth-cradled aethersand): scene 14 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_LONG), 15 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 6, vars 00 11 00 00 00 00, notices [[4, [21458]]]
-- Sequence 6:
--   ACTOR6 (Wedge): scene 17 (HIDE_HOTBAR, a yield), 18 (HIDE_HOTBAR | INVINCIBLE) -> sequence 255, notices [[5, []]]
-- Sequence 255:
--   ACTOR0 (Rammbroes): scene 19 (HIDE_HOTBAR, a yield), 20 (SET_BASE | HIDE_HOTBAR, a yield) -> completed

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
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        step = 3
        play(player, 4, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR3 then
        step = 4
        play(player, 5, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR6 then
        step = 5
        play(player, 9, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == EOBJECT0 then
        step = 6
        play(player, 14, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR6 then
        step = 7
        play(player, 17, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 8
        play(player, 19, HIDE_HOTBAR)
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
        player:set_quest_var(EVENT_ID, 1, 0x01) -- UI8B
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 3, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 3 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 0, { 26001 })
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 2)
        player:finish_event()
        -- (One of the pop range's own points, as retail: another in each run.)
        player:move_to_pop_range(POPRANGE0, true)
        return
    elseif step == 3 and scene == 4 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 5 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 5 and scene == 9 then
        after_bar = { scene = 10, flags = SET_BASE | HIDE_HOTBAR | INVINCIBLE }
        player:event_action(EVENT_ACTION_RESCUE_UNDER_MIDDLE)
        return
    elseif step == 5 and scene == 10 then
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 6 and scene == 14 then
        after_bar = { scene = 15, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_PROCESS_LONG)
        return
    elseif step == 6 and scene == 15 then
        player:event_notice(EVENT_ID, 4, { 21458 })
        player:set_quest_var(EVENT_ID, 1, 0x11) -- UI8B
        player:quest_sequence(EVENT_ID, 6)
    elseif step == 7 and scene == 17 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 18, HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 7 and scene == 18 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 8 and scene == 19 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 20, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 8 and scene == 20 then
        if results[1] ~= 1 then
            -- The reward window closed: the quest stays open.
            if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
                player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
            end
            player:finish_event()
            return
        end
        chosen = results[2] or 0
        player:npc_trade_taken()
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

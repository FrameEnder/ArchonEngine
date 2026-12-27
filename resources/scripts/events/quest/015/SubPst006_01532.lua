-- Quest: Dubious Dancing
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7b52c5a7 (2026-12-09) (fixture tools/questkit/fixtures/1532.json):
-- Sequence 0:
--   ACTOR0 (deputy postmoogle): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 10 00 00 00 00
-- Sequence 1:
--   ACTOR1 (Gegeruju): scene 2 (HIDE_HOTBAR, a yield), 3 (HIDE_HOTBAR) -> sequence 2, notices [[0, [26151]]]
-- Sequence 2:
--   ACTOR2 (vigorous dancer): scene 5 (HIDE_HOTBAR, a yield), 6 (HIDE_HOTBAR) -> sequence 3, vars 00 00 00 00 00 00, notices [[1, []]]
-- Sequence 3:
--   ACTOR3 (Bugaal Ja): scene 8 (HIDE_HOTBAR) -> sequence 4, vars 00 30 00 00 00 00, notices [[2, [22637]]]
-- Sequence 4:
--   ACTOR3 (Bugaal Ja): scene 10 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2001334 on ACTOR3 (Bugaal Ja): scene 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 5, vars 00 20 00 00 00 00, notices [[3, []]]
-- Sequence 5:
--   ACTOR3 (Bugaal Ja): scene 14 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2001334 on ACTOR3 (Bugaal Ja): scene 15 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 6, vars 00 10 00 00 00 00, notices [[4, []]]
-- Sequence 6:
--   ACTOR3 (Bugaal Ja): scene 18 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2001334 on ACTOR3 (Bugaal Ja): scene 19 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 7, vars 00 00 00 00 00 00, notices [[5, []]]
-- Sequence 7:
--   ACTOR1 (Gegeruju): scene 22 (HIDE_HOTBAR) -> sequence 8, notices [[6, []]]
-- Sequence 8:
--   EOBJECT0 (destination): scene 23 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_WAITING), 24 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 255, notices [[7, []]]
-- Sequence 255:
--   ACTOR1 (Gegeruju): scene 29 (HIDE_HOTBAR, a yield), 30 (SET_BASE | HIDE_HOTBAR | DISABLE_SKIP, a yield) -> completed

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
        play(player, 5, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR3 then
        step = 4
        play(player, 8, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR3 then
        step = 5
        play(player, 10, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR3 then
        step = 7
        play(player, 14, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR3 then
        step = 9
        play(player, 18, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 7 and BASE_ID == ACTOR1 then
        step = 11
        play(player, 22, HIDE_HOTBAR)
        return
    elseif sequence == 8 and BASE_ID == EOBJECT0 then
        step = 12
        play(player, 23, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 13
        play(player, 29, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 4 and item == ITEM2 and BASE_ID == ACTOR3 then
        step = 6
        play(player, 11, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and item == ITEM2 and BASE_ID == ACTOR3 then
        step = 8
        play(player, 15, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 6 and item == ITEM2 and BASE_ID == ACTOR3 then
        step = 10
        play(player, 19, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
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
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 3, HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 3 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 0, { 26151 })
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 5 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 6, HIDE_HOTBAR)
        return
    elseif step == 3 and scene == 6 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 1, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 8 then
        player:event_notice(EVENT_ID, 2, { 22637 })
        player:set_quest_var(EVENT_ID, 1, 0x30) -- UI8B
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 5 and scene == 10 then
    elseif step == 6 and scene == 11 then
        player:event_notice(EVENT_ID, 3, {})
        player:set_quest_var(EVENT_ID, 1, 0x20) -- UI8B
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 7 and scene == 14 then
    elseif step == 8 and scene == 15 then
        player:event_notice(EVENT_ID, 4, {})
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 6)
    elseif step == 9 and scene == 18 then
    elseif step == 10 and scene == 19 then
        player:event_notice(EVENT_ID, 5, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 7)
    elseif step == 11 and scene == 22 then
        player:event_notice(EVENT_ID, 6, {})
        player:quest_sequence(EVENT_ID, 8)
    elseif step == 12 and scene == 23 then
        after_bar = { scene = 24, flags = SET_BASE | HIDE_HOTBAR | INVINCIBLE }
        player:event_action(EVENT_ACTION_WAITING)
        return
    elseif step == 12 and scene == 24 then
        player:event_notice(EVENT_ID, 7, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 13 and scene == 29 then
        if results[1] ~= 1 then
            -- The reward window closed: the quest stays open.
            if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
                player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
            end
            player:finish_event()
            return
        end
        chosen = results[2] or 0
        play(player, 30, SET_BASE | HIDE_HOTBAR | DISABLE_SKIP, { chosen })
        return
    elseif step == 13 and scene == 30 then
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

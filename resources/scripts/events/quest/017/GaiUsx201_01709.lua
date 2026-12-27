-- Quest: Legacy of Allag
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil captures 9e8505e7 (unfinished: the client crashed) and 94d71514 (2026-12-08) (fixture tools/questkit/fixtures/1709.json):
-- Sequence 0:
--   ACTOR0 (outlandish man): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Rammbroes): scene 2 (SET_BASE | HIDE_HOTBAR | INVINCIBLE), 3 (SET_BASE | HIDE_HOTBAR | INVINCIBLE), 4 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR1 (Rammbroes): scene 6 (HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   EOBJECT0 (destination): scene 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (50), 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 9487, vars 10 11 00 00 00 80, notices [[2, [20012]]]
--   EOBJECT1 (destination): scene 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (50), 12 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 9488 -> sequence 4, vars 00 11 00 00 00 00, notices [[3, [20008]]]
-- Sequence 4:
--   ACTOR1 (Rammbroes): scene 15 (HIDE_HOTBAR, a yield), 16 (HIDE_HOTBAR) -> sequence 5, vars 00 00 00 00 00 00, notices [[4, []]]
-- Sequence 5:
--   EOBJECT2 (destination): scene 17 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (50), 18 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 9489, vars 10 11 00 00 00 80, notices [[5, [20007]]]
--   EOBJECT3 (destination): scene 21 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (50), 22 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 9490 -> sequence 255, vars 00 11 00 00 00 00, notices [[6, [20010]]]
-- The two of sequence 3 and the two of sequence 5 work in either order (`fell`); one whose enemy has fallen can't be
-- searched again. Finishing it finishes quest 1199 too (`resources/data/quests_finished_with.json`.)
-- Sequence 255:
--   ACTOR1 (Rammbroes): scene 25 (HIDE_HOTBAR, a yield), 26 (HIDE_HOTBAR, a yield) -> completed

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

-- BitFlag8: flag 1 is the top bit of UI8F, as retail sets it.
function hasFlag(player, flag)
    return (player:get_quest_var(EVENT_ID, 5) & (0x80 >> (flag - 1))) ~= 0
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
        play(player, 2, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif sequence == 2 and BASE_ID == ACTOR1 then
        step = 3
        play(player, 6, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == EOBJECT0 and not hasFlag(player, 1) then
        step = 4
        play(player, 7, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == EOBJECT1 and not hasFlag(player, 2) then
        step = 6
        play(player, 11, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR1 then
        step = 8
        play(player, 15, HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == EOBJECT2 and not hasFlag(player, 1) then
        step = 9
        play(player, 17, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == EOBJECT3 and not hasFlag(player, 2) then
        step = 11
        play(player, 21, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 13
        play(player, 25, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- One of a sequence's two has fallen: `flag` is its BitFlag8 (the client's script: the first of each pair is flag 1,
-- the second flag 2), `other` the other's. The first to fall leaves UI8A 0x10, UI8B 0x11 and its flag; the second
-- clears UI8A and the flags and moves the quest on (UI8B stays until the next sequence.) Retail's order was the
-- first of each pair, then the second; the other order isn't in a capture, and here differs only in the flag.
function fell(player, notice, text, flag, other, next_sequence)
    player:event_notice(EVENT_ID, notice, { text })
    if hasFlag(player, other) then
        player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
        player:set_quest_var(EVENT_ID, 5, 0x00) -- UI8F
        player:quest_sequence(EVENT_ID, next_sequence)
    else
        player:set_quest_var(EVENT_ID, 0, 0x10) -- UI8A
        player:set_quest_var(EVENT_ID, 1, 0x11) -- UI8B
        player:set_quest_var(EVENT_ID, 5, 0x80 >> (flag - 1)) -- UI8F
    end
end

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 3 and layout_id == ENEMY0 and not hasFlag(player, 1) then
        fell(player, 2, 20012, 1, 2, 4)
    elseif sequence == 3 and layout_id == ENEMY1 and not hasFlag(player, 2) then
        fell(player, 3, 20008, 2, 1, 4)
    elseif sequence == 5 and layout_id == ENEMY2 and not hasFlag(player, 1) then
        fell(player, 5, 20007, 1, 2, 255)
    elseif sequence == 5 and layout_id == ENEMY3 and not hasFlag(player, 2) then
        fell(player, 6, 20010, 2, 1, 255)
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
        play(player, 1, HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        play(player, 3, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 2 and scene == 3 then
        play(player, 4, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 2 and scene == 4 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 6 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 7 then
        after_bar = { scene = 8, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(50)
        return
    elseif step == 4 and scene == 8 then
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 6 and scene == 11 then
        after_bar = { scene = 12, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(50)
        return
    elseif step == 6 and scene == 12 then
        player:spawn_quest_bnpc(ENEMY1)
    elseif step == 8 and scene == 15 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 16, HIDE_HOTBAR)
        return
    elseif step == 8 and scene == 16 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 4, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 9 and scene == 17 then
        after_bar = { scene = 18, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(50)
        return
    elseif step == 9 and scene == 18 then
        player:spawn_quest_bnpc(ENEMY2)
    elseif step == 11 and scene == 21 then
        after_bar = { scene = 22, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(50)
        return
    elseif step == 11 and scene == 22 then
        player:spawn_quest_bnpc(ENEMY3)
    elseif step == 13 and scene == 25 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 26, HIDE_HOTBAR)
        return
    elseif step == 13 and scene == 26 then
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

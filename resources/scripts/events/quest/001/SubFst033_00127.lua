-- Quest: Parasite Cleave
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 0088d0dc (2026-11-30) (fixture tools/questkit/fixtures/127.json):
-- Sequence 0:
--   ACTOR0 (Gabineaux): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1, vars 00 00 00 03 00 00
-- Sequence 1:
--   EOBJECT0 (decaying tree): scene 1 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000061 on EOBJECT0 (decaying tree): scene 100 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 47, vars 11 00 00 02 00 80, notices [[0, [1, 3]]]
--   EOBJECT1 (decaying tree): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000061 on EOBJECT1 (decaying tree): scene 98 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 47, vars 21 01 00 01 00 c0, notices [[0, [2, 3]]]
--   EOBJECT2 (decaying tree): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2000061 on EOBJECT2 (decaying tree): scene 96 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 47 -> sequence 255, vars 00 00 00 00 00 00, notices [[0, [3, 3]]]
-- Sequence 255:
--   ACTOR0 (Gabineaux): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, a yield) -> completed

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
    elseif sequence == 1 and BASE_ID == EOBJECT0 then
        step = 2
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT1 then
        step = 5
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT2 then
        step = 8
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 11
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT0 then
        step = 3
        play(player, 100, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT1 then
        step = 6
        play(player, 98, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and item == ITEM0 and BASE_ID == EOBJECT2 then
        step = 9
        play(player, 96, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 1 and layout_id == ENEMY0 then
        player:event_notice(EVENT_ID, 0, { 1, 3 })
        player:set_quest_var(EVENT_ID, 0, 0x11) -- UI8A
        player:set_quest_var(EVENT_ID, 3, 0x02) -- UI8D
        player:set_quest_var(EVENT_ID, 5, 0x80) -- UI8F
    elseif sequence == 1 and layout_id == ENEMY1 then
        player:event_notice(EVENT_ID, 0, { 2, 3 })
        player:set_quest_var(EVENT_ID, 0, 0x21) -- UI8A
        player:set_quest_var(EVENT_ID, 1, 0x01) -- UI8B
        player:set_quest_var(EVENT_ID, 3, 0x01) -- UI8D
        player:set_quest_var(EVENT_ID, 5, 0xC0) -- UI8F
    elseif sequence == 1 and layout_id == ENEMY2 then
        player:event_notice(EVENT_ID, 0, { 3, 3 })
        player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:set_quest_var(EVENT_ID, 3, 0x00) -- UI8D
        player:set_quest_var(EVENT_ID, 5, 0x00) -- UI8F
        player:quest_sequence(EVENT_ID, 255)
    end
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
        player:set_quest_var(EVENT_ID, 3, 0x03) -- UI8D
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 1 then
    elseif step == 3 and scene == 100 then
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 5 and scene == 2 then
    elseif step == 6 and scene == 98 then
        player:spawn_quest_bnpc(ENEMY1)
    elseif step == 8 and scene == 3 then
    elseif step == 9 and scene == 96 then
        player:spawn_quest_bnpc(ENEMY2)
    elseif step == 11 and scene == 4 then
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

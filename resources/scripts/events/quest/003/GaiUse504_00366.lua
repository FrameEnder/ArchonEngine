-- Quest: The Rising Chorus
--
-- Transcribed by questkit from the client's quest script (the harness, 2026-12-31) and Bob's Chronofoil captures
-- b96b3828 (up to the duty, which broke off as it began) and a65853e2 (from the duty on), the same day: one run in two
-- halves (fixture tools/questkit/fixtures/366.json):
-- Sequence 0:
--   ACTOR0 (Tataru): scene 0 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, answered), 1 (the same) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR4 (Minfilia): scene 5 (SET_BASE | HIDE_HOTBAR), 6 (SET_BASE | HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR6 (Doman watch): scene 11 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 3, notices [[1, []]], content 32
-- Sequence 3:
--   The Keeper of the Lake (INSTANCEDUNGEON0) cleared, as the player leaves by its exit: sequence 4 (no notice), and
--     out at POPRANGE0 in TERRITORYTYPE0 wherever it was queued from (Bob's was from Limsa)
-- Sequence 4:
--   arriving there: scene 19 (SET_BASE | HIDE_HOTBAR | INVINCIBLE), 20 (as 19, DISABLE_SKIP too) -> sequence 5,
--     notices [[3, []]], the minion COMPANION0
-- Sequence 5:
--   ACTOR6 (Doman watch): scene 21 (HIDE_HOTBAR) -> sequence 6, notices [[4, []]]
-- Sequence 6:
--   ACTOR8 (Alphinaud): scene 25 (HIDE_HOTBAR), 26 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[5, []]],
--     moved to POPRANGE1
-- Sequence 255:
--   ACTOR11 (Alphinaud): scene 32 (HIDE_HOTBAR, answered) -> completed
-- The others' lines are in resources/data/quest_side_talks.json.

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11
-- POPRANGE0: where retail put Bob down (a65853e2), its facing the Level sheet's.
AFTER_THE_KEEPER = { x = 341.2, y = -27.7, z = -369.3 }
AFTER_THE_KEEPER_ROTATION = -1.527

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
    elseif sequence == 1 and BASE_ID == ACTOR4 then
        step = 2
        play(player, 5, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR6 then
        step = 3
        play(player, 11, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif sequence == 5 and BASE_ID == ACTOR6 then
        step = 6
        play(player, 21, HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR8 then
        step = 7
        play(player, 25, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR11 then
        step = 8
        play(player, 32, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEnterTerritory(player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 4 then
        step = 5
        play(player, 19, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    end
    player:finish_event()
end

function onDutyCleared(content_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 3 and content_id == INSTANCEDUNGEON0 then
        player:quest_sequence(EVENT_ID, 4)
        player:set_duty_exit(TERRITORYTYPE0, AFTER_THE_KEEPER, AFTER_THE_KEEPER_ROTATION)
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
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 5 then
        play(player, 6, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 6 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 11 then
        player:unlock_content(INSTANCEDUNGEON0)
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 5 and scene == 19 then
        play(player, 20, SET_BASE | HIDE_HOTBAR | INVINCIBLE | DISABLE_SKIP)
        return
    elseif step == 5 and scene == 20 then
        player:unlock_minion(COMPANION0)
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 6 and scene == 21 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 6)
    elseif step == 7 and scene == 25 then
        play(player, 26, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 7 and scene == 26 then
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 255)
        player:finish_event()
        player:move_to_pop_range(POPRANGE1, true)
        return
    elseif step == 8 and scene == 32 then
        if results[1] ~= 1 then
            -- The reward window closed (four results; a "no" before it gives none): the quest
            -- stays open.
            if #results > 2 and player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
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

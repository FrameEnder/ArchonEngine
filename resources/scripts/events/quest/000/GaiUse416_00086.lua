-- Quest: The Road Less Traveled
--
-- Written from Bob's Chronofoil captures 7c9fbc6d (a Paladin), 2541c877 (a Summoner) and 19a5a856 (a White Mage), all of
-- 2026-12-25 and the whole quest step for step the same (fixture 86 in tools/questkit/fixtures), and the client's
-- script (the harness, the same day), which says who else has something to say and when (`TALKS`.)
-- Sequence 0:   ACTOR0 offers it (scene 0, a yield: 1 when accepted), then scene 1: sequence 1.
-- Sequence 1:   ACTOR1's cutscene (scene 2, 0xF8402EFB): notice 0, sequence 2.
-- Sequence 2:   ACTOR5's cutscene (scene 6, the same flags): notice 1, sequence 255.
-- Sequence 255: ACTOR7 asks (scene 8: a No ends it with CancelEventScene and nothing moves), then his cutscene (scene
--               9) with the reward at its end, and it leaves the player at POPRANGE0, a loading screen in the same
--               zone.

CUTSCENE_FLAGS = 0xF8402EFB
OFFER_FLAGS = NO_DEFAULT_CAMERA | HIDE_HOTBAR
ZONE = 155
-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855.)
REWARD_CLOSED = 0x11

-- What everyone else says while they aren't the next step, by sequence.
TALKS = {
    [1] = { [ACTOR2] = 3, [ACTOR3] = 4, [ACTOR4] = 5 },
    [2] = { [ACTOR6] = 7 },
    [255] = { [ACTOR5] = 10, [ACTOR6] = 11 },
}

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil

function play(player, scene, flags, params)
    current_scene = scene
    player:play_scene(scene, flags, params or {})
end

-- The reward window closed: the quest stays open.
function rewardClosed(player)
    if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
        player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
    end
    player:finish_event()
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, 0, OFFER_FLAGS)
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        play(player, 2, CUTSCENE_FLAGS)
    elseif sequence == 2 and BASE_ID == ACTOR5 then
        play(player, 6, CUTSCENE_FLAGS)
    elseif sequence == 255 and BASE_ID == ACTOR7 then
        play(player, 8, HIDE_HOTBAR)
    elseif sequence ~= nil and TALKS[sequence] ~= nil and TALKS[sequence][BASE_ID] ~= nil then
        play(player, TALKS[sequence][BASE_ID], HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    if scene == 0 then
        if results[1] == 1 then
            play(player, 1, OFFER_FLAGS)
            return
        end
    elseif scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif scene == 6 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif scene == 8 then
        if player.scene_error_code ~= SCENE_CANCELLED then
            play(player, 9, CUTSCENE_FLAGS)
            return
        end
    elseif scene == 9 then
        if results[1] ~= 1 then
            rewardClosed(player)
            return
        end
        player:finish_event()
        player:change_territory_pop_range(ZONE, POPRANGE0)
        player:finish_quest(EVENT_ID, results[2] or 0)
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

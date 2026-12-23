-- Quest: The Path of the Righteous
--
-- Written from Bob's Chronofoil captures 44b21690, ae9f13ce and 7cf9b2be (2026-12-23, the whole quest in each, with
-- Snowcloak through Duty Support; the same step for step; fixtures 75, 75-ae9f13ce and 75-7cf9b2be in
-- tools/questkit/fixtures) and the client's script (the harness, the same day), which says who else has something to
-- say and when (`TALKS`.)
-- Sequence 0:   ACTOR0 offers it (scene 0, a yield: 1 when accepted), then scene 1, where the client accepts it:
--               sequence 1.
-- Sequence 1:   ACTOR1 (scene 2): notice 0, sequence 2.
-- Sequence 2:   ACTOR2's cutscene (scene 8, 0xF8406EFB): notice 1, sequence 3.
-- Sequence 3:   ACTOR5 (scene 14): INSTANCEDUNGEON0 unlocked, notice 2, sequence 4.
-- Sequence 4:   Snowcloak cleared, as the player leaves it by its exit: sequence 5 (no notice), and out at POPRANGE0 in
--               TERRITORYTYPE0 wherever it was queued from.
-- Sequence 5:   arriving there, scene 26 (0xF8406EFB): notice 4, sequence 255.
-- Sequence 255: ACTOR2 rewards it (scene 27, 1 and the optional item chosen.)

CUTSCENE_FLAGS = 0xF8406EFB

-- POPRANGE0, from the Level sheet's row and the next visit's ZoneInit (its facing from the client's first position.)
EXIT_ZONE = TERRITORYTYPE0 or 155
AFTER_SNOWCLOAK = { x = -915.0, y = 229.48, z = -9.29 }
AFTER_SNOWCLOAK_ROTATION = 1.527
-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855.)
REWARD_CLOSED = 0x11

-- What everyone else says while they aren't the next step, by sequence (the client's OnScene00003 to 32, and its
-- IsAcceptEvent for who's asked when.)
TALKS = {
    [1] = { [ACTOR2] = 3, [ACTOR3] = 4, [ACTOR0] = 5, [ACTOR4] = 6, [ACTOR5] = 7 },
    [2] = { [ACTOR1] = 9, [ACTOR3] = 10, [ACTOR0] = 11, [ACTOR4] = 12, [ACTOR5] = 13 },
    [3] = { [ACTOR2] = 15, [ACTOR1] = 16, [ACTOR3] = 17, [ACTOR0] = 18, [ACTOR4] = 19 },
    [4] = { [ACTOR2] = 20, [ACTOR1] = 21, [ACTOR3] = 22, [ACTOR0] = 23, [ACTOR4] = 24, [ACTOR5] = 25 },
    [255] = { [ACTOR0] = 28, [ACTOR4] = 29, [ACTOR5] = 30, [ACTOR1] = 31, [ACTOR3] = 32 },
}

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil

function play(player, scene, flags)
    current_scene = scene
    player:play_scene(scene, flags, {})
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, 0, HIDE_HOTBAR)
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        play(player, 2, HIDE_HOTBAR)
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        play(player, 8, CUTSCENE_FLAGS)
    elseif sequence == 3 and BASE_ID == ACTOR5 then
        play(player, 14, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR2 then
        play(player, 27, HIDE_HOTBAR)
    elseif sequence ~= nil and TALKS[sequence] ~= nil and TALKS[sequence][BASE_ID] ~= nil then
        play(player, TALKS[sequence][BASE_ID], HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

-- Snowcloak cleared (its InstanceContent ID.) Not an event of the quest's: nothing to finish.
function onDutyCleared(content_id, player)
    if player:get_quest_sequence(EVENT_ID) == 4 and content_id == INSTANCEDUNGEON0 then
        player:quest_sequence(EVENT_ID, 5)
        player:set_duty_exit(EXIT_ZONE, AFTER_SNOWCLOAK, AFTER_SNOWCLOAK_ROTATION)
    end
end

function onEnterTerritory(player)
    if player:get_quest_sequence(EVENT_ID) == 5 then
        play(player, 26, CUTSCENE_FLAGS)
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
            play(player, 1, HIDE_HOTBAR)
            return
        end
    elseif scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif scene == 8 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif scene == 14 then
        player:unlock_content(INSTANCEDUNGEON0)
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif scene == 26 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif scene == 27 then
        if results[1] == 1 then
            player:finish_event()
            player:finish_quest(EVENT_ID, results[2] or 0)
            return
        elseif player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
            -- The reward window closed: the quest stays open.
            player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
        end
    end

    player:finish_event()
end

function onYield(scene, id, results, player)
    sceneFinished(scene, results, player)
end

function onReturn(scene, results, player)
    sceneFinished(scene, results, player)
end

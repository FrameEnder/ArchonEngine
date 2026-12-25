-- Quest: The Instruments of Our Deliverance
--
-- Written from Bob's Chronofoil captures 6064cd09 (2026-12-24, a level 52 Summoner, the whole quest) and 0053823a (the
-- same day, a level 53 White Mage, from sequence 1 on), step for step the same, with the Akh Afah Amphitheatre (Hard)
-- in each (fixtures 84 and 84-0053823a in tools/questkit/fixtures), and the client's script (the harness, the same
-- day), which says who else has something to say and when (`TALKS`.)
-- Sequence 0:   ACTOR0 offers it (scene 0, a yield: 1 when accepted), then scene 1, where the client accepts it:
--               sequence 1.
-- Sequence 1:   ACTOR1 (scene 2) and his cutscene (3, 0xF8406EFB): notice 0, sequence 2.
-- Sequence 2:   ACTOR1 (scene 5): notice 1, sequence 3.
-- Sequence 3:   ACTOR3 (scene 7): INSTANCEDUNGEON0 unlocked, notice 2, sequence 4.
-- Sequence 4:   the trial cleared, as the player leaves it by its exit: sequence 5 (no notice), and out at POPRANGE0 in
--               TERRITORYTYPE0 wherever it was queued from.
-- Sequence 5:   arriving there, scene 12 (0xF8406EFB): notice 4, sequence 255.
-- Sequence 255: ACTOR2 rewards it (scene 13, 1 and the optional item chosen.)

CUTSCENE_FLAGS = 0xF8406EFB

-- POPRANGE0, from the Level sheet's row and the next visit's ZoneInit (its facing from the client's first position.)
EXIT_ZONE = TERRITORYTYPE0 or 155
AFTER_TRIAL = { x = -915.0, y = 229.48, z = -9.29 }
AFTER_TRIAL_ROTATION = 1.527
-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855.)
REWARD_CLOSED = 0x11

-- What everyone else says while they aren't the next step, by sequence (the client's OnScene00004 to 11, and its
-- IsAcceptEvent for who's asked when.)
TALKS = {
    [1] = { [ACTOR2] = 4 },
    [2] = { [ACTOR2] = 6 },
    [3] = { [ACTOR1] = 8, [ACTOR2] = 9 },
    [4] = { [ACTOR1] = 10, [ACTOR2] = 11 },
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
    elseif sequence == 2 and BASE_ID == ACTOR1 then
        play(player, 5, HIDE_HOTBAR)
    elseif sequence == 3 and BASE_ID == ACTOR3 then
        play(player, 7, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR2 then
        play(player, 13, HIDE_HOTBAR)
    elseif sequence ~= nil and TALKS[sequence] ~= nil and TALKS[sequence][BASE_ID] ~= nil then
        play(player, TALKS[sequence][BASE_ID], HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

-- The Akh Afah Amphitheatre (Hard) cleared (its InstanceContent ID.) Not an event of the quest's: nothing to finish.
function onDutyCleared(content_id, player)
    if player:get_quest_sequence(EVENT_ID) == 4 and content_id == INSTANCEDUNGEON0 then
        player:quest_sequence(EVENT_ID, 5)
        player:set_duty_exit(EXIT_ZONE, AFTER_TRIAL, AFTER_TRIAL_ROTATION)
    end
end

function onEnterTerritory(player)
    if player:get_quest_sequence(EVENT_ID) == 5 then
        play(player, 12, CUTSCENE_FLAGS)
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
        play(player, 3, CUTSCENE_FLAGS)
        return
    elseif scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif scene == 5 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif scene == 7 then
        player:unlock_content(INSTANCEDUNGEON0)
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif scene == 12 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif scene == 13 then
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

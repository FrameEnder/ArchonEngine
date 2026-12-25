-- Quest: The Reason Roaille
--
-- Written from Bob's Chronofoil captures 7c9fbc6d (a Paladin) and 2541c877 (a Summoner), the whole quest, and 5458beb9 (a
-- White Mage, from its battle on), all of 2026-12-25 and step for step the same (fixture 88 in
-- tools/questkit/fixtures), and the client's script (the harness, the same day), which says who else has something to
-- say and when (`TALKS`.)
-- Sequence 0:   ACTOR0 offers it (scene 0, a yield: 1 when accepted), then scene 1: sequence 1.
-- Sequence 1:   ACTOR1 (scene 2): notice 0, sequence 2.
-- Sequence 2:   ACTOR3 (scene 5): notice 1, sequence 3.
-- Sequence 3:   ACTOR4 asks whether to go in (scene 6, the client's quest battle window: 1 for yes): quest battle 101
--               (`content/questbattle/101.lua`) in TERRITORYTYPE0. Won: sequence 255, back where the player went in.
-- Sequence 255: ACTOR8 rewards it (scene 11), then the closing cutscene (scene 12, 0xF8406EFB, given the item chosen.)

CUTSCENE_FLAGS = 0xF8406EFB
-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855.)
REWARD_CLOSED = 0x11

-- What everyone else says while they aren't the next step, by sequence.
TALKS = {
    [1] = { [ACTOR0] = 3, [ACTOR2] = 4 },
    [3] = { [EOBJECT0] = 7, [ACTOR5] = 8, [ACTOR6] = 9, [ACTOR7] = 10 },
    [255] = { [ACTOR9] = 13 },
}

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- The optional reward picked, till the last cutscene is over.
chosen = 0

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
        play(player, 0, HIDE_HOTBAR)
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
    elseif sequence == 2 and BASE_ID == ACTOR3 then
        play(player, 5, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
    elseif sequence == 3 and BASE_ID == ACTOR4 then
        play(player, 6, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR8 then
        play(player, 11, HIDE_HOTBAR)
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
            play(player, 1, HIDE_HOTBAR)
            return
        end
    elseif scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif scene == 5 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif scene == 6 then
        if results[1] == 1 then
            player:finish_event()
            player:join_quest_battle(QUESTBATTLE0, TERRITORYTYPE0)
            return
        end
    elseif scene == 11 then
        if results[1] ~= 1 then
            rewardClosed(player)
            return
        end
        chosen = results[2] or 0
        play(player, 12, CUTSCENE_FLAGS, { chosen })
        return
    elseif scene == 12 then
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

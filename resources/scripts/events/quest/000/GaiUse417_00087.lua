-- Quest: Eyes Unclouded
--
-- Written from Bob's Chronofoil captures 7c9fbc6d (a Paladin), 2541c877 (a Summoner) and 19a5a856 (a White Mage), all of
-- 2026-12-25 and the whole quest step for step the same (fixture 87 in tools/questkit/fixtures), and the client's
-- script (the harness, the same day.)
-- Sequence 0:   ACTOR0 offers it (scene 0, a yield: 1 when accepted), then scene 1: sequence 255.
-- Sequence 255: ACTOR1's cutscene (scene 2, 0xF8402EFB), then the reward (scene 3.) ACTOR0 has a line (scene 4.)

CUTSCENE_FLAGS = 0xF8402EFB
-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855.)
REWARD_CLOSED = 0x11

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
        play(player, 0, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        play(player, 2, CUTSCENE_FLAGS)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, 4, HIDE_HOTBAR)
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
        player:quest_sequence(EVENT_ID, 255)
    elseif scene == 2 then
        play(player, 3, HIDE_HOTBAR)
        return
    elseif scene == 3 then
        if results[1] ~= 1 then
            rewardClosed(player)
            return
        end
        player:finish_event()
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

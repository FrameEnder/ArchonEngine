-- Quest: Let Us Cling Together
--
-- Written from Bob's Chronofoil captures 5458beb9 (a White Mage), 7c9fbc6d (a Paladin) and 2541c877 (a Summoner), all of
-- 2026-12-25 and the whole quest step for step the same (fixture 89 in tools/questkit/fixtures), and the client's
-- script (the harness, the same day.)
-- Sequence 0:   ACTOR0 offers it (scene 0, a yield: 1 when accepted), then scene 1: sequence 255. ACTOR1 beside them
--               has a line until then (scene 2.)
-- Sequence 255: ACTOR2's cutscene (scene 3, 0xF8402EFB), the reward (scene 4), then the closing cutscene (scene 5, the
--               same flags, given the item chosen.)

CUTSCENE_FLAGS = 0xF8402EFB
OFFER_FLAGS = NO_DEFAULT_CAMERA | HIDE_HOTBAR
-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855.)
REWARD_CLOSED = 0x11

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
        play(player, 0, OFFER_FLAGS)
    elseif sequence == nil and BASE_ID == ACTOR1 then
        play(player, 2, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR2 then
        play(player, 3, CUTSCENE_FLAGS)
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
        player:quest_sequence(EVENT_ID, 255)
    elseif scene == 3 then
        play(player, 4, HIDE_HOTBAR)
        return
    elseif scene == 4 then
        if results[1] ~= 1 then
            rewardClosed(player)
            return
        end
        chosen = results[2] or 0
        play(player, 5, CUTSCENE_FLAGS, { chosen })
        return
    elseif scene == 5 then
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

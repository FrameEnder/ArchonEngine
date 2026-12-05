-- Quest: Forging the Spirit (Central Thanalan)
--
-- Checked against the client's quest script (kawari-questdump, 2026-12-05) and Bob's Chronofoil capture abdc2c14
-- (2026-12-05, the whole quest; its fixture is tools/questkit/fixtures/638.json).
-- Sequence 0:   ACTOR0 (1001426) offers it (scene 0, a yield returning 1 when accepted: the client's QuestOffer, its
--               talk and QuestAccepted are all in that one scene); retail went straight to sequence 255 from there,
--               with no notice.
-- Sequence 255: ACTOR0 again: scene 1, a yield returning the client's QuestReward (1, and the item chosen: none to
--               choose here). The reward (three of item 5594) and the unlock (the sheet's GeneralActionReward 14,
--               the script's LOC_GENERAL_ACTION, Materia Extraction: retail's ActorControlSelf 41 [13, 1], its
--               UnlockLink) are the sheet's, given by finish_quest. The client shows the unlock itself in that scene
--               (LearningAction, ScreenImage UNLOCK_IMAGE_MATERIA, HowTo HOW_TO_01 97: its ClientTrigger 306 [97]
--               as the scene ended.)
-- The client has only these two scenes.

SCENE_OFFER = 0
SCENE_REWARD = 1

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil

function play(player, scene, flags)
    current_scene = scene
    player:play_scene(scene, flags, {})
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, SCENE_OFFER, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, SCENE_REWARD, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    if scene == SCENE_OFFER then
        if results[1] == 1 then
            player:accept_quest(EVENT_ID)
            player:quest_sequence(EVENT_ID, 255)
        end
    elseif scene == SCENE_REWARD then
        if results[1] == 1 then
            player:finish_quest(EVENT_ID, results[2])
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

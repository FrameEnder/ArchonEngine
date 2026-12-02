-- Quest: Soothing the Savage Siren
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 94c18fec (2026-12-02, game 2026.11.25) (fixture tools/questkit/fixtures/662.json):
-- Sequence 0:
--   ACTOR0 (O'kalkaya): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Rhoswen): scene 2 (HIDE_HOTBAR)
--   emote 19 on ACTOR1 (Rhoswen): scene 3 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR1 (Rhoswen): scene 5 (HIDE_HOTBAR)
--   emote 49 on ACTOR1 (Rhoswen): scene 6 (HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   ACTOR1 (Rhoswen): scene 8 (HIDE_HOTBAR)
--   emote 34 on ACTOR1 (Rhoswen): scene 9 (HIDE_HOTBAR) -> sequence 255, notices [[2, []]]
-- Sequence 255:
--   ACTOR0 (O'kalkaya): scene 11 (HIDE_HOTBAR, a yield) -> completed

-- By hand (2026-12-02): ACTOR1's answer to an emote other than the sequence's, by sequence.
WRONG_EMOTE_SCENES = { [1] = 4, [2] = 7, [3] = 10 }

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
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR1 then
        step = 4
        play(player, 5, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR1 then
        step = 6
        play(player, 8, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 8
        play(player, 11, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEmote(emote, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 1 and emote == 19 and BASE_ID == ACTOR1 then
        step = 3
        play(player, 3, HIDE_HOTBAR)
        return
    elseif sequence == 2 and emote == 49 and BASE_ID == ACTOR1 then
        step = 5
        play(player, 6, HIDE_HOTBAR)
        return
    elseif sequence == 3 and emote == 34 and BASE_ID == ACTOR1 then
        step = 7
        play(player, 9, HIDE_HOTBAR)
        return
    elseif WRONG_EMOTE_SCENES[sequence] ~= nil and BASE_ID == ACTOR1 then
        -- Any other emote: her line for it, and nothing changes (the client's scenes 4, 7 and 10, one line each, after
        -- each sequence's talk and right emote; not seen on retail.)
        play(player, WRONG_EMOTE_SCENES[sequence], HIDE_HOTBAR)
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
    elseif step == 3 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 4 and scene == 5 then
    elseif step == 5 and scene == 6 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 6 and scene == 8 then
    elseif step == 7 and scene == 9 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 8 and scene == 11 then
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

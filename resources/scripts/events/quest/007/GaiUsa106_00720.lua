-- Quest: Sylph Says
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture c55dbc93 (2026-12-26) (fixture tools/questkit/fixtures/720.json):
-- Sequence 0:
--   ACTOR0 (Laxio): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   emote 28 on ACTOR0 (Laxio): scene 3 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   emote 44 on ACTOR0 (Laxio): scene 6 (HIDE_HOTBAR) -> sequence 255, notices [[1, []]]
-- Sequence 255:
--   emote 29 on ACTOR0 (Laxio): scene 9 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: in each sequence a scene for a talk, one for the emote he wants
-- and one for any other; the talk's and the wrong emote's weren't seen on retail.
TALKS = { [1] = 2, [2] = 5, [255] = 8 }
WRONG_EMOTES = { [1] = 4, [2] = 7, [255] = 10 }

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
    elseif sequence ~= nil and TALKS[sequence] ~= nil and BASE_ID == ACTOR0 then
        play(player, TALKS[sequence], HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEmote(emote, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 1 and emote == 28 and BASE_ID == ACTOR0 then
        step = 2
        play(player, 3, HIDE_HOTBAR)
        return
    elseif sequence == 2 and emote == 44 and BASE_ID == ACTOR0 then
        step = 3
        play(player, 6, HIDE_HOTBAR)
        return
    elseif sequence == 255 and emote == 29 and BASE_ID == ACTOR0 then
        step = 4
        play(player, 9, HIDE_HOTBAR)
        return
    elseif sequence ~= nil and WRONG_EMOTES[sequence] ~= nil and BASE_ID == ACTOR0 then
        play(player, WRONG_EMOTES[sequence], HIDE_HOTBAR)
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
    elseif step == 2 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 6 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 4 and scene == 9 then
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

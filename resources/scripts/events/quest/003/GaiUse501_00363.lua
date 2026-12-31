-- Quest: Good Intentions
--
-- Transcribed by questkit from the client's quest script (kawari-questdump, 2026-12-31) and Bob's Chronofoil captures
-- 837181a7, fd5c5ef8 and e3667b09 (2026-12-31, the whole quest each: a White Mage, a Paladin and a Summoner; fixtures
-- tools/questkit/fixtures/363.json, 363-fd5c5ef8.json and 363-e3667b09.json), the same in all three:
-- Sequence 0:
--   ACTOR0 (Minfilia): scene 0 (HIDE_HOTBAR, answered), 1 (SET_BASE | HIDE_HOTBAR) -> accepted, sequence 1; the player
--     is put back where they stood to talk to her (retail's PrepareZoning to the same territory, then ActorSetPos with
--     the layer filter 110425, at the very spot in all three), which brings the next people into the Rising Stones
-- Sequence 1:
--   ACTOR2 (Riol): scene 3 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[0, []]]
-- Sequence 255:
--   ACTOR4 (Ilberd): scene 6 (HIDE_HOTBAR, answered) -> completed
-- The others' lines are in resources/data/quest_side_talks.json.

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11
-- Where the opening cutscene leaves the player.
RISING_STONES = 351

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
    elseif sequence == 1 and BASE_ID == ACTOR2 then
        step = 2
        play(player, 3, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR4 then
        step = 3
        play(player, 6, HIDE_HOTBAR)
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
        play(player, 1, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
        player:finish_event()
        local stood = player.position
        player:change_territory(RISING_STONES, { x = stood.x, y = stood.y, z = stood.z }, player.rotation)
        return
    elseif step == 2 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 3 and scene == 6 then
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

-- Quest: The Wealth of Nations
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 2e60b331 (2026-12-25) (fixture tools/questkit/fixtures/395.json):
-- Sequence 0:
--   ACTOR0 (Landebert): scene 0 (HIDE_HOTBAR, answered) -> accepted, sequence 255, vars 00 10 00 00 00 00
-- Sequence 255:
--   ACTOR1 (Syntgoht): scene 1 (HIDE_HOTBAR, answered), 100 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-25): the client's scene for a trade window that was closed (SEQ_1_ACTOR1_NPCTRADENO), empty; not seen on
-- retail.
SCENE_TRADE_CLOSED = SEQ_1_ACTOR1_NPCTRADENO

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
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 1, HIDE_HOTBAR)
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
        player:accept_quest(EVENT_ID)
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 2 and scene == 1 then
        if results[1] ~= 1 then
            play(player, SCENE_TRADE_CLOSED, HIDE_HOTBAR)
            return
        end
        play(player, 100, HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 100 then
        if results[1] ~= 1 then
            -- The reward window closed: the quest stays open.
            if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
                player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
            end
            player:finish_event()
            return
        end
        chosen = results[2] or 0
        player:npc_trade_taken()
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

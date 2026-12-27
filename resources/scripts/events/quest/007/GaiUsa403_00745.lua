-- Quest: The Blood Price
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture c55dbc93 (2026-12-26) (fixture tools/questkit/fixtures/745.json):
-- Sequence 0:
--   ACTOR0 (Knolexia): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 30 00 00 00 00
-- Sequence 1:
--   key item 2000597 on ENEMY0 (Tyrant), vars 00 21 00 00 00 00, notices [[0, [1, 3, 20641]]]
--   key item 2000597 on ENEMY0 (Tyrant), vars 00 12 00 00 00 00, notices [[0, [2, 3, 20641]]]
--   key item 2000597 on ENEMY0 (Tyrant) -> sequence 255, vars 00 03 00 00 00 00, notices [[0, [3, 3, 20641]]]
-- Sequence 255:
--   ACTOR0 (Knolexia): scene 2 (HIDE_HOTBAR, answered), 3 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26): ITEM0 used on an ENEMY0 that isn't weakened enough does nothing but say so (LogMessage 515,
-- no arguments); on one that is, it's taken (`resources/data/event_item_effects.json`'s `works_below`), ITEM0
-- (UI8BH) goes down and ITEM1 (UI8BL) up.
TOTAL = 3
LOG_NO_EFFECT = 515
-- The key item's icon the notices carried on retail.
ITEM1_ICON = 20641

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
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 5
        play(player, 2, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventItem(item, target, player, worked)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence ~= 1 or item ~= ITEM0 or BASE_ID ~= ENEMY0 then
        player:finish_event()
        return
    end
    if not worked then
        player:event_log_message(EVENT_ID, LOG_NO_EFFECT, {})
        player:finish_event()
        return
    end

    local held = (player:get_quest_var(EVENT_ID, 1) & 0x0F) + 1
    player:event_notice(EVENT_ID, 0, { held, TOTAL, ITEM1_ICON })
    player:set_quest_var(EVENT_ID, 1, ((TOTAL - held) << 4) | held)
    if held >= TOTAL then
        player:quest_sequence(EVENT_ID, 255)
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
        player:set_quest_var(EVENT_ID, 1, 0x30) -- UI8B
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 5 and scene == 2 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 3, HIDE_HOTBAR)
        return
    elseif step == 5 and scene == 3 then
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

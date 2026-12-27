-- Quest: Strangers in the Wood
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 811cb228 (2026-12-26) (fixture tools/questkit/fixtures/5490.json):
-- Sequence 0:
--   ACTOR0 (excited adventurer): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT0 (destination): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENTACTION0), 3 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 2, notices [[0, []]], zone 148
-- Sequence 2:
--   ACTOR1 (mysterious Miqo'te): scene 5 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 3, vars 00 10 00 00 00 00, notices [[1, [25159]]]
-- Sequence 3:
--   ACTOR3 (Cu Sith): scene 8 (HIDE_HOTBAR, answered), 9 (HIDE_HOTBAR) -> sequence 4, vars 00 00 00 00 00 00, notices [[2, []]]
-- Sequence 4:
--   emote 105 on ACTOR3 (Cu Sith): scene 13 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), 14 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 255, notices [[3, []]]
-- Sequence 255:
--   ACTOR4 (J'yhuh Tia): scene 18 (SET_BASE | HIDE_HOTBAR | INVINCIBLE, answered) -> completed

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- Which step of the quest this event is (the sequence notes above), the scene after a progress bar, and the reward
-- the player picked (the scenes after it show it.)
step = nil
after_bar = nil
chosen = 0

-- By hand (2026-12-26): what the others say, by sequence, from the client's script and the Quest sheet's listeners
-- (its scenes are in the listeners' order; docs/src/fork/quests.md, Side talk). Not in the recording: HIDE_HOTBAR, as
-- retail's other lines of this kind.
SIDE_TALKS = {
    [1] = { [ACTOR0] = 4 },
    [2] = { [ACTOR2] = 6, [ACTOR3] = 7 },
    [3] = { [ACTOR4] = 10, [ACTOR2] = 11 },
    [4] = { [ACTOR3] = 12, [ACTOR4] = 16, [ACTOR2] = 17 },
    [255] = { [ACTOR2] = 19, [ACTOR5] = 20 },
}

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
    elseif sequence == 1 and BASE_ID == EOBJECT0 then
        step = 2
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR1 then
        step = 3
        play(player, 5, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif sequence == 3 and BASE_ID == ACTOR3 then
        step = 4
        play(player, 8, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR4 then
        step = 6
        play(player, 18, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    end
    local line = (SIDE_TALKS[sequence] or {})[BASE_ID]
    if line ~= nil then
        play(player, line, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEmote(emote, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 4 and emote == EMOTE0 and BASE_ID == ACTOR3 then
        step = 5
        play(player, 13, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR3 then
        -- By hand: any other emote (the client's scene 15 says which it waits for.)
        play(player, 15, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventActionCast(player)
    if after_bar ~= nil then
        local scene = after_bar
        after_bar = nil
        play(player, scene.scene, scene.flags)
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
        after_bar = { scene = 3, flags = SET_BASE | HIDE_HOTBAR | INVINCIBLE }
        player:event_action(EVENTACTION0)
        return
    elseif step == 2 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
        player:finish_event()
        player:move_to_pop_range(POPRANGE0, true)
        return
    elseif step == 3 and scene == 5 then
        player:event_notice(EVENT_ID, 1, { 25159 })
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 8 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 9, HIDE_HOTBAR)
        return
    elseif step == 4 and scene == 9 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 2, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 5 and scene == 13 then
        play(player, 14, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 5 and scene == 14 then
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 6 and scene == 18 then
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

-- Quest: Deduce, Reuse, Recycle
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and scenes and effects from Bob's Chronofoil capture of 2026-11-16 (fixture tools/questkit/fixtures/862.json):
-- Sequence 0:
--   ACTOR0 (Swygrael): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   EOBJECT0 (velociraptor claw): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 01 00 00 80 00, notices [[0, [1, 3, 22301]]]
--   EOBJECT3 (serrated arrowhead): scene 14 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 15 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 11 10 00 80 40, notices [[1, [1, 3, 27241]]]
--   EOBJECT4 (serrated arrowhead): scene 16 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 17 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 21 20 00 80 60, notices [[1, [2, 3, 27241]]]
--   EOBJECT1 (velociraptor claw): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 02 22 20 00 c0 60, notices [[0, [2, 3, 22301]]]
--   EOBJECT2 (velociraptor claw): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 13 23 20 00 e0 60, notices [[0, [3, 3, 22301]]]
--   EOBJECT5 (serrated arrowhead): scene 18 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 19 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, vars 00 33 00 00 00 00, notices [[1, [3, 3, 27241]]]
-- Sequence 255:
--   ACTOR0 (Swygrael): scene 20 (HIDE_HOTBAR, a yield), 21 (HIDE_HOTBAR, a yield) -> completed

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

-- By hand (2026-12-02): the three claws and the three arrowheads, each kind and each object in any order. The
-- transcription set every variable to what the recorded order gave it (retail's values, the fixture's); these rules
-- give the same values for that order. Each kind: its notice and the icon it shows, its counter and where its items
-- are kept (byte, high nibble), and the byte its objects' flags are in with the first object's bit (retail: the
-- claws' in UI8E from 0x80, the arrowheads' in UI8F from 0x40; the third arrowhead's wasn't seen, the quest moving on
-- with it.) A kind's third: UI8AH counts the kinds done; both: sequence 255 with only the items (UI8B) kept.
CLAWS = { notice = 0, icon = 22301, count = { 0, false }, items = { 1, false }, flags = 4, first = 0x80 }
ARROWHEADS = { notice = 1, icon = 27241, count = { 2, true }, items = { 1, true }, flags = 5, first = 0x40 }
EACH = 3

function getVar(player, byte, high)
    local value = player:get_quest_var(EVENT_ID, byte)
    if high then
        return value >> 4
    end
    return value & 0x0F
end

function setVar(player, byte, high, nibble)
    local value = player:get_quest_var(EVENT_ID, byte)
    if high then
        value = (value & 0x0F) | (nibble << 4)
    else
        value = (value & 0xF0) | nibble
    end
    player:set_quest_var(EVENT_ID, byte, value)
end

function found(player, kind, index)
    return (player:get_quest_var(EVENT_ID, kind.flags) & (kind.first >> (index - 1))) ~= 0
end

function collected(player, kind, index)
    local count = getVar(player, kind.count[1], kind.count[2]) + 1
    player:event_notice(EVENT_ID, kind.notice, { count, EACH, kind.icon })
    setVar(player, kind.items[1], kind.items[2], count)
    if count >= EACH and getVar(player, 0, true) >= 1 then
        -- The other kind was done already: only the items stay.
        for _, byte in ipairs({ 0, 2, 3, 4, 5 }) do
            if player:get_quest_var(EVENT_ID, byte) ~= 0 then
                player:set_quest_var(EVENT_ID, byte, 0)
            end
        end
        player:quest_sequence(EVENT_ID, 255)
        return
    end
    setVar(player, kind.count[1], kind.count[2], count)
    player:set_quest_var(EVENT_ID, kind.flags, player:get_quest_var(EVENT_ID, kind.flags) | (kind.first >> (index - 1)))
    if count >= EACH then
        setVar(player, 0, true, getVar(player, 0, true) + 1) -- UI8AH: the kinds done
    end
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT0 and not found(player, CLAWS, 1) then
        step = 2
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT3 and not found(player, ARROWHEADS, 1) then
        step = 3
        play(player, 14, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT4 and not found(player, ARROWHEADS, 2) then
        step = 4
        play(player, 16, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT1 and not found(player, CLAWS, 2) then
        step = 5
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT2 and not found(player, CLAWS, 3) then
        step = 6
        play(player, 6, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == EOBJECT5 and not found(player, ARROWHEADS, 3) then
        step = 7
        play(player, 18, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 8
        play(player, 20, HIDE_HOTBAR)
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
        after_bar = { scene = 3, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 2 and scene == 3 then
        collected(player, CLAWS, 1)
    elseif step == 3 and scene == 14 then
        after_bar = { scene = 15, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 3 and scene == 15 then
        collected(player, ARROWHEADS, 1)
    elseif step == 4 and scene == 16 then
        after_bar = { scene = 17, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 4 and scene == 17 then
        collected(player, ARROWHEADS, 2)
    elseif step == 5 and scene == 4 then
        after_bar = { scene = 5, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 5 and scene == 5 then
        collected(player, CLAWS, 2)
    elseif step == 6 and scene == 6 then
        after_bar = { scene = 7, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 6 and scene == 7 then
        collected(player, CLAWS, 3)
    elseif step == 7 and scene == 18 then
        after_bar = { scene = 19, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 7 and scene == 19 then
        collected(player, ARROWHEADS, 3)
    elseif step == 8 and scene == 20 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 21, HIDE_HOTBAR)
        return
    elseif step == 8 and scene == 21 then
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

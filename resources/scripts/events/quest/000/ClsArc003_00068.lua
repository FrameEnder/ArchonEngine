-- Quest: Violators Will Be Shot
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 18cc0a29 (2026-12-09) (fixture tools/questkit/fixtures/68.json):
-- Sequence 0:
--   ACTOR0 (Luciane): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Silvairre): scene 1 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   action ACTION0 on EOBJECT3 (archery butt): scene 12 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 00 00 00 00 10, notices [[1, [1, 6]]]
--   action ACTION0 on EOBJECT2 (archery butt): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 02 00 00 00 00 30, notices [[1, [2, 6]]]
--   action ACTION0 on EOBJECT4 (archery butt): scene 15 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 03 00 00 00 00 38, notices [[1, [3, 6]]]
--   action ACTION0 on EOBJECT1 (archery butt): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 04 00 00 00 00 78, notices [[1, [4, 6]]]
--   action ACTION0 on EOBJECT6 (archery butt): scene 21 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 05 00 00 00 00 7a, notices [[1, [5, 6]]]
--   action ACTION0 on EOBJECT5 (archery butt): scene 18 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, vars 00 00 00 00 00 00, notices [[1, [6, 6]]]
-- Sequence 3:
--   ACTOR1 (Silvairre): scene 26 (HIDE_HOTBAR) -> sequence 4, notices [[2, []]]
-- Sequence 4:
--   EOBJECT8 (destination): scene 27 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_WAITING2_MIDDLE), 28 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, a yield), into the quest battle, zone 228
-- Sequence 5:
--   ACTOR1 (Silvairre): scene 30 (HIDE_HOTBAR) -> sequence 255, notices [[4, []]]
-- Sequence 255:
--   ACTOR0 (Luciane): scene 31 (SET_BASE | HIDE_HOTBAR, a yield) -> completed
-- The 6 actions used of sequence 2 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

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

-- Quest variables: UI8A..F are bytes 0..5, H is the high nibble and L the low one.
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

-- BitFlag8: flag 1 is the top bit of UI8F, as retail sets it.
function hasFlag(player, flag)
    return (player:get_quest_var(EVENT_ID, 5) & (0x80 >> (flag - 1))) ~= 0
end

function setFlag(player, flag)
    player:set_quest_var(EVENT_ID, 5, player:get_quest_var(EVENT_ID, 5) | (0x80 >> (flag - 1)))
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
        play(player, 1, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR1 then
        step = 9
        play(player, 26, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == EOBJECT8 then
        step = 10
        play(player, 27, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR1 then
        step = 11
        play(player, 30, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 12
        play(player, 31, SET_BASE | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The archery butts (EOBJECT0-7): any 6 of the eight, each once, with ACTION0. A butt's scene is 3 + 3n for
-- EOBJECTn (the middle of its three; the others weren't seen), UI8AL counts them for the todo (notice 1), and each
-- sets its BitFlag8, EOBJECTn's flag n + 1 (retail's, Bob's Chronofoil capture 18cc0a29 of 2026-12-09); the last
-- clears the variables and moves the quest to sequence 3. Retail's run shot them in one order, which the
-- transcription had fixed.
BUTTS = { EOBJECT0, EOBJECT1, EOBJECT2, EOBJECT3, EOBJECT4, EOBJECT5, EOBJECT6, EOBJECT7 }
BUTT_SEQUENCE = 2
BUTT_FIRST_SCENE = 3
BUTT_NOTICE = 1
BUTTS_NEEDED = 6
AFTER_BUTTS = 3
shooting = nil

function onActionResult(action_id, target, player)
    step = nil
    shooting = nil
    if player:get_quest_sequence(EVENT_ID) == BUTT_SEQUENCE and action_id == ACTION0 then
        for n, butt in ipairs(BUTTS) do
            if BASE_ID == butt and not hasFlag(player, n) then
                shooting = n
                play(player, BUTT_FIRST_SCENE + 3 * (n - 1), NO_DEFAULT_CAMERA | HIDE_HOTBAR)
                return
            end
        end
    end
    player:finish_event()
end

function shot(player, n)
    local count = getVar(player, 0, false) + 1
    player:event_notice(EVENT_ID, BUTT_NOTICE, { count, BUTTS_NEEDED })
    if count >= BUTTS_NEEDED then
        for byte = 0, 5 do
            player:set_quest_var(EVENT_ID, byte, 0)
        end
        player:quest_sequence(EVENT_ID, AFTER_BUTTS)
    else
        setVar(player, 0, false, count)
        setFlag(player, n)
    end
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

    if shooting ~= nil and scene == BUTT_FIRST_SCENE + 3 * (shooting - 1) then
        local n = shooting
        shooting = nil
        shot(player, n)
    elseif step == 1 and scene == 0 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 1 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 9 and scene == 26 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 10 and scene == 27 then
        after_bar = { scene = 28, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_WAITING2_MIDDLE)
        return
    elseif step == 10 and scene == 28 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        player:finish_event()
        player:join_quest_battle(QUESTBATTLE0, TERRITORYTYPE0)
        return
    elseif step == 11 and scene == 30 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 12 and scene == 31 then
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

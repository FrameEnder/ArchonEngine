-- Quest: School of Hard Nocks
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 18cc0a29 (2026-12-09) (fixture tools/questkit/fixtures/67.json):
-- Sequence 0:
--   ACTOR0 (Luciane): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Leih Aliapoh): scene 1 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   action ACTION0 on EOBJECT6 (archery butt): scene 21 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 01 00 00 00 00 02, notices [[1, [1, 6]]]
--   action ACTION0 on EOBJECT5 (archery butt): scene 18 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 02 00 00 00 00 06, notices [[1, [2, 6]]]
--   action ACTION0 on EOBJECT4 (archery butt): scene 15 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 03 00 00 00 00 0e, notices [[1, [3, 6]]]
--   action ACTION0 on EOBJECT3 (archery butt): scene 12 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 04 00 00 00 00 1e, notices [[1, [4, 6]]]
--   action ACTION0 on EOBJECT2 (archery butt): scene 9 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 05 00 00 00 00 3e, notices [[1, [5, 6]]]
--   action ACTION0 on EOBJECT1 (archery butt): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, vars 00 00 00 00 00 00, notices [[1, [6, 6]]]
-- Sequence 3:
--   ACTOR1 (Leih Aliapoh): scene 26 (HIDE_HOTBAR) -> sequence 4, notices [[2, []]]
-- Sequence 4:
--   defeating ENEMY0, vars 01 00 00 00 00 00, notices [[3, [1, 8]]]
--   defeating ENEMY0, vars 02 00 00 00 00 00, notices [[3, [2, 8]]]
--   defeating ENEMY0, vars 03 00 00 00 00 00, notices [[3, [3, 8]]]
--   defeating ENEMY0, vars 04 00 00 00 00 00, notices [[3, [4, 8]]]
--   defeating ENEMY0, vars 05 00 00 00 00 00, notices [[3, [5, 8]]]
--   defeating ENEMY0, vars 06 00 00 00 00 00, notices [[3, [6, 8]]]
--   defeating ENEMY0, vars 07 00 00 00 00 00, notices [[3, [7, 8]]]
--   defeating ENEMY0, vars 18 00 00 00 00 00, notices [[3, [8, 8]]]
--   defeating ENEMY1, vars 18 10 00 00 00 00, notices [[4, [1, 8]]]
--   defeating ENEMY1, vars 18 20 00 00 00 00, notices [[4, [2, 8]]]
--   defeating ENEMY1, vars 18 30 00 00 00 00, notices [[4, [3, 8]]]
--   defeating ENEMY1, vars 18 40 00 00 00 00, notices [[4, [4, 8]]]
--   defeating ENEMY1, vars 18 50 00 00 00 00, notices [[4, [5, 8]]]
--   defeating ENEMY1, vars 18 60 00 00 00 00, notices [[4, [6, 8]]]
--   defeating ENEMY1, vars 18 70 00 00 00 00, notices [[4, [7, 8]]]
--   defeating ENEMY1 -> sequence 5, vars 00 00 00 00 00 00, notices [[4, [8, 8]]]
-- Sequence 5:
--   ACTOR1 (Leih Aliapoh): scene 29 (HIDE_HOTBAR) -> sequence 255, notices [[5, []]]
-- Sequence 255:
--   ACTOR0 (Luciane): scene 30 (SET_BASE | HIDE_HOTBAR | DISABLE_SKIP, a yield) -> completed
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
    elseif sequence == 5 and BASE_ID == ACTOR1 then
        step = 26
        play(player, 29, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 27
        play(player, 30, SET_BASE | HIDE_HOTBAR | DISABLE_SKIP)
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

-- Sequence 4's kills, in any order (retail's run took them a kind at a time, which the transcription had
-- fixed): each kind's counter (its variable nibble), notice and how many; UI8AH counts the kinds done, and the last
-- clears the variables and moves the quest to sequence 5 (as Way of the Gladiator's, 253).
KILL_SEQUENCE = 4
AFTER_KILLS = 5
COUNTERS = {
    { enemy = "ENEMY0", byte = 0, high = false, notice = 3, needed = 8 }, -- UI8AL
    { enemy = "ENEMY1", byte = 1, high = true, notice = 4, needed = 8 }, -- UI8BH
}

function onBNpcKill(base_id, layout_id, player)
    if player:get_quest_sequence(EVENT_ID) ~= KILL_SEQUENCE then
        return
    end
    for _, counter in ipairs(COUNTERS) do
        if base_id == _G[counter.enemy] then
            local count = getVar(player, counter.byte, counter.high)
            if count >= counter.needed then
                return
            end
            count = count + 1
            setVar(player, counter.byte, counter.high, count)
            player:event_notice(EVENT_ID, counter.notice, { count, counter.needed })
            if count == counter.needed then
                local done = getVar(player, 0, true) + 1
                if done == #COUNTERS then
                    for byte = 0, 5 do
                        player:set_quest_var(EVENT_ID, byte, 0)
                    end
                    player:quest_sequence(EVENT_ID, AFTER_KILLS)
                else
                    setVar(player, 0, true, done)
                end
            end
            return
        end
    end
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
    elseif step == 26 and scene == 29 then
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 27 and scene == 30 then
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

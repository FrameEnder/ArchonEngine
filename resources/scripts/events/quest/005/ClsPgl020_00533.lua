-- Quest: Way of the Pugilist
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 01779132 (2026-12-09) (fixture tools/questkit/fixtures/533.json):
-- Sequence 0:
--   ACTOR0 (Gagaruna): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Hamon): scene 2 (SET_BASE | HIDE_HOTBAR | DISABLE_SKIP, a yield) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   defeating ENEMY0, vars 01 00 00 00 00 00, notices [[1, [1, 3]]]
--   defeating ENEMY0, vars 02 00 00 00 00 00, notices [[1, [2, 3]]]
--   defeating ENEMY0, vars 13 00 00 00 00 00, notices [[1, [3, 3]]]
--   defeating ENEMY1, vars 13 10 00 00 00 00, notices [[2, [1, 3]]]
--   defeating ENEMY1, vars 13 20 00 00 00 00, notices [[2, [2, 3]]]
--   defeating ENEMY1, vars 23 30 00 00 00 00, notices [[2, [3, 3]]]
--   defeating ENEMY2, vars 23 31 00 00 00 00, notices [[3, [1, 3]]]
--   defeating ENEMY2, vars 23 32 00 00 00 00, notices [[3, [2, 3]]]
--   defeating ENEMY2 -> sequence 255, vars 00 00 00 00 00 00, notices [[3, [3, 3]]]
-- Sequence 255:
--   ACTOR1 (Hamon): scene 3 (HIDE_HOTBAR), 4 (HIDE_HOTBAR, a yield) -> completed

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
        play(player, 2, SET_BASE | HIDE_HOTBAR | DISABLE_SKIP)
        return
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 12
        play(player, 3, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end


-- Quest variables: UI8A..F are bytes 0..5, H is the high nibble and L the low one.
function getVar(player, byte, high)
    local value = player:get_quest_var(EVENT_ID, byte)
    if high then
        return (value >> 4) & 0x0F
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

-- Sequence 2's kills, in any order (retail's run took them a kind at a time, which the transcription had
-- fixed): each kind's counter (its variable nibble), notice and how many; UI8AH counts the kinds done, and the last
-- clears the variables and moves the quest to sequence 255 (as Way of the Archer's and Way of the Gladiator's).
KILL_SEQUENCE = 2
AFTER_KILLS = 255
COUNTERS = {
    { enemy = "ENEMY0", byte = 0, high = false, notice = 1, needed = 3 }, -- UI8AL
    { enemy = "ENEMY1", byte = 1, high = true, notice = 2, needed = 3 }, -- UI8BH
    { enemy = "ENEMY2", byte = 1, high = false, notice = 3, needed = 3 }, -- UI8BL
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
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 12 and scene == 3 then
        play(player, 4, HIDE_HOTBAR)
        return
    elseif step == 12 and scene == 4 then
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

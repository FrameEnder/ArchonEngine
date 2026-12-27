-- Quest: Stabbers in Yer Fambles
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture e0ec7ded (2026-12-27, game 2026.11.25) (fixture tools/questkit/fixtures/104.json):
-- Sequence 0:
--   ACTOR0 (Jacke): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   defeating ENEMY1, vars 01 00 00 00 00 00, notices [[1, [1, 3]]]
--   defeating ENEMY1, vars 02 00 00 00 00 00, notices [[1, [2, 3]]]
--   defeating ENEMY1, vars 13 00 00 00 00 00, notices [[1, [3, 3]]]
--   defeating ENEMY0, vars 13 01 00 00 00 00, notices [[0, [1, 3]]]
--   defeating ENEMY0, vars 13 02 00 00 00 00, notices [[0, [2, 3]]]
--   defeating ENEMY0, vars 23 03 00 00 00 00, notices [[0, [3, 3]]]
--   defeating ENEMY2, vars 23 13 00 00 00 00, notices [[2, [1, 3]]]
--   defeating ENEMY2, vars 23 23 00 00 00 00, notices [[2, [2, 3]]]
--   defeating ENEMY2 -> sequence 255, vars 00 00 00 00 00 00, notices [[2, [3, 3]]]
-- Sequence 255:
--   ACTOR0 (Jacke): scene 3 (HIDE_HOTBAR, answered) -> completed
-- The 3 kinds of enemies of sequence 1 count in any order, each in its own variable; the last of the last kind moves the quest on.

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

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 11
        play(player, 3, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The enemies of sequence 1, in any order: how many of each kind, the variable byte that counts them
-- (high: its high nibble) and their notice.
KINDS_1 = {
    [ENEMY1] = { needed = 3, byte = 0, high = false, notice = 1 }, -- UI8AL
    [ENEMY0] = { needed = 3, byte = 1, high = false, notice = 0 }, -- UI8BL
    [ENEMY2] = { needed = 3, byte = 1, high = true, notice = 2 }, -- UI8BH
}

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 1 and KINDS_1[base_id] then
        local kind = KINDS_1[base_id]
        local count = getVar(player, kind.byte, kind.high) + 1
        if count > kind.needed then
            return
        end
        player:event_notice(EVENT_ID, kind.notice, { count, kind.needed })
        setVar(player, kind.byte, kind.high, count)
        if count < kind.needed then
            return
        end
        for _, other in pairs(KINDS_1) do
            if getVar(player, other.byte, other.high) < other.needed then
                -- One more kind done (UI8AH.)
                setVar(player, 0, true, getVar(player, 0, true) + 1)
                return
            end
        end
        player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 255)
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
    elseif step == 11 and scene == 3 then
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

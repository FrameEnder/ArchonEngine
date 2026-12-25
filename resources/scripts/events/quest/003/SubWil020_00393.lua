-- Quest: Vox Populi
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 2e60b331 (2026-12-25) (fixture tools/questkit/fixtures/393.json):
-- Sequence 0:
--   ACTOR0 (Aethelwine): scene 0 (HIDE_HOTBAR, answered) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR7 (Aubelet): scene 13 (HIDE_HOTBAR), vars 00 10 00 00 00 02, notices [[1, [1, 2]]]
--   ACTOR8 (Teteshan): scene 15 (HIDE_HOTBAR), vars 10 20 00 00 00 03, notices [[1, [2, 2]]]
--   ACTOR3 (Cordial Spider): scene 5 (HIDE_HOTBAR), vars 11 20 00 00 00 23, notices [[0, [1, 6]]]
--   ACTOR2 (Fastred): scene 3 (HIDE_HOTBAR), vars 12 20 00 00 00 63, notices [[0, [2, 6]]]
--   ACTOR1 (Dodomun): scene 1 (HIDE_HOTBAR), vars 13 20 00 00 00 e3, notices [[0, [3, 6]]]
--   ACTOR4 (Bobolan): scene 7 (HIDE_HOTBAR), vars 14 20 00 00 00 f3, notices [[0, [4, 6]]]
--   ACTOR6 (Cornell): scene 11 (HIDE_HOTBAR), vars 15 20 00 00 00 f7, notices [[0, [5, 6]]]
--   ACTOR5 (Rururemu): scene 9 (HIDE_HOTBAR) -> sequence 255, vars 00 00 00 00 00 00, notices [[0, [6, 6]]]
-- Sequence 255:
--   ACTOR9 (Leucu): scene 17 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-25), from the client's script: two objectives at once, six to ask ones up on the Hustings Strip
-- and two in the markets below, in any order. UI8AL counts the six and UI8BH the two, a BitFlag8 for each NPC (IsAnnounce:
-- ACTOR1 to ACTOR8 are 1 to 8), and UI8AH counts the objectives done (1 on retail once the two were asked); the
-- second one done moves the quest on. Retail did the two first; the six first is the same by the client's checks.
STREETS = { total = 6, notice = 0, byte = 0, high = false }
MARKETS = { total = 2, notice = 1, byte = 1, high = true }
ASKED = {
    [ACTOR1] = { scene = 1, flag = 1, objective = STREETS },
    [ACTOR2] = { scene = 3, flag = 2, objective = STREETS },
    [ACTOR3] = { scene = 5, flag = 3, objective = STREETS },
    [ACTOR4] = { scene = 7, flag = 4, objective = STREETS },
    [ACTOR5] = { scene = 9, flag = 5, objective = STREETS },
    [ACTOR6] = { scene = 11, flag = 6, objective = STREETS },
    [ACTOR7] = { scene = 13, flag = 7, objective = MARKETS },
    [ACTOR8] = { scene = 15, flag = 8, objective = MARKETS },
}
-- What they say once asked: in sequence 1 the scene after their first, and in sequence 255 the same line again in
-- scenes numbered in the Quest sheet's order of listeners (ACTOR8 comes before ACTOR6 there.) Not seen on retail.
TALKS = {
    [1] = { [ACTOR1] = 2, [ACTOR2] = 4, [ACTOR3] = 6, [ACTOR4] = 8, [ACTOR5] = 10, [ACTOR6] = 12, [ACTOR7] = 14,
            [ACTOR8] = 16 },
    [255] = { [ACTOR1] = 18, [ACTOR2] = 19, [ACTOR3] = 20, [ACTOR4] = 21, [ACTOR5] = 22, [ACTOR8] = 23,
              [ACTOR6] = 24, [ACTOR7] = 25 },
}
OBJECTIVES = 2

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil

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
    local asked = ASKED[BASE_ID]

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, 0, HIDE_HOTBAR)
    elseif sequence == 1 and asked ~= nil and not hasFlag(player, asked.flag) then
        play(player, asked.scene, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR9 then
        play(player, 17, HIDE_HOTBAR)
    elseif sequence ~= nil and TALKS[sequence] ~= nil and TALKS[sequence][BASE_ID] ~= nil then
        play(player, TALKS[sequence][BASE_ID], HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

-- One more of an objective's NPCs asked.
function heard(player, asked)
    local objective = asked.objective
    local count = getVar(player, objective.byte, objective.high) + 1
    player:event_notice(EVENT_ID, objective.notice, { count, objective.total })
    setFlag(player, asked.flag)
    setVar(player, objective.byte, objective.high, count)
    if count < objective.total then
        return
    end

    local done = getVar(player, 0, true) + 1
    if done < OBJECTIVES then
        setVar(player, 0, true, done)
        return
    end
    for byte = 0, 5 do
        player:set_quest_var(EVENT_ID, byte, 0)
    end
    player:quest_sequence(EVENT_ID, 255)
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    if scene == 0 then
        if results[1] == 1 then
            player:accept_quest(EVENT_ID)
            player:quest_sequence(EVENT_ID, 1)
        end
    elseif scene == 17 then
        if results[1] == 1 then
            player:finish_event()
            player:finish_quest(EVENT_ID, results[2] or 0)
            return
        end
        -- The reward window closed: the quest stays open.
        if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
            player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
        end
    elseif ASKED[BASE_ID] ~= nil and scene == ASKED[BASE_ID].scene then
        heard(player, ASKED[BASE_ID])
    end

    player:finish_event()
end

function onYield(scene, id, results, player)
    sceneFinished(scene, results, player)
end

function onReturn(scene, results, player)
    sceneFinished(scene, results, player)
end

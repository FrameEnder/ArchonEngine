-- Quest: My First Grimoire
--
-- Written from the client's quest script (kawari-questdump, Bob's dump of 2026-12-02) and Bob's Chronofoil capture
-- 94c18fec (2026-12-02, game 2026.11.25; the whole quest, fixture tools/questkit/fixtures/454.json). The kills are
-- Way of the Arcanist's (453), with other counters.
-- Sequence 0:   ACTOR0 (Thubyrgeim) offers the quest (scene 0, a yield: 1 when accepted), then scene 1; sequence 1.
-- Sequence 1:   kill three each of ENEMY0, ENEMY1 and ENEMY2, counted in UI8BL, UI8BH and UI8AL (the client's
--               IsAcceptEvent and IsTodoChecked read those, and stop counting a kind at 3.) Each kill sends notice
--               0, 1 or 2 (the kind's todo) with [count, 3]; when a kind reaches 3 UI8AH counts it as done, and when
--               all three have, sequence 255 with every variable cleared (retail: 9 kills, the kinds mixed.)
-- Sequence 255: ACTOR0's reward (scene 5, a yield: 1 completes it.) The client's scenes 2 to 4 are empty.

SCENE_OFFER = 0
SCENE_ACCEPTED = 1
SCENE_REWARD = 5

-- Each enemy: its todo (and notice), and where its count is kept (byte, high nibble.)
ENEMIES = {
    [ENEMY0] = { notice = 0, byte = 1, high = false }, -- UI8BL
    [ENEMY1] = { notice = 1, byte = 1, high = true }, -- UI8BH
    [ENEMY2] = { notice = 2, byte = 0, high = false }, -- UI8AL
}
KILLS_NEEDED = 3
KINDS = 3

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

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

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil

function play(player, scene, flags)
    current_scene = scene
    player:play_scene(scene, flags, {})
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, SCENE_OFFER, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, SCENE_REWARD, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onBNpcKill(base_id, layout_id, player)
    local enemy = ENEMIES[base_id]
    if enemy == nil or player:get_quest_sequence(EVENT_ID) ~= 1 then
        return
    end
    local count = getVar(player, enemy.byte, enemy.high)
    if count >= KILLS_NEEDED then
        return
    end
    count = count + 1
    player:event_notice(EVENT_ID, enemy.notice, { count, KILLS_NEEDED })
    if count < KILLS_NEEDED then
        setVar(player, enemy.byte, enemy.high, count)
        return
    end
    local done = getVar(player, 0, true) + 1 -- UI8AH
    if done >= KINDS then
        player:set_quest_var(EVENT_ID, 0, 0)
        player:set_quest_var(EVENT_ID, 1, 0)
        player:quest_sequence(EVENT_ID, 255)
        return
    end
    setVar(player, enemy.byte, enemy.high, count)
    setVar(player, 0, true, done)
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    if scene == SCENE_OFFER then
        if results[1] == 1 then
            play(player, SCENE_ACCEPTED, HIDE_HOTBAR)
            return
        end
    elseif scene == SCENE_ACCEPTED then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif scene == SCENE_REWARD then
        if results[1] == 1 then
            player:finish_event()
            player:finish_quest(EVENT_ID, results[2] or 0)
            return
        end
        -- The reward window closed: the quest stays open.
        if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
            player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
        end
    end

    player:finish_event()
end

function onYield(scene, id, results, player)
    sceneFinished(scene, results, player)
end

function onReturn(scene, results, player)
    sceneFinished(scene, results, player)
end

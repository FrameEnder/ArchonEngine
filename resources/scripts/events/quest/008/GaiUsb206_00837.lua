-- Quest: Pests in the Pillars
--
-- Written from the client's quest script (kawari-questdump, Bob's dump of 2026-12-02) and Bob's Chronofoil capture 1277d60a (2026-12-02, game 2026.11.25; the whole quest, fixture tools/questkit/fixtures/837.json).
-- questkit's transcription set each kill's variables as Bob's order gave them; this is the same by rule, read from
-- the client's IsAcceptEvent (EOBJECT0's enemies against UI8AL, EOBJECT1's against UI8BH, EOBJECT2's against UI8BL, each
-- object behind its BitFlag8.)
-- Sequence 0:   ACTOR0 offers it (scene 0, a yield: 1 when accepted), then scene 1: sequence 1 with three of ITEM0
--               (UI8CH.)
-- Sequence 1:   three pillars (EOBJECT0, 1, 2), in any order (retail: 1, 0, 2). Talking to one plays its first scene
--               (2, 4, 6); ITEM0 used on it its second (3, 5, 7), and its enemies come out (the higher ENEMY first,
--               as retail's SpawnNpcs; EOBJECT2 has one). Each one's fall counts in the pillar's own counter; with
--               the pillar's last: notice 0 [pillars done, 3], UI8AH the pillars done, UI8CH the items left, its
--               BitFlag8; the third pillar's: sequence 255, everything cleared. An item used again on a pillar not
--               done brings back what isn't out (a guess: retail's run lost none.)
-- Sequence 255: ACTOR0's reward (scene 8, a yield: 1 completes it.)

SCENE_OFFER = 0
SCENE_ACCEPTED = 1
SCENE_REWARD = 8

OBJECT_FLAGS = NO_DEFAULT_CAMERA | HIDE_HOTBAR -- 0x2001, retail's

PILLARS = 3

-- Each pillar: its talk and item scenes, its enemies in retail's order, its counter (byte, high nibble) and BitFlag8.
OBJECTS = {
    [EOBJECT0] = { talk = 2, used = 3, enemies = { ENEMY1, ENEMY0 }, byte = 0, high = false, flag = 1 }, -- UI8AL
    [EOBJECT1] = { talk = 4, used = 5, enemies = { ENEMY3, ENEMY2 }, byte = 1, high = true, flag = 2 }, -- UI8BH
    [EOBJECT2] = { talk = 6, used = 7, enemies = { ENEMY4 }, byte = 1, high = false, flag = 3 }, -- UI8BL
}
-- Each enemy's pillar.
PILLAR_OF = {}
for _, pillar in pairs(OBJECTS) do
    for _, enemy in ipairs(pillar.enemies) do
        PILLAR_OF[enemy] = pillar
    end
end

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

function clearVars(player)
    for byte = 0, 5 do
        if player:get_quest_var(EVENT_ID, byte) ~= 0 then
            player:set_quest_var(EVENT_ID, byte, 0)
        end
    end
end

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- The object this event is about, when it is one's.
object = nil

function play(player, scene, flags)
    current_scene = scene
    player:play_scene(scene, flags, {})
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
    object = nil

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, SCENE_OFFER, HIDE_HOTBAR)
    elseif sequence == 1 and OBJECTS[BASE_ID] ~= nil and not hasFlag(player, OBJECTS[BASE_ID].flag) then
        play(player, OBJECTS[BASE_ID].talk, OBJECT_FLAGS)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, SCENE_REWARD, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    object = nil

    if sequence == 1 and item == ITEM0 and OBJECTS[BASE_ID] ~= nil and not hasFlag(player, OBJECTS[BASE_ID].flag) then
        object = OBJECTS[BASE_ID]
        play(player, object.used, OBJECT_FLAGS)
    else
        player:finish_event()
    end
end

function onBNpcKill(base_id, layout_id, player)
    local pillar = PILLAR_OF[layout_id]
    if pillar == nil or player:get_quest_sequence(EVENT_ID) ~= 1 or hasFlag(player, pillar.flag) then
        return
    end
    local count = getVar(player, pillar.byte, pillar.high) + 1
    if count < #pillar.enemies then
        setVar(player, pillar.byte, pillar.high, count)
        return
    end
    local done = getVar(player, 0, true) + 1 -- UI8AH
    player:event_notice(EVENT_ID, 0, { done, PILLARS })
    if done >= PILLARS then
        clearVars(player)
        player:quest_sequence(EVENT_ID, 255)
        return
    end
    setVar(player, pillar.byte, pillar.high, count)
    setVar(player, 0, true, done)
    setVar(player, 2, true, PILLARS - done) -- UI8CH: the items left
    setFlag(player, pillar.flag)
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
        player:set_quest_var(EVENT_ID, 2, PILLARS << 4) -- UI8CH: the items
        player:quest_sequence(EVENT_ID, 1)
    elseif object ~= nil and scene == object.used then
        for _, enemy in ipairs(object.enemies) do
            player:spawn_quest_bnpc(enemy)
        end
        object = nil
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

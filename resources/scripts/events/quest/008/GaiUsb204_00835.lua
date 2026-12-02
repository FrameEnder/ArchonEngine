-- Quest: Unrefined Methods
--
-- Written from the client's quest script (kawari-questdump, Bob's dump of 2026-12-02) and Bob's Chronofoil capture 1277d60a (2026-12-02, game 2026.11.25; the whole quest, fixture tools/questkit/fixtures/835.json).
-- questkit's transcription set each step's variables as Bob's order gave them; this is the same by rule.
-- Sequence 0:   ACTOR0 offers it (scene 0, a yield: 1 when accepted), then scene 1: sequence 1 with three of ITEM0
--               (UI8CH, where the client's GetEventItems reads them.)
-- Sequence 1:   ITEM0 used on each of EOBJECT0, EOBJECT1 and EOBJECT2, in any order (retail: 0, 1, 2): the object's
--               scene (3, 5, 7 at 0x2001), then its two enemies come out (the higher ENEMY first, as retail's
--               SpawnNpcs), notice 0 [count, 3], UI8AH the count, UI8CH the items left, the object's own mark (UI8AL,
--               UI8BH; EOBJECT2's wasn't seen, the quest moving on with it: UI8BL as in 837) and its BitFlag8. The
--               third: sequence 255, everything cleared. The enemies needn't fall (retail's weren't counted.)
--               Talking to an object plays the scene before its own (2, 4, 6: not seen on retail, the pattern of 833
--               and 837, whose talks were.)
-- Sequence 255: ACTOR0's reward (scene 8, a yield: 1 completes it.)

SCENE_OFFER = 0
SCENE_ACCEPTED = 1
SCENE_REWARD = 8

OBJECT_FLAGS = NO_DEFAULT_CAMERA | HIDE_HOTBAR -- 0x2001, retail's

USES_NEEDED = 3

-- Each object: its talk and item scenes, its enemies in retail's order, its mark (byte, high nibble) and BitFlag8.
OBJECTS = {
    [EOBJECT0] = { talk = 2, used = 3, enemies = { ENEMY1, ENEMY0 }, byte = 0, high = false, flag = 1 },
    [EOBJECT1] = { talk = 4, used = 5, enemies = { ENEMY3, ENEMY2 }, byte = 1, high = true, flag = 2 },
    [EOBJECT2] = { talk = 6, used = 7, enemies = { ENEMY5, ENEMY4 }, byte = 1, high = false, flag = 3 },
}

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
        player:set_quest_var(EVENT_ID, 2, USES_NEEDED << 4) -- UI8CH: the items
        player:quest_sequence(EVENT_ID, 1)
    elseif object ~= nil and scene == object.used then
        for _, enemy in ipairs(object.enemies) do
            player:spawn_quest_bnpc(enemy)
        end
        local count = getVar(player, 0, true) + 1 -- UI8AH
        player:event_notice(EVENT_ID, 0, { count, USES_NEEDED })
        if count >= USES_NEEDED then
            clearVars(player)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, true, count)
            setVar(player, object.byte, object.high, 1)
            setVar(player, 2, true, USES_NEEDED - count) -- UI8CH
            setFlag(player, object.flag)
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

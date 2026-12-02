-- Quest: Bird's-eye View
--
-- Written from the client's quest script (kawari-questdump, Bob's dump of 2026-12-02) and Bob's Chronofoil capture 1277d60a (2026-12-02, game 2026.11.25; the whole quest, fixture tools/questkit/fixtures/852.json).
-- questkit's transcription set each step's variables as Bob's order gave them; this is the same by rule.
-- Sequence 0:   ACTOR0 offers it (scene 0, a yield: 1 when accepted), then scene 1: sequence 1 with four of ITEM0 in
--               UI8BH.
-- Sequence 1:   ACTOR1 (scene 2): notice 0, sequence 2, the four items now in UI8CL (UI8B's nibbles become marks.)
-- Sequence 2:   ITEM0 used on each of EOBJECT0 to 3, in any order (retail: 2, 1, 0, 3). Talking to one plays its
--               first scene (10, 12, 14, 24), the item on it its second (11, 13, 15, 25): notice 1 [count, 4], UI8AH
--               the count, UI8CL the items left, the object's own mark (EOBJECT0 UI8AL, EOBJECT1 UI8BH, EOBJECT2
--               UI8BL; EOBJECT3's wasn't seen, the quest moving on with it: UI8CH, the next) and its BitFlag16 (UI8E,
--               flag 1 its top bit: the client's IsAcceptEvent reads BitFlag16 here.) The fourth: sequence 3,
--               everything cleared.
-- Sequence 3:   ACTOR1 (scene 26): notice 2, sequence 255.
-- Sequence 255: ACTOR0's reward (scene 42, a yield: 1 completes it.) ACTOR1's lines in sequences 2 and 255 (16, 43)
--               are side talks.

SCENE_OFFER = 0
SCENE_ACCEPTED = 1
SCENE_POACHER = 2
SCENE_POACHER_AGAIN = 26
SCENE_REWARD = 42

OBJECT_FLAGS = NO_DEFAULT_CAMERA | HIDE_HOTBAR -- 0x2001, retail's

USES_NEEDED = 4

-- Each object: its talk and item scenes, its mark (byte, high nibble) and BitFlag16.
OBJECTS = {
    [EOBJECT0] = { talk = 10, used = 11, byte = 0, high = false, flag = 1 }, -- UI8AL
    [EOBJECT1] = { talk = 12, used = 13, byte = 1, high = true, flag = 2 }, -- UI8BH
    [EOBJECT2] = { talk = 14, used = 15, byte = 1, high = false, flag = 3 }, -- UI8BL
    [EOBJECT3] = { talk = 24, used = 25, byte = 2, high = true, flag = 4 }, -- UI8CH (not seen)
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

-- BitFlag16: flag 1 is the top bit of UI8E, as retail sets it.
function hasFlag(player, flag)
    return (player:get_quest_var(EVENT_ID, 4) & (0x80 >> (flag - 1))) ~= 0
end

function setFlag(player, flag)
    player:set_quest_var(EVENT_ID, 4, player:get_quest_var(EVENT_ID, 4) | (0x80 >> (flag - 1)))
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    object = nil

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, SCENE_OFFER, HIDE_HOTBAR)
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        play(player, SCENE_POACHER, HIDE_HOTBAR)
    elseif sequence == 2 and OBJECTS[BASE_ID] ~= nil and not hasFlag(player, OBJECTS[BASE_ID].flag) then
        play(player, OBJECTS[BASE_ID].talk, OBJECT_FLAGS)
    elseif sequence == 3 and BASE_ID == ACTOR1 then
        play(player, SCENE_POACHER_AGAIN, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, SCENE_REWARD, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    object = nil

    if sequence == 2 and item == ITEM0 and OBJECTS[BASE_ID] ~= nil and not hasFlag(player, OBJECTS[BASE_ID].flag) then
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
        player:set_quest_var(EVENT_ID, 1, USES_NEEDED << 4) -- UI8BH: the items
        player:quest_sequence(EVENT_ID, 1)
    elseif scene == SCENE_POACHER then
        player:event_notice(EVENT_ID, 0, {})
        player:set_quest_var(EVENT_ID, 1, 0)
        player:set_quest_var(EVENT_ID, 2, USES_NEEDED) -- UI8CL: the items
        player:quest_sequence(EVENT_ID, 2)
    elseif object ~= nil and scene == object.used then
        local count = getVar(player, 0, true) + 1 -- UI8AH
        player:event_notice(EVENT_ID, 1, { count, USES_NEEDED })
        if count >= USES_NEEDED then
            clearVars(player)
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, true, count)
            setVar(player, object.byte, object.high, 1)
            setVar(player, 2, false, USES_NEEDED - count) -- UI8CL
            setFlag(player, object.flag)
        end
        object = nil
    elseif scene == SCENE_POACHER_AGAIN then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 255)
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

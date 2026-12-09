-- Quest: Take with a Tonze of Salt
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7b52c5a7 (2026-12-09) (fixture tools/questkit/fixtures/3186.json):
-- Sequence 0 and 1 are from the client's script alone (Bob accepted the quest before the capture began: the fixture
-- starts from sequence 2), written by hand and unverified:
--   ACTOR0: scene 0 (QuestOffer: 1 when accepted), then scene 1 (QuestAccepted) -> accepted, sequence 1
--   ACTOR1: scene 2 (its line), then scene 3 (the cutscene) -> sequence 2. The flags are those of retail's talks here
--   (HIDE_HOTBAR) and, for the cutscene, of this quest's other one (scene 15); the notice (0, the Todo's index, as
--   sequence 2's is 1) is a guess.
-- Sequence 2:
--   ACTOR4 (reformed ruffian): scene 9 (HIDE_HOTBAR), vars 01 00 00 00 00 20, notices [[1, [1, 3]]]
--   ACTOR2 (chipper pauper): scene 5 (HIDE_HOTBAR), vars 02 00 00 00 00 a0, notices [[1, [2, 3]]]
--   ACTOR3 (industrious refugee): scene 7 (HIDE_HOTBAR) -> sequence 255, vars 00 00 00 00 00 00, notices [[1, [3, 3]]]
-- Sequence 255:
--   ACTOR7 (Landebert): scene 15 (SET_BASE | HIDE_HOTBAR | INVINCIBLE, a yield) -> completed
-- The 3 talks of sequence 2 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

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
        step = 10
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 11
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR4 and not hasFlag(player, 3) then
        step = 1
        play(player, 9, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 and not hasFlag(player, 1) then
        step = 2
        play(player, 5, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR3 and not hasFlag(player, 2) then
        step = 3
        play(player, 7, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR7 then
        step = 4
        play(player, 15, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    end
    player:finish_event()
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    if step == 10 and scene == 0 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 1, HIDE_HOTBAR)
        return
    elseif step == 10 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 11 and scene == 2 then
        play(player, 3, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 11 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 1 and scene == 9 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setFlag(player, 3)
        end
    elseif step == 2 and scene == 5 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setFlag(player, 1)
        end
    elseif step == 3 and scene == 7 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 1, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            setFlag(player, 2)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 4 and scene == 15 then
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

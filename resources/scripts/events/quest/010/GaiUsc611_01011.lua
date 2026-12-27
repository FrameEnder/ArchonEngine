-- Quest: Serveth Thy Master
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/1011.json):
-- Sequence 0:
--   ACTOR0 (Kerrich): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   emote 19 on ACTOR0 (Kerrich): scene 3 (HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   defeating ENEMY0, vars 00 10 00 00 00 00, notices [[1, [1, 3, 21951]]]
--   defeating ENEMY0, vars 00 20 00 00 00 00, notices [[1, [2, 3, 21951]]]
--   defeating ENEMY0 -> sequence 255, vars 00 30 00 00 00 00, notices [[1, [3, 3, 21951]]]
-- Sequence 255:
--   ACTOR0 (Kerrich): scene 6 (HIDE_HOTBAR, answered), 7 (HIDE_HOTBAR, answered) -> completed
-- The 3 enemies of sequence 2 count in any order (UI8BH).

-- By hand (2026-12-26), from the client's script: what he says to a talk (5) and to another emote (4) in sequence 1,
-- not seen on retail.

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
    elseif sequence == 1 and BASE_ID == ACTOR0 then
        play(player, 5, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 6
        play(player, 6, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEmote(emote, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 1 and emote == 19 and BASE_ID == ACTOR0 then
        step = 2
        play(player, 3, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR0 then
        play(player, 4, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The enemies of sequence 2, in any order: UI8BH counts them.
KILLS_2 = { [ENEMY0] = true }

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 2 and KILLS_2[base_id] then
        local count = getVar(player, 1, true) + 1
        if count >= 3 then
            player:event_notice(EVENT_ID, 1, { 3, 3, 21951 })
            player:set_quest_var(EVENT_ID, 1, 0x30) -- UI8B
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 1, true, count)
            player:event_notice(EVENT_ID, 1, { count, 3, 21951 })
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
    elseif step == 2 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 6 and scene == 6 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 7, HIDE_HOTBAR)
        return
    elseif step == 6 and scene == 7 then
        if results[1] ~= 1 then
            -- The reward window closed: the quest stays open.
            if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
                player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
            end
            player:finish_event()
            return
        end
        chosen = results[2] or 0
        player:npc_trade_taken()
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

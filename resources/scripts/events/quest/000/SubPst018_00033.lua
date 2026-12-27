-- Quest: Sweet Words, Shadowy Dealings
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7b52c5a7 (2026-12-09) (fixture tools/questkit/fixtures/33.json):
-- Sequence 0:
--   ACTOR0 (deputy postmoogle): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 10 00 00 00 00
-- Sequence 1:
--   ACTOR1 (Augustiniel): scene 2 (HIDE_HOTBAR, a yield), 3 (SET_BASE | HIDE_HOTBAR) -> sequence 2, vars 00 00 00 00 00 00, notices [[0, []]]
-- Sequence 2:
--   ACTOR4 (Maisenta): scene 7 (HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   ACTOR6 (Parsemontret): scene 12 (HIDE_HOTBAR), vars 01 00 00 00 00 80, notices [[2, [1, 3]]]
--   ACTOR8 (Hadrefort): scene 16 (HIDE_HOTBAR), vars 02 00 00 00 00 a0, notices [[2, [2, 3]]]
--   ACTOR7 (Marcquelort): scene 14 (HIDE_HOTBAR) -> sequence 4, vars 00 00 00 00 00 00, notices [[2, [3, 3]]]
-- Sequence 4:
--   ACTOR4 (Maisenta): scene 20 (HIDE_HOTBAR) -> sequence 5, vars 00 10 00 00 00 00, notices [[3, [26151]]]
-- Sequence 5:
--   ACTOR9 (Rishushu): scene 25 (HIDE_HOTBAR, a yield), 26 (SET_BASE | INVIS_ENPC | HIDE_HOTBAR) -> sequence 6, vars 00 00 00 00 00 00, notices [[4, []]]
-- Sequence 6:
--   ACTOR4 (Maisenta): scene 31 (SET_BASE | HIDE_HOTBAR) -> sequence 7, notices [[5, []]]
-- Sequence 7:
--   walking into EVENTRANGE0: scene 36 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 2863, vars 01 00 00 00 00 00
--   defeating 2863, vars 02 10 00 00 00 00
--   defeating 2863, vars 03 10 00 00 00 00
--   defeating 3379 -> sequence 8, vars 00 10 00 00 00 00, notices [[6, [25928]]]
-- Sequence 8:
--   ACTOR12 (Black Rabbit trader): scene 51 (HIDE_HOTBAR)
--   ACTOR5 (Maisenta): scene 48 (HIDE_HOTBAR, a yield), 49 (HIDE_HOTBAR) -> sequence 255, vars 00 11 10 00 00 00
-- Sequence 255:
--   ACTOR5 (Maisenta): scene 59 (HIDE_HOTBAR)
--   ACTOR13 (Rishushu): scene 54 (HIDE_HOTBAR, a yield), the bar (19), 55 (SET_BASE | HIDE_HOTBAR, a yield) -> completed
-- The 3 talks of sequence 3 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.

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
        play(player, 2, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR4 then
        step = 3
        play(player, 7, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR6 and not hasFlag(player, 1) then
        step = 4
        play(player, 12, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR8 and not hasFlag(player, 3) then
        step = 5
        play(player, 16, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR7 and not hasFlag(player, 2) then
        step = 6
        play(player, 14, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR4 then
        step = 7
        play(player, 20, HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR9 then
        step = 8
        play(player, 25, HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR4 then
        step = 9
        play(player, 31, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 8 and BASE_ID == ACTOR12 then
        step = 15
        play(player, 51, HIDE_HOTBAR)
        return
    elseif sequence == 8 and BASE_ID == ACTOR5 then
        step = 16
        play(player, 48, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR5 then
        step = 17
        play(player, 59, HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR13 then
        step = 18
        play(player, 54, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEnterTrigger(player, arg)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 7 and arg == EVENTRANGE0 then
        step = 10
        play(player, 36, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The three of ENEMY0 to ENEMY2 in any order (retail's: ENEMY1, ENEMY0, ENEMY2, UI8A counting them and UI8BH 1
-- from the second), and as the third falls the fourth is brought out (ENEMY3: 0.2 s after it in Bob's Chronofoil
-- capture 7b52c5a7), whose fall ends the sequence.
FIRST_THREE = { [ENEMY0] = true, [ENEMY1] = true, [ENEMY2] = true }

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 7 and FIRST_THREE[layout_id] then
        local count = player:get_quest_var(EVENT_ID, 0) + 1
        if count > 3 then
            return
        end
        player:set_quest_var(EVENT_ID, 0, count) -- UI8A
        if count == 2 then
            player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        elseif count == 3 then
            player:spawn_quest_bnpc(ENEMY3)
        end
    elseif sequence == 7 and layout_id == ENEMY3 then
        player:event_notice(EVENT_ID, 6, { 25928 })
        player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
        player:quest_sequence(EVENT_ID, 8)
    end
end

function onEventActionCast(player)
    if after_bar ~= nil then
        local scene = after_bar
        after_bar = nil
        play(player, scene.scene, scene.flags)
        return
    end
    player:finish_event()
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
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 3, SET_BASE | HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 3 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 0, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 7 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 12 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 2, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 4)
        else
            setVar(player, 0, false, count)
            setFlag(player, 1)
        end
    elseif step == 5 and scene == 16 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 2, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 4)
        else
            setVar(player, 0, false, count)
            setFlag(player, 3)
        end
    elseif step == 6 and scene == 14 then
        local count = getVar(player, 0, false) + 1
        player:event_notice(EVENT_ID, 2, { count, 3 })
        if count >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00)
            player:set_quest_var(EVENT_ID, 1, 0x00)
            player:set_quest_var(EVENT_ID, 2, 0x00)
            player:set_quest_var(EVENT_ID, 3, 0x00)
            player:set_quest_var(EVENT_ID, 4, 0x00)
            player:set_quest_var(EVENT_ID, 5, 0x00)
            player:quest_sequence(EVENT_ID, 4)
        else
            setVar(player, 0, false, count)
            setFlag(player, 2)  -- not seen on retail (its step was the last): the next free one
        end
    elseif step == 7 and scene == 20 then
        player:event_notice(EVENT_ID, 3, { 26151 })
        player:set_quest_var(EVENT_ID, 1, 0x10) -- UI8B
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 8 and scene == 25 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 26, SET_BASE | INVIS_ENPC | HIDE_HOTBAR)
        return
    elseif step == 8 and scene == 26 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 4, {})
        player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
        player:quest_sequence(EVENT_ID, 6)
    elseif step == 9 and scene == 31 then
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 7)
    elseif step == 10 and scene == 36 then
        player:spawn_quest_bnpc(ENEMY2)
        player:spawn_quest_bnpc(ENEMY1)
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 15 and scene == 51 then
    elseif step == 16 and scene == 48 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 49, HIDE_HOTBAR)
        return
    elseif step == 16 and scene == 49 then
        player:npc_trade_taken()
        player:set_quest_var(EVENT_ID, 1, 0x11) -- UI8B
        player:set_quest_var(EVENT_ID, 2, 0x10) -- UI8C
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 17 and scene == 59 then
    elseif step == 18 and scene == 54 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        after_bar = { scene = 55, flags = SET_BASE | HIDE_HOTBAR }
        player:event_action(19)
        return
    elseif step == 18 and scene == 55 then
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

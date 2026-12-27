-- Quest: Sudul Eht Nioj
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7b52c5a7 (2026-12-09) (fixture tools/questkit/fixtures/36.json):
-- Sequence 0:
--   ACTOR0 (deputy postmoogle): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1, vars 00 10 00 00 00 00
-- Sequence 1:
--   ACTOR1 (Franz the Fair): scene 2 (HIDE_HOTBAR, a yield), 3 (SET_BASE | INVIS_ENPC | HIDE_HOTBAR) -> sequence 2, vars 00 02 20 00 00 00, notices [[0, [26153]]]
-- Sequence 2:
--   ACTOR7 (Franz fanatic): scene 12 (HIDE_HOTBAR, a yield), 13 (HIDE_HOTBAR), vars 00 12 10 00 00 40, notices [[1, [1, 2]]]
--   ACTOR6 (Jenet): scene 9 (HIDE_HOTBAR, a yield), 10 (HIDE_HOTBAR), vars 10 22 00 00 00 c0, notices [[1, [2, 2]]]
--   EOBJECT1 (destination): scene 17 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2001459 on EOBJECT1 (destination): scene 18 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), vars 11 21 00 00 00 d0, notices [[2, [1, 2]]]
--   EOBJECT0 (destination): scene 15 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   key item 2001459 on EOBJECT0 (destination): scene 16 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, vars 00 00 00 00 00 00, notices [[2, [2, 2]]]
-- Sequence 3:
--   ACTOR5 (Bubudoga): scene 26 (HIDE_HOTBAR) -> sequence 4, notices [[3, []]]
-- Sequence 4:
--   ACTOR12 (Genevieve): scene 37 (HIDE_HOTBAR)
--   emote 41 on ACTOR12 (Genevieve): scene 38 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 5, notices [[4, []]]
-- Sequence 5:
--   ACTOR13 (U'linbho the Sand Devil): scene 41 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_RESCUE_UNDER_SHORT), 42 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 6, notices [[5, []]]
-- Sequence 6:
--   ACTOR14 (Langloisiert the Lionheart): scene 45 (SET_BASE | HIDE_HOTBAR) -> sequence 7, notices [[6, []]]
-- Sequence 7:
--   walking into EVENTRANGE0: scene 48 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 3120, vars 01 00 00 00 00 00
--   defeating 2853, vars 02 00 00 00 00 00
--   defeating 3380 -> sequence 255, vars 00 00 00 00 00 00, notices [[7, []]]
-- Sequence 255:
--   ACTOR16 (Franz the Fair): scene 57 (SET_BASE | HIDE_HOTBAR | INVINCIBLE, a yield) -> completed
-- The 2 talks of sequence 2 work in any order: UI8BH counts them and each sets its BitFlag8 (retail's), the last moves the quest on.
-- The 2 key item uses of sequence 2 work in any order: UI8AL counts them and each sets its BitFlag8 (retail's), the last moves the quest on.
-- The 3 enemies of sequence 7 count in any order (UI8AL).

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

-- One of sequence 2's four is done: `flag` its BitFlag8, `pair` which of the two todos it's of (ACTOR6 and ACTOR7
-- the first, each given one of the two the quest handed over; EOBJECT0 and EOBJECT1 the second, each with ITEM2 used
-- on it.) Retail's variables (Bob's Chronofoil capture 7b52c5a7: ACTOR7, ACTOR6, EOBJECT1, EOBJECT0, from 00 02 20:
-- 00 12 10 .. 40, 10 22 00 .. c0, 11 21 00 .. d0, then sequence 3): UI8BH the first pair's count and UI8CH what's
-- left to give them, UI8AH 1 as that pair is done, UI8AL the second pair's count and UI8BL how many of ITEM2 are
-- left. Any order here; EOBJECT0's flag (it was the last on retail) is the one left, 3.
function done(player, flag, pair)
    local first, second = getVar(player, 1, true), getVar(player, 0, false)
    if pair == 1 then
        first = first + 1
        player:event_notice(EVENT_ID, 1, { first, 2 })
    else
        second = second + 1
        player:event_notice(EVENT_ID, 2, { second, 2 })
    end
    if first >= 2 and second >= 2 then
        for byte = 0, 5 do
            player:set_quest_var(EVENT_ID, byte, 0x00)
        end
        player:quest_sequence(EVENT_ID, 3)
        return
    end
    if pair == 1 then
        setVar(player, 1, true, first)
        setVar(player, 2, true, 2 - first)
        if first >= 2 then
            setVar(player, 0, true, 1)
        end
    else
        setVar(player, 0, false, second)
        setVar(player, 1, false, 2 - second)
    end
    setFlag(player, flag)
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
    elseif sequence == 2 and BASE_ID == ACTOR7 and not hasFlag(player, 2) then
        step = 3
        play(player, 12, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR6 and not hasFlag(player, 1) then
        step = 4
        play(player, 9, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == EOBJECT1 then
        step = 5
        play(player, 17, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == EOBJECT0 then
        step = 7
        play(player, 15, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR5 then
        step = 9
        play(player, 26, HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR12 then
        step = 10
        play(player, 37, HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR13 then
        step = 12
        play(player, 41, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR14 then
        step = 13
        play(player, 45, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR16 then
        step = 18
        play(player, 57, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    end
    player:finish_event()
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 2 and item == ITEM2 and BASE_ID == EOBJECT1 and not hasFlag(player, 4) then
        step = 6
        play(player, 18, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and item == ITEM2 and BASE_ID == EOBJECT0 and not hasFlag(player, 3) then
        step = 8
        play(player, 16, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEmote(emote, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 4 and emote == 41 and BASE_ID == ACTOR12 then
        step = 11
        play(player, 38, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEnterTrigger(player, arg)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 7 and arg == EVENTRANGE0 then
        step = 14
        play(player, 48, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The enemies of sequence 7, in any order: UI8AL counts them.
KILLS_7 = { [ENEMY0] = true, [ENEMY1] = true, [ENEMY2] = true }

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 7 and KILLS_7[layout_id] then
        local count = getVar(player, 0, false) + 1
        if count >= 3 then
            player:event_notice(EVENT_ID, 7, {})
            player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
            player:quest_sequence(EVENT_ID, 255)
        else
            setVar(player, 0, false, count)
            -- The two that came first down: the third is brought out (ENEMY2: 0.4 s after the second fell in Bob's
            -- Chronofoil capture 7b52c5a7.)
            if count == 2 then
                player:spawn_quest_bnpc(ENEMY2)
            end
        end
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
        play(player, 3, SET_BASE | INVIS_ENPC | HIDE_HOTBAR)
        return
    elseif step == 2 and scene == 3 then
        player:npc_trade_taken()
        player:event_notice(EVENT_ID, 0, { 26153 })
        player:set_quest_var(EVENT_ID, 1, 0x02) -- UI8B
        player:set_quest_var(EVENT_ID, 2, 0x20) -- UI8C
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 12 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 13, HIDE_HOTBAR)
        return
    elseif step == 3 and scene == 13 then
        player:npc_trade_taken()
        done(player, 2, 1)
    elseif step == 4 and scene == 9 then
        if results[1] ~= 1 then
            player:finish_event()
            return
        end
        play(player, 10, HIDE_HOTBAR)
        return
    elseif step == 4 and scene == 10 then
        player:npc_trade_taken()
        done(player, 1, 1)
    elseif step == 5 and scene == 17 then
    elseif step == 6 and scene == 18 then
        done(player, 4, 2)
    elseif step == 7 and scene == 15 then
    elseif step == 8 and scene == 16 then
        done(player, 3, 2)
    elseif step == 9 and scene == 26 then
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 10 and scene == 37 then
    elseif step == 11 and scene == 38 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 12 and scene == 41 then
        after_bar = { scene = 42, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_RESCUE_UNDER_SHORT)
        return
    elseif step == 12 and scene == 42 then
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 6)
    elseif step == 13 and scene == 45 then
        player:event_notice(EVENT_ID, 6, {})
        player:quest_sequence(EVENT_ID, 7)
    elseif step == 14 and scene == 48 then
        player:spawn_quest_bnpc(ENEMY1)
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 18 and scene == 57 then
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

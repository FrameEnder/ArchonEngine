-- Quest: Back and Fourth
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture d0ef9593 (2026-12-16) (fixture tools/questkit/fixtures/53.json):
-- Sequence 0:
--   ACTOR0 (Ilberd): scene 0 (HIDE_HOTBAR, a yield), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Alphinaud): scene 2 (SET_BASE | HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR2 (Alianne): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   walking into EVENTRANGE0: scene 10 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 63, vars 01 00 00 00 00 00
--   defeating 62, vars 02 00 00 00 00 00
--   defeating 61, vars 03 00 00 00 00 00
--   ACTOR7 (Rhesh Polaali): scene 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_RESCUE_UNDER_MIDDLE), 12 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 4, vars 00 00 00 00 00 00, notices [[2, []]]
-- Sequence 4:
--   walking into EVENTRANGE1: scene 17 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 63, vars 00 01 00 00 00 00
--   defeating 3566, vars 00 02 00 00 00 00
--   defeating 64, vars 10 03 00 00 00 80, notices [[3, [1, 3]]]
--   walking into EVENTRANGE2: scene 21 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 55, vars 11 03 00 00 00 80
--   defeating 3566, vars 12 03 00 00 00 80
--   defeating 3566, vars 23 03 00 00 00 c0, notices [[3, [2, 3]]]
--   walking into EVENTRANGE3: scene 25 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 61, vars 23 13 00 00 00 c0
--   defeating 62, vars 23 23 00 00 00 c0
--   defeating 55, vars 23 33 00 00 00 c0
--   defeating 64, vars 23 43 00 00 00 c0
--   defeating 64 -> sequence 5, vars 00 00 00 00 00 00, notices [[3, [3, 3]]]
-- Sequence 5:
--   ACTOR13 (Alianne): scene 39 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, notices [[4, []]]
-- Sequence 255:
--   ACTOR1 (Alphinaud): scene 40 (SET_BASE | HIDE_HOTBAR, a yield) -> completed
-- The 3 enemies of sequence 3 count in any order (UI8AL).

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
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 2, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        step = 3
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR7 and getVar(player, 0, false) >= 3 then
        step = 8
        play(player, 11, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 5 and BASE_ID == ACTOR13 then
        step = 23
        play(player, 39, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        step = 24
        play(player, 40, SET_BASE | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEnterTrigger(player, arg)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 3 and arg == EVENTRANGE0 and getVar(player, 0, false) < 3 then
        step = 4
        play(player, 10, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 4 and arg == EVENTRANGE1 and not areaCleared(player, arg) then
        step = 9
        play(player, 17, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 4 and arg == EVENTRANGE2 and not areaCleared(player, arg) then
        step = 13
        play(player, 21, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 4 and arg == EVENTRANGE3 and not areaCleared(player, arg) then
        step = 17
        play(player, 25, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The enemies of sequence 3, in any order: UI8AL counts them.
KILLS_3 = { [ENEMY2] = true, [ENEMY1] = true, [ENEMY0] = true }

-- By hand (2026-12-16): sequence 4's three areas, in any order and their enemies in any order. The capture went
-- through them one way only; the client's IsAcceptEvent names each area's counter and flag: EVENTRANGE1 counts in
-- UI8BL (3) and sets flag 1, EVENTRANGE2 in UI8AL (3) and flag 2, EVENTRANGE3 in UI8BH (5) and flag 3. UI8AH counts
-- the areas cleared (the to-do's "of 3"). Flags 1 to 3 are UI8F's bits 0x80, 0x40 and 0x20 (retail's 80 and c0.)
AREAS = {
    [EVENTRANGE1] = { byte = 1, high = false, total = 3, flag = 0x80 },
    [EVENTRANGE2] = { byte = 0, high = false, total = 3, flag = 0x40 },
    [EVENTRANGE3] = { byte = 1, high = true, total = 5, flag = 0x20 },
}
AREA_OF = {
    [ENEMY3] = EVENTRANGE1, [ENEMY4] = EVENTRANGE1, [ENEMY5] = EVENTRANGE1,
    [ENEMY6] = EVENTRANGE2, [ENEMY7] = EVENTRANGE2, [ENEMY8] = EVENTRANGE2,
    [ENEMY9] = EVENTRANGE3, [ENEMY10] = EVENTRANGE3,
    [ENEMY11] = EVENTRANGE3, [ENEMY12] = EVENTRANGE3, [ENEMY13] = EVENTRANGE3,
}
-- The third area's first two; the other three come out when both are down (retail: at the second one's fall.)
FIRST_WAVE = 2

function areaCleared(player, range)
    return player:get_quest_var(EVENT_ID, 5) & AREAS[range].flag ~= 0
end

-- An area walked into again after its enemies left (their player fell) starts its count over, as retail did for
-- The Gifted's ambushes (1192, capture a6893e03.)
function beginArea(player, range)
    local area = AREAS[range]
    if getVar(player, area.byte, area.high) ~= 0 then
        setVar(player, area.byte, area.high, 0)
    end
end

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 3 and KILLS_3[layout_id] then
        local count = getVar(player, 0, false) + 1
        if count <= 3 then
            setVar(player, 0, false, count)
        end
    elseif sequence == 4 and AREA_OF[layout_id] then
        local range = AREA_OF[layout_id]
        local area = AREAS[range]
        if areaCleared(player, range) then
            return
        end
        local count = getVar(player, area.byte, area.high) + 1
        if count < area.total then
            if range == EVENTRANGE3 and count == FIRST_WAVE then
                player:spawn_quest_bnpc(ENEMY13)
                player:spawn_quest_bnpc(ENEMY12)
                player:spawn_quest_bnpc(ENEMY11)
            end
            setVar(player, area.byte, area.high, count)
            return
        end
        local cleared = getVar(player, 0, true) + 1
        player:event_notice(EVENT_ID, 3, { cleared, 3 })
        if cleared >= 3 then
            player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
            player:set_quest_var(EVENT_ID, 1, 0x00) -- UI8B
            player:set_quest_var(EVENT_ID, 5, 0x00) -- UI8F
            player:quest_sequence(EVENT_ID, 5)
            return
        end
        -- UI8A's two halves in one write when the area counts there too (retail: 12 to 23.)
        local a = player:get_quest_var(EVENT_ID, 0)
        if area.byte == 0 then
            a = (a & 0xF0) | count
        else
            setVar(player, area.byte, area.high, count)
        end
        player:set_quest_var(EVENT_ID, 0, (a & 0x0F) | (cleared << 4)) -- UI8A
        player:set_quest_var(EVENT_ID, 5, player:get_quest_var(EVENT_ID, 5) | area.flag) -- UI8F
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
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 4 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 10 then
        -- By hand: the count starts over when the three are brought out again (see beginArea.)
        setVar(player, 0, false, 0)
        player:spawn_quest_bnpc(ENEMY2)
        player:spawn_quest_bnpc(ENEMY1)
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 8 and scene == 11 then
        after_bar = { scene = 12, flags = SET_BASE | HIDE_HOTBAR | INVINCIBLE }
        player:event_action(EVENT_ACTION_RESCUE_UNDER_MIDDLE)
        return
    elseif step == 8 and scene == 12 then
        player:event_notice(EVENT_ID, 2, {})
        player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 9 and scene == 17 then
        beginArea(player, EVENTRANGE1)
        player:spawn_quest_bnpc(ENEMY5)
        player:spawn_quest_bnpc(ENEMY4)
        player:spawn_quest_bnpc(ENEMY3)
    elseif step == 13 and scene == 21 then
        beginArea(player, EVENTRANGE2)
        player:spawn_quest_bnpc(ENEMY8)
        player:spawn_quest_bnpc(ENEMY7)
        player:spawn_quest_bnpc(ENEMY6)
    elseif step == 17 and scene == 25 then
        beginArea(player, EVENTRANGE3)
        player:spawn_quest_bnpc(ENEMY10)
        player:spawn_quest_bnpc(ENEMY9)
    elseif step == 23 and scene == 39 then
        player:event_notice(EVENT_ID, 4, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 24 and scene == 40 then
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

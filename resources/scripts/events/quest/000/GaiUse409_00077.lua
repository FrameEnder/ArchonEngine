-- Quest: For the Greater Good
--
-- Transcribed by questkit from Bob's Chronofoil captures b37aaead, 6b4e5909 and 34aed91c (2026-12-23: a level 53
-- White Mage, a level 52 Paladin and a level 52 Summoner, the same step for step; fixtures 77, 77-6b4e5909 and
-- 77-34aed91c in tools/questkit/fixtures) and the client's script (the harness, the same day), which says who else
--     has
-- something to say and when (`TALKS`, by hand):
-- Sequence 0:
--   ACTOR0: scene 0 (HIDE_HOTBAR, answered), 1 (SET_BASE | HIDE_HOTBAR | INVINCIBLE), 2 (SET_BASE | HIDE_HOTBAR |
--     INVINCIBLE) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR3: scene 5 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR4: scene 8 (HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   EOBJECT0: scene 11 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_SEARCH), 12 (NO_DEFAULT_CAMERA |
--     HIDE_HOTBAR) -> sequence 4, notices [[2, []]]
-- Sequence 4:
--   ACTOR5: scene 19 (HIDE_HOTBAR) -> sequence 5, notices [[3, []]]
-- Sequence 5:
--   walking into EVENTRANGE0: scene 25 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 3122, vars 01 00 00 00 00 00
--   defeating 726 -> sequence 6, vars 00 00 00 00 00 00, notices [[4, []]]
-- Sequence 6:
--   ACTOR6: scene 33 (HIDE_HOTBAR) -> sequence 7, notices [[5, []]]
-- Sequence 7:
--   ACTOR7: scene 36 (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[6, []]]
-- Sequence 255:
--   ACTOR9: scene 41 (HIDE_HOTBAR, answered) -> completed
-- The 2 enemies of sequence 5 count in any order (UI8AL).

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- What everyone else says while they aren't the next step, by sequence (0: before it's accepted.)
TALKS = {
    [0] = { [ACTOR1] = 3, [ACTOR2] = 4 },
    [1] = { [ACTOR1] = 6, [ACTOR2] = 7 },
    [2] = { [ACTOR1] = 9, [ACTOR2] = 10 },
    [3] = { [ACTOR4] = 13, [ACTOR1] = 17, [ACTOR2] = 18 },
    [4] = { [ACTOR1] = 23, [ACTOR2] = 24 },
    [5] = { [ACTOR5] = 29, [ACTOR6] = 30, [ACTOR1] = 31, [ACTOR2] = 32 },
    [6] = { [ACTOR1] = 34, [ACTOR2] = 35 },
    [7] = { [ACTOR6] = 37, [ACTOR1] = 39, [ACTOR2] = 40 },
    [255] = { [ACTOR1] = 42, [ACTOR2] = 43 },
}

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
    elseif sequence == 1 and BASE_ID == ACTOR3 then
        step = 2
        play(player, 5, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR4 then
        step = 3
        play(player, 8, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == EOBJECT0 then
        step = 4
        play(player, 11, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 4 and BASE_ID == ACTOR5 then
        step = 5
        play(player, 19, HIDE_HOTBAR)
        return
    elseif sequence == 6 and BASE_ID == ACTOR6 then
        step = 9
        play(player, 33, HIDE_HOTBAR)
        return
    elseif sequence == 7 and BASE_ID == ACTOR7 then
        step = 10
        play(player, 36, SET_BASE | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR9 then
        step = 11
        play(player, 41, HIDE_HOTBAR)
        return
    end
    local talk = TALKS[sequence or 0] and TALKS[sequence or 0][BASE_ID]
    if talk ~= nil then
        play(player, talk, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEnterTrigger(player, arg)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 5 and arg == EVENTRANGE0 then
        step = 6
        play(player, 25, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The enemies of sequence 5, in any order: UI8AL counts them.
KILLS_5 = { [ENEMY1] = true, [ENEMY0] = true }

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 5 and KILLS_5[layout_id] then
        local count = getVar(player, 0, false) + 1
        if count >= 2 then
            player:event_notice(EVENT_ID, 4, {})
            player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
            player:quest_sequence(EVENT_ID, 6)
        else
            setVar(player, 0, false, count)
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
        play(player, 1, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 1 and scene == 1 then
        play(player, 2, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 1 and scene == 2 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 5 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 8 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 11 then
        after_bar = { scene = 12, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif step == 4 and scene == 12 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 5 and scene == 19 then
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 6 and scene == 25 then
        -- By hand: walked into again after the enemies left (their player fell), the count starts over, as retail did
        -- for The Gifted's ambushes (1192, capture a6893e03.)
        if getVar(player, 0, false) ~= 0 then
            setVar(player, 0, false, 0)
        end
        player:spawn_quest_bnpc(ENEMY1)
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 9 and scene == 33 then
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 7)
    elseif step == 10 and scene == 36 then
        player:event_notice(EVENT_ID, 6, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 11 and scene == 41 then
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

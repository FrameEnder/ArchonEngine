-- Quest: Levin an Impression
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture a36714ff
-- (2026-12-15, fixture tools/questkit/fixtures/3885.json); Connor's af05916c as far as the trial's door
-- (3885-af05916c.json).
-- Sequence 0:
--   ACTOR0 (serpent lieutenant): scene 0 (HIDE_HOTBAR, a yield), 1 (SET_BASE | HIDE_HOTBAR | INVINCIBLE)
--   -> accepted, sequence 1
-- Sequence 1:
--   ACTOR1 (Maxio): scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR2 (Maxio): scene 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   ACTOR3 (Papalymo): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 4, notices [[2, []]]
-- Sequence 4:
--   walking into EVENTRANGE0: scene 11 (SET_BASE | HIDE_HOTBAR | INVINCIBLE), 12 (the same flags, a yield: the
--   dismount) -> sequence 5, notices [[3, []]], content 20022
-- Sequence 5:
--   INSTANCEDUNGEON0 cleared -> sequence 6 (no notice), out of the duty in TERRITORYTYPE0
-- Sequence 6:
--   entering the zone: scene 18 (SET_BASE | HIDE_HOTBAR | INVINCIBLE) -> sequence 255, notices [[5, []]]
-- Sequence 255:
--   ACTOR0 (serpent lieutenant): scene 20 (HIDE_HOTBAR, a yield) -> completed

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

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        step = 2
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR2 then
        step = 3
        play(player, 4, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == ACTOR3 then
        step = 4
        play(player, 6, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 7
        play(player, 20, HIDE_HOTBAR)
        return
    end
    local line = waitingLine(sequence)
    if line then
        play(player, line, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- What the others say while the quest waits on someone else: the client script's scenes in its own order (each a
-- turn, a gesture and one Talk; 13 to 15, ACTOR7 to ACTOR9's at the trial's door, are empty and aren't played.)
-- Not seen on retail: neither capture talked to them, so which scene is whose is the script's order (the same in its
-- IsAcceptEvent) and the flags are a plain line's.
function waitingLine(sequence)
    if BASE_ID == ACTOR0 then
        return ({ [1] = 3, [2] = 5, [3] = 10, [4] = 16, [5] = 17, [6] = 19 })[sequence]
    elseif sequence == 3 then
        return ({ [ACTOR4] = 7, [ACTOR5] = 8, [ACTOR6] = 9 })[BASE_ID]
    end
    return nil
end

function onEnterTrigger(player, arg)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 4 and arg == EVENTRANGE0 then
        step = 5
        play(player, 11, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    end
    player:finish_event()
end

function onDutyCleared(content_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 5 and content_id == INSTANCEDUNGEON0 then
        -- Out of the duty in TERRITORYTYPE0 (152) wherever it was queued from, as retail (ZoneInit's position, the
        -- rotation the client's first; Bob's Chronofoil capture a36714ff, queued from Old Gridania.) Retail's
        -- UpdateQuest to 6 came in the duty, 2.4 s before that ZoneInit, with no notice.
        player:set_duty_exit(TERRITORYTYPE0, { x = 191.17, y = -31.44, z = -220.12 }, -1.098)
        player:quest_sequence(EVENT_ID, 6)
    end
end

function onEnterTerritory(player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 6 then
        step = 6
        play(player, 18, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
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
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 2 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 4 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 4 and scene == 6 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 4)
    elseif step == 5 and scene == 11 then
        play(player, 12, SET_BASE | HIDE_HOTBAR | INVINCIBLE)
        return
    elseif step == 5 and scene == 12 then
        player:unlock_content(INSTANCEDUNGEON0)
        player:event_notice(EVENT_ID, 3, {})
        player:quest_sequence(EVENT_ID, 5)
    elseif step == 6 and scene == 18 then
        player:event_notice(EVENT_ID, 5, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 7 and scene == 20 then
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

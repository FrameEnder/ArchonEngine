-- Quest: Bait and Switch
--
-- Transcribed by questkit from the client's quest script (kawari-questdump, 2026-12-31) and Bob's Chronofoil captures
-- 837181a7, fd5c5ef8 and e3667b09 (2026-12-31, the whole quest each: a White Mage, a Paladin and a Summoner; fixtures
-- tools/questkit/fixtures/364.json, 364-fd5c5ef8.json and 364-e3667b09.json), the same in all three:
-- Sequence 0:
--   ACTOR0 (Ilberd): scene 0 (NO_DEFAULT_CAMERA | HIDE_HOTBAR, answered), 1 (the same) -> accepted, sequence 1
-- Sequence 1:
--   ACTOR2 (Ilberd): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 2, notices [[0, []]]
-- Sequence 2:
--   ACTOR3 (hired thug): scene 4 (HIDE_HOTBAR), 5 (HIDE_HOTBAR, the log's message) brings out ENEMY1 and ENEMY0; both
--     down, ENEMY2; it down, ENEMY3. UI8AL counts them; the fourth -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   EOBJECT0 (destination): scene 10 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_WAITING2_MIDDLE), 11
--     (SET_BASE | HIDE_HOTBAR) -> sequence 255, notices [[2, []]]
-- Sequence 255:
--   ACTOR4 (Ilberd): scene 12 (SET_BASE | HIDE_HOTBAR, answered) -> completed
-- The enemies say their lines themselves (the client's GetBalloonTalkArgs.) They leave when their player falls, and the
-- thug can be talked to again: all of them come anew, counted from none (1192's, on retail; not seen for this quest.)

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
        play(player, 0, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 1 and BASE_ID == ACTOR2 then
        step = 2
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR3 then
        step = 3
        play(player, 4, HIDE_HOTBAR)
        return
    elseif sequence == 3 and BASE_ID == EOBJECT0 then
        step = 8
        play(player, 10, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR4 then
        step = 9
        play(player, 12, SET_BASE | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

-- The enemies of sequence 2, in any order: UI8AL counts them.
KILLS_2 = { [ENEMY1] = true, [ENEMY0] = true, [ENEMY2] = true, [ENEMY3] = true }
-- The waves retail brought out as the count reached each number (the kill's spawns.)
WAVES_2 = { [2] = { ENEMY2 }, [3] = { ENEMY3 } }

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 2 and KILLS_2[layout_id] then
        local count = getVar(player, 0, false) + 1
        if count >= 4 then
            player:event_notice(EVENT_ID, 1, {})
            player:set_quest_var(EVENT_ID, 0, 0x00) -- UI8A
            player:quest_sequence(EVENT_ID, 3)
        else
            setVar(player, 0, false, count)
            for _, enemy in ipairs(WAVES_2[count] or {}) do
                player:spawn_quest_bnpc(enemy)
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
        play(player, 1, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    elseif step == 1 and scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and scene == 3 then
        player:event_notice(EVENT_ID, 0, {})
        player:quest_sequence(EVENT_ID, 2)
    elseif step == 3 and scene == 4 then
        play(player, 5, HIDE_HOTBAR)
        return
    elseif step == 3 and scene == 5 then
        if getVar(player, 0, false) ~= 0 then
            setVar(player, 0, false, 0)
        end
        player:spawn_quest_bnpc(ENEMY1)
        player:spawn_quest_bnpc(ENEMY0)
    elseif step == 8 and scene == 10 then
        after_bar = { scene = 11, flags = SET_BASE | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_WAITING2_MIDDLE)
        return
    elseif step == 8 and scene == 11 then
        player:event_notice(EVENT_ID, 2, {})
        player:quest_sequence(EVENT_ID, 255)
    elseif step == 9 and scene == 12 then
        if results[1] ~= 1 then
            -- The reward window closed (four results; a "no" before it gives none): the quest
            -- stays open.
            if #results > 2 and player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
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

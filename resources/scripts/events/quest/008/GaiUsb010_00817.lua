-- Quest: We'll Always Have Ul'dah
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 7f31fa4c (2026-12-26) (fixture tools/questkit/fixtures/817.json):
-- Sequence 0:
--   ACTOR0 (Detoh Moshroca): scene 0 (HIDE_HOTBAR, answered), 1 (HIDE_HOTBAR) -> accepted, sequence 1
-- Sequence 1:
--   walking into EVENTRANGE0: scene 2 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 13, vars 01 00 00 00 00 00
--   defeating 13, vars 02 00 00 00 00 00
--   ACTOR1 (Ul'dahn trader): scene 3 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_RESCUE_UNDER_MIDDLE), 4 (NO_DEFAULT_CAMERA | HIDE_HOTBAR) -> sequence 255, vars 00 10 00 00 00 00, notices [[0, [23001]]]
-- Sequence 255:
--   ACTOR0 (Detoh Moshroca): scene 9 (HIDE_HOTBAR, answered), 10 (HIDE_HOTBAR, answered) -> completed

-- By hand (2026-12-26), from the client's script: walking into EVENTRANGE0 brings out two enemies (UI8AL counts
-- them), and again who's gone until both have fallen. ACTOR1's scene 3 says so while they haven't, and nothing more
-- happens; not seen on retail, nor what ACTOR1 says in the last sequence (11). The other scenes are empty.
KILLS = { [ENEMY0] = true, [ENEMY1] = true }
TOTAL = 2
-- The key item's icon the notice carried on retail.
ITEM0_ICON = 23001

-- By hand (2026-12-26), from the client's script: walking into EVENTRANGE0 brings out two enemies (UI8AL counts
-- them), and again who's gone until both have fallen. ACTOR1's scene 3 says so while they haven't, and nothing more
-- happens; not seen on retail, nor what ACTOR1 says in the last sequence (11). The other scenes are empty.
KILLS = { [ENEMY0] = true, [ENEMY1] = true }
TOTAL = 2
-- The key item's icon the notice carried on retail.
ITEM0_ICON = 23001

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- The scene after a progress bar.
after_bar = nil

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

-- Every variable as the next sequence starts with it: none but UI8B, the key items carried on.
function nextSequence(player, sequence, items)
    for byte = 0, 5 do
        player:set_quest_var(EVENT_ID, byte, byte == 1 and items or 0)
    end
    player:quest_sequence(EVENT_ID, sequence)
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, 0, HIDE_HOTBAR)
    elseif sequence == 1 and BASE_ID == ACTOR1 then
        play(player, 3, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        play(player, 9, HIDE_HOTBAR)
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        play(player, 11, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onEnterTrigger(player, arg)
    if player:get_quest_sequence(EVENT_ID) == 1 and arg == EVENTRANGE0 and getVar(player, 0, false) < TOTAL then
        play(player, 2, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

function onEventActionCast(player)
    if after_bar ~= nil then
        local scene = after_bar
        after_bar = nil
        play(player, scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onBNpcKill(base_id, layout_id, player)
    local count = getVar(player, 0, false) + 1
    if player:get_quest_sequence(EVENT_ID) == 1 and KILLS[layout_id] and count <= TOTAL then
        setVar(player, 0, false, count)
    end
end

-- The reward's scene: a window that was closed leaves the quest open.
function reward(player, results)
    if results[1] == 1 then
        player:npc_trade_taken()
        player:finish_event()
        player:finish_quest(EVENT_ID, results[2] or 0)
        return
    end
    if player:get_quest_var(EVENT_ID, 0) ~= REWARD_CLOSED then
        player:set_quest_var(EVENT_ID, 0, REWARD_CLOSED)
    end
    player:finish_event()
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    if scene == 0 then
        if results[1] == 1 then
            play(player, 1, HIDE_HOTBAR)
            return
        end
    elseif scene == 1 then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif scene == 2 then
        for _, enemy in ipairs({ ENEMY0, ENEMY1 }) do
            player:spawn_quest_bnpc(enemy)
        end
    elseif scene == 3 then
        if getVar(player, 0, false) >= TOTAL then
            after_bar = 4
            player:event_action(EVENT_ACTION_RESCUE_UNDER_MIDDLE)
            return
        end
    elseif scene == 4 then
        player:event_notice(EVENT_ID, 0, { ITEM0_ICON })
        nextSequence(player, 255, 0x10) -- UI8BH: ITEM0
    elseif scene == 9 then
        -- 1 when the items were handed over, nothing when the trade window was closed.
        if results[1] == 1 then
            play(player, 10, HIDE_HOTBAR)
            return
        end
    elseif scene == 10 then
        reward(player, results)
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

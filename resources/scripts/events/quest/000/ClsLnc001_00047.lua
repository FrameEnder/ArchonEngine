-- Quest: Spear of the Fearless
--
-- Transcribed by questkit from the client's quest script (kawari-questdump) and Bob's Chronofoil capture 06fceab1 (2026-12-09) (fixture tools/questkit/fixtures/47.json):
-- Sequence 0:
--   ACTOR0 (Ywain): scene 0 (HIDE_HOTBAR, a yield) -> accepted, sequence 1, vars 00 00 02 00 00 00
-- Sequence 1:
--   key item 2000230 on EOBJECT3 (yarzon nest): scene 94 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 42, vars 00 00 12 00 00 00
--   defeating 42, vars 10 00 21 00 00 10, notices [[0, [1, 2]]]
--   key item 2000230 on EOBJECT2 (yarzon nest): scene 96 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 42, vars 10 01 21 00 00 10
--   defeating 42 -> sequence 2, vars 00 00 00 00 00 00, notices [[0, [2, 2]]]
-- Sequence 2:
--   ACTOR0 (Ywain): scene 5 (HIDE_HOTBAR) -> sequence 3, notices [[1, []]]
-- Sequence 3:
--   EOBJECT4 (collapsed pillar): scene 6 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_SHOR), 92 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 41, vars 11 00 00 00 00 80, notices [[2, [1, 3]]]
--   EOBJECT6 (collapsed pillar): scene 8 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_SHOR), 88 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 26, vars 21 01 00 00 00 a0, notices [[2, [2, 3]]]
--   EOBJECT5 (collapsed pillar): scene 7 (NO_DEFAULT_CAMERA | HIDE_HOTBAR), the bar (EVENT_ACTION_PROCESS_SHOR), 90 (NO_DEFAULT_CAMERA | HIDE_HOTBAR)
--   defeating 41 -> sequence 4, vars 00 00 00 00 00 00, notices [[2, [3, 3]]]
-- Sequence 4:
--   ACTOR1 (Jillian): scene 9 (0x402400) -> sequence 255, zone 133
-- Sequence 255:
--   ACTOR0 (Ywain): scene 10 (HIDE_HOTBAR, a yield) -> completed

-- What retail sets UI8A to when a reward window is closed (414, 680, 840, 855, 960.)
REWARD_CLOSED = 0x11

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- Which step of the quest this event is (the sequence notes above), the scene after a progress bar, and the reward
-- the player picked (the scenes after it show it.)
step = nil
after_bar = nil
chosen = 0
-- The nest or pillar this event is at (an index into NESTS or PILLARS.)
spot = nil

function play(player, scene, flags, params)
    current_scene = scene
    player:play_scene(scene, flags, params or {})
end

-- Quest variables: UI8A..F are bytes 0..5, H is the high nibble and L the low one.
function getVar(player, byte, high)
    local value = player:get_quest_var(EVENT_ID, byte)
    if high then
        return (value >> 4) & 0x0F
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

-- GetQuestBitFlag8(n): bit n of UI8F, counted from its top bit (retail's 0x10 for EOBJECT3's flag 4, 0x80 and 0xa0
-- for the pillars' 1 and 3.)
function hasFlag(player, n)
    return player:get_quest_var(EVENT_ID, 5) & (0x80 >> (n - 1)) ~= 0
end

function setFlag(player, n)
    player:set_quest_var(EVENT_ID, 5, player:get_quest_var(EVENT_ID, 5) | (0x80 >> (n - 1)))
end

function clearVars(player)
    for byte = 0, 5 do
        player:set_quest_var(EVENT_ID, byte, 0)
    end
end

-- Sequence 1, in any order (the client's IsAcceptEvent): the key item on any two of the four yarzon nests, each the
-- scene that sends its two yarzons, and their kills counted in the nest's nibble; the nest's flag (BitFlag8 1-4) is
-- set when both are down, UI8AH counts the nests done (todo 0, two of them) and UI8CL the key items left (the
-- client's GetEventItems; 2 on accepting, retail's vars.)
NESTS = {
    { eobject = "EOBJECT0", scene = 100, enemies = { "ENEMY0", "ENEMY1" }, byte = 0, high = false }, -- UI8AL
    { eobject = "EOBJECT1", scene = 98, enemies = { "ENEMY2", "ENEMY3" }, byte = 1, high = true }, -- UI8BH
    { eobject = "EOBJECT2", scene = 96, enemies = { "ENEMY4", "ENEMY5" }, byte = 1, high = false }, -- UI8BL
    { eobject = "EOBJECT3", scene = 94, enemies = { "ENEMY6", "ENEMY7" }, byte = 2, high = true }, -- UI8CH
}
NESTS_NEEDED = 2

-- Sequence 3, in any order: each collapsed pillar's scene, the bar, the scene that sends its enemy, and the kill in
-- the pillar's nibble and flag (BitFlag8 1-3); UI8AH counts them (todo 2, three.)
PILLARS = {
    { eobject = "EOBJECT4", scene = 6, after = 92, enemy = "ENEMY8", byte = 0, high = false }, -- UI8AL
    { eobject = "EOBJECT5", scene = 7, after = 90, enemy = "ENEMY9", byte = 1, high = true }, -- UI8BH
    { eobject = "EOBJECT6", scene = 8, after = 88, enemy = "ENEMY10", byte = 1, high = false }, -- UI8BL
}

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == nil and BASE_ID == ACTOR0 then
        step = 1
        play(player, 0, HIDE_HOTBAR)
        return
    elseif sequence == 2 and BASE_ID == ACTOR0 then
        step = 8
        play(player, 5, HIDE_HOTBAR)
        return
    elseif sequence == 3 then
        for n, pillar in ipairs(PILLARS) do
            if BASE_ID == _G[pillar.eobject] and not hasFlag(player, n) then
                step = 9
                spot = n
                play(player, pillar.scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
                return
            end
        end
    elseif sequence == 4 and BASE_ID == ACTOR1 then
        step = 15
        play(player, 9, DISABLE_STEALTH | CONDITION_CUTSCENE | HIDE_HOTBAR)
        return
    elseif sequence == 255 and BASE_ID == ACTOR0 then
        step = 16
        play(player, 10, HIDE_HOTBAR)
        return
    end
    player:finish_event()
end

function onEventItem(item, target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    step = nil
    if sequence == 1 and item == ITEM0 then
        for n, nest in ipairs(NESTS) do
            if BASE_ID == _G[nest.eobject] and not hasFlag(player, n) then
                step = 2
                spot = n
                play(player, nest.scene, NO_DEFAULT_CAMERA | HIDE_HOTBAR)
                return
            end
        end
    end
    player:finish_event()
end

function onBNpcKill(base_id, layout_id, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    if sequence == 1 then
        for n, nest in ipairs(NESTS) do
            for _, enemy in ipairs(nest.enemies) do
                if layout_id == _G[enemy] and not hasFlag(player, n) then
                    local count = getVar(player, nest.byte, nest.high) + 1
                    if count < #nest.enemies then
                        setVar(player, nest.byte, nest.high, count)
                        return
                    end
                    local done = getVar(player, 0, true) + 1
                    player:event_notice(EVENT_ID, 0, { done, NESTS_NEEDED })
                    if done == NESTS_NEEDED then
                        clearVars(player)
                        player:quest_sequence(EVENT_ID, 2)
                        return
                    end
                    setVar(player, 0, true, done)
                    setVar(player, nest.byte, nest.high, count)
                    setVar(player, 2, false, getVar(player, 2, false) - 1)
                    setFlag(player, n)
                    return
                end
            end
        end
    elseif sequence == 3 then
        for n, pillar in ipairs(PILLARS) do
            if layout_id == _G[pillar.enemy] and not hasFlag(player, n) then
                local done = getVar(player, 0, true) + 1
                player:event_notice(EVENT_ID, 2, { done, #PILLARS })
                if done == #PILLARS then
                    clearVars(player)
                    player:quest_sequence(EVENT_ID, 4)
                    return
                end
                setVar(player, 0, true, done)
                setVar(player, pillar.byte, pillar.high, 1)
                setFlag(player, n)
                return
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
        player:accept_quest(EVENT_ID)
        player:set_quest_var(EVENT_ID, 2, NESTS_NEEDED) -- UI8CL: the key items
        player:quest_sequence(EVENT_ID, 1)
    elseif step == 2 and spot ~= nil and scene == NESTS[spot].scene then
        -- Retail spawned the second yarzon first.
        local enemies = NESTS[spot].enemies
        for i = #enemies, 1, -1 do
            player:spawn_quest_bnpc(_G[enemies[i]])
        end
    elseif step == 8 and scene == 5 then
        player:event_notice(EVENT_ID, 1, {})
        player:quest_sequence(EVENT_ID, 3)
    elseif step == 9 and spot ~= nil and scene == PILLARS[spot].scene then
        after_bar = { scene = PILLARS[spot].after, flags = NO_DEFAULT_CAMERA | HIDE_HOTBAR }
        player:event_action(EVENT_ACTION_PROCESS_SHOR)
        return
    elseif step == 9 and spot ~= nil and scene == PILLARS[spot].after then
        player:spawn_quest_bnpc(_G[PILLARS[spot].enemy])
    elseif step == 15 and scene == 9 then
        player:quest_sequence(EVENT_ID, 255)
        player:finish_event()
        -- Where retail put the player (ActorSetPos; no pop range of the quest's.)
        player:change_territory(133, { x = 160.61, y = 15.5, z = -280.91 }, 0.003)
        return
    elseif step == 16 and scene == 10 then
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

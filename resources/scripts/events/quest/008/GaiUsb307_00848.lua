-- Quest: Battle Scars
--
-- Written from the client's quest script (kawari-questdump, 2026-11-05) and checked against Bob's Chronofoil captures
-- b766138c (2026-11-05, the whole quest on a Gladiator: its fixture is tools/questkit/fixtures/848.json), 811b6f1b
-- (an Arcanist, `848-811b6f1b.json`) and 62c1dfe4 (a White Mage, `848-62c1dfe4.json`):
-- Sequence 0:   ACTOR0 (Drest) offers it (scene 0, a yield: QuestOffer, 1 when accepted; the client turns it down
--               itself while QST_ACCEPT_CHECK, Not My War (847), is in the journal), then scene 1, where the client
--               accepts it: sequence 1.
-- Sequence 1:   the three palm wines, in any order. Each is searched while its own nibble is 0 and its BitFlag8 unset
--               (the client's IsAcceptEvent: EOBJECT0 UI8AL and flag 1, EOBJECT1 UI8BH and flag 2, EOBJECT2 UI8BL and
--               flag 3): its scene (2, 4 or 6, 0x2001, which only waits), EVENT_ACTION_SEARCH's bar, then its "found
--               it" scene (3, 5 or 7, 0x2001.) Then that nibble = 1 and its flag set, UI8AH (the count, the todo's)
--               and UI8CH (ITEM0, which the client lists from UI8CH in sequence 1) one more each, notice 0 [count, 3,
--               ITEM0's icon]. The third: every variable cleared and ITEM0 moved to UI8BH = 3 (where the client lists
--               it in sequence 255), sequence 255.
-- Sequence 255: ACTOR1 (Shamani Lohmani) takes ITEM0 (scene 8, NpcTrade in event mode: a yield, 1 when handed over)
--               and rewards it (scene 9, a yield: QuestReward, 1 and the optional item chosen.)

SCENE_OFFER = 0
SCENE_ACCEPTED = 1
SCENE_TRADE = 8
SCENE_REWARD = 9
OBJECT_FLAGS = HIDE_HOTBAR | NO_DEFAULT_CAMERA -- 0x2001 on retail

NOTICE_WINE = 0
WINES_NEEDED = 3
-- ITEM0's icon, as retail's notices carried it (Bob's Chronofoil capture b766138c.)
ITEM0_ICON = 25315

-- The palm wines: each one's scenes, its "searched" nibble (the byte and whether it's the high one) and its BitFlag8.
WINES = {
    { object = EOBJECT0, scene = 2, found = 3, byte = 0, high = false, flag = 1 },
    { object = EOBJECT1, scene = 4, found = 5, byte = 1, high = true, flag = 2 },
    { object = EOBJECT2, scene = 6, found = 7, byte = 1, high = false, flag = 3 },
}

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

function wineOf(base_id)
    for _, wine in ipairs(WINES) do
        if wine.object == base_id then
            return wine
        end
    end
    return nil
end

-- Whether the client offers this palm wine (its IsAcceptEvent.)
function searchable(player, wine)
    return getVar(player, wine.byte, wine.high) == 0 and not hasFlag(player, wine.flag)
end

-- Only the scene we last played may finish, in case the client reports a scene through both yield and return.
current_scene = nil
-- The palm wine being searched in this event.
searching = nil

function play(player, scene, flags)
    current_scene = scene
    player:play_scene(scene, flags, {})
end

function onTalk(target, player)
    local sequence = player:get_quest_sequence(EVENT_ID)
    local wine = wineOf(BASE_ID)

    if sequence == nil and BASE_ID == ACTOR0 then
        play(player, SCENE_OFFER, HIDE_HOTBAR)
    elseif sequence == 1 and wine ~= nil and searchable(player, wine) then
        searching = wine
        play(player, wine.scene, OBJECT_FLAGS)
    elseif sequence == 255 and BASE_ID == ACTOR1 then
        play(player, SCENE_TRADE, HIDE_HOTBAR)
    else
        player:finish_event()
    end
end

-- The search bar finished: the palm wine's "found it" scene.
function onEventActionCast(player)
    if player:get_quest_sequence(EVENT_ID) ~= 1 or searching == nil then
        player:finish_event()
        return
    end
    play(player, searching.found, OBJECT_FLAGS)
end

-- One more palm wine found.
function found(player, wine)
    local count = getVar(player, 0, true) + 1
    player:event_notice(EVENT_ID, NOTICE_WINE, { count, WINES_NEEDED, ITEM0_ICON })
    if count >= WINES_NEEDED then
        for byte = 0, 5 do
            player:set_quest_var(EVENT_ID, byte, 0)
        end
        setVar(player, 1, true, WINES_NEEDED) -- UI8BH: ITEM0, as the client lists it in sequence 255
        player:quest_sequence(EVENT_ID, 255)
        return
    end
    setVar(player, wine.byte, wine.high, 1)
    setVar(player, 0, true, count) -- UI8AH: the count
    setVar(player, 2, true, getVar(player, 2, true) + 1) -- UI8CH: ITEM0
    setFlag(player, wine.flag)
end

function sceneFinished(scene, results, player)
    if scene ~= current_scene then
        return
    end
    current_scene = nil

    if scene == SCENE_OFFER then
        if results[1] == 1 then
            play(player, SCENE_ACCEPTED, HIDE_HOTBAR)
            return
        end
    elseif scene == SCENE_ACCEPTED then
        player:accept_quest(EVENT_ID)
        player:quest_sequence(EVENT_ID, 1)
    elseif searching ~= nil and scene == searching.scene then
        -- The bar, then the "found it" scene (onEventActionCast.)
        player:event_action(EVENT_ACTION_SEARCH)
        return
    elseif searching ~= nil and scene == searching.found then
        local wine = searching
        searching = nil
        found(player, wine)
    elseif scene == SCENE_TRADE then
        if results[1] == 1 then
            play(player, SCENE_REWARD, HIDE_HOTBAR)
            return
        end
    elseif scene == SCENE_REWARD then
        if results[1] == 1 then
            player:npc_trade_taken()
            player:finish_quest(EVENT_ID, results[2])
        end
    end

    player:finish_event()
end

function onYield(scene, id, results, player)
    sceneFinished(scene, results, player)
end

function onReturn(scene, results, player)
    sceneFinished(scene, results, player)
end

-- Potions that give an enemy a status (STATUS_POTIONS in StatusPotion.lua.)
ITEM_ACTION_TYPE_STATUS_POTION = 841
ITEM_ACTION_TYPE_STATUS_REMOVAL = 842
ITEM_ACTION_TYPE_FOOD = 844
ITEM_ACTION_TYPE_FOOD_2 = 845
ITEM_ACTION_TYPE_FOOD_3 = 846
FOOD_HQ_PARAM = 10000
ITEM_ACTION_TYPE_HP_POTION = 847
ITEM_ACTION_TYPE_MP_POTION = 848
ITEM_ACTION_TYPE_ELIXIR = 849
ITEM_ACTION_TYPE_GYSHAL_GREENS = 851
ITEM_ACTION_TYPE_MINION = 853
ITEM_ACTION_TYPE_BUDDY_EQUIP = 1013
ITEM_ACTION_TYPE_MOUNT = 1322
-- Secret recipe books: the SecretRecipeBook row in Data[0].
ITEM_ACTION_TYPE_RECIPE_BOOK = 2136
-- Framer's kits: AdditionalData is the kit.
ITEM_ACTION_TYPE_FRAMERS_KIT = 29459
-- Cordials: the GP in Data[0].
ITEM_ACTION_TYPE_CORDIAL = 1055
ITEM_ACTION_TYPE_FANTASIA = 1326 -- this is also used elsewhere, not sure what
-- Items that teach an unlock link: emotes, hairstyles and many others.
ITEM_ACTION_TYPE_UNLOCK_LINK = 2633
ITEM_ACTION_TYPE_THAVNAIRIAN_ONION = 3292 -- the Thavnairian Onion's ItemAction (530)
ITEM_ACTION_TYPE_TRIPLE_TRIAD_CARD = 3357
ITEM_ACTION_TYPE_ORNAMENT = 20086
ITEM_ACTION_TYPE_ORCHESTRION = 25183
ITEM_ACTION_TYPE_FACEWEAR = 37312
-- A Beastmaster's gourd: the beast (XBMPet row) in Data[0] (the Cu Sith Gourd's, Bob's Chronofoil capture 811cb228.)
ITEM_ACTION_TYPE_BEAST = 50454
-- Aetheryte tickets (the Vesper Bay Aetheryte Ticket's ItemAction; also the Action its 5 s cast is.)
ITEM_ACTION_TYPE_TELEPORT_TICKET = 9994
-- Also an unlock link (the client checks it the same way as 2633.)
ITEM_ACTION_TYPE_UNLOCK_LINK_2 = 43141
-- MGP Vouchers: Data[0] is the MGP (ItemAction 628, the MGP Voucher from Scratch It Rich: 100.)
ITEM_ACTION_TYPE_MGP_VOUCHER = 3800
-- Coffers: ItemAction 388 (every gear coffer, also the ward potions) and 2462 have this action.
ITEM_ACTION_TYPE_COFFER = 4647
-- And the sets of arms, attire and accessories (ItemAction 1085.)
ITEM_ACTION_TYPE_COFFER_2 = 29153

ITEM_ACTION_TYPE_PHOENIX_DOWN = 43336
-- Company Seal Vouchers: Data[0] is the seals.
ITEM_ACTION_TYPE_SEAL_VOUCHER = 41120
-- Fireworks, crackers, confetti and other things used for show: one is used up each time (retail's 25005, action 944.)
FOR_SHOW = {
    [852] = true, -- Storm Tracer and the like
    [944] = true, -- confetti, Icarus Wing and the like
    [2634] = true, -- Reagan Pepper
    [2645] = true, -- Realm Reborn Red
    [5136] = true, -- Heavenscracker
    [31315] = true, -- Fieldcracker
    [32865] = true, -- Tropicracker
    [34493] = true, -- Seacracker
    [36120] = true, -- Islecracker
    [43258] = true, -- Fortune Carrot
    [44290] = true, -- DAM
}

-- Items that teach something, by ItemAction type: what they teach, and where its ID is (the ItemAction's Data[0], or
-- the item's AdditionalData). These are the types the client's own "already learned" check knows
-- (UIState::IsItemActionUnlocked), with the same IDs. Using one teaches it and uses the item up.
LEARNED_FROM_ITEMS = {
    [ITEM_ACTION_TYPE_MINION] = { kind = "minion", from = "data" },
    [ITEM_ACTION_TYPE_BUDDY_EQUIP] = { kind = "buddy_equip", from = "data" },
    [ITEM_ACTION_TYPE_MOUNT] = { kind = "mount", from = "data" },
    [ITEM_ACTION_TYPE_UNLOCK_LINK] = { kind = "unlock", from = "data" },
    [ITEM_ACTION_TYPE_UNLOCK_LINK_2] = { kind = "unlock", from = "data" },
    [ITEM_ACTION_TYPE_TRIPLE_TRIAD_CARD] = { kind = "triple_triad_card", from = "additional" },
    [ITEM_ACTION_TYPE_ORNAMENT] = { kind = "ornament", from = "data" },
    [ITEM_ACTION_TYPE_ORCHESTRION] = { kind = "orchestrion", from = "additional" },
    [ITEM_ACTION_TYPE_FACEWEAR] = { kind = "glasses", from = "additional" },
    [ITEM_ACTION_TYPE_BEAST] = { kind = "beast", from = "data" },
    [ITEM_ACTION_TYPE_RECIPE_BOOK] = { kind = "recipe_book", from = "data" },
    [ITEM_ACTION_TYPE_FRAMERS_KIT] = { kind = "framers_kit", from = "additional" },
    -- Certifications (the Ishgardian Restoration's, contests'): the achievement in Data[0], by their descriptions.
    [18083] = { kind = "achievement", from = "data" },
}

-- An item that does its work through its script: one is used up as its effect comes (`player:use_up_item`), before
-- it, as retail's were (its slot, an InventoryTransaction and its finish, then the ActionEffect: a Cordial, food, a
-- potion, confetti and Gysahl Greens in Bob's Chronofoil captures.) Until 2026-12-28 only the greens were.
local function use_up(player, script, arg)
    player:use_up_item()
    return runAction(script, arg)
end

-- This is called whenever the client tries to use an item
-- `hq`: the HQ copy (the client asked for it as the ID plus 1,000,000); `action_data` is the ItemAction's DataHQ then,
-- where it has one.
function dispatchItem(player, id, action_type, action_data, additional_data, is_misc, hq)
    local has_vfx = action_data[1] ~= 0
    local learned = LEARNED_FROM_ITEMS[action_type]
    if action_type == ITEM_ACTION_TYPE_COFFER or action_type == ITEM_ACTION_TYPE_COFFER_2 then
        return runAction("items/Coffer.lua", id)
    elseif learned ~= nil then
        local learned_id = learned.from == "data" and action_data[1] or additional_data
        player:learn_from_item(learned.kind, learned_id, id)
        return runAction("items/GenericNoEffect.lua", 0)
    elseif action_type == ITEM_ACTION_TYPE_FANTASIA then
        return use_up(player, "items/Fantasia.lua", 0)
    -- Combat items (ItemAction Data: action_data[1] is Data[0].)
    elseif action_type == ITEM_ACTION_TYPE_HP_POTION then
        return use_up(player, "items/Potion.lua", action_data[1] * 65536 + action_data[2])
    elseif action_type == ITEM_ACTION_TYPE_MP_POTION then
        return use_up(player, "items/Ether.lua", action_data[1] * 65536 + action_data[2])
    elseif action_type == ITEM_ACTION_TYPE_ELIXIR then
        -- Data: the percentage of max HP and its cap, a 0, the percentage of max MP and its cap.
        local hp = math.min(math.floor(player.max_hp * action_data[1] / 100), action_data[2])
        local mp = math.min(math.floor(player.max_mp * action_data[4] / 100), action_data[5])
        return use_up(player, "items/Elixir.lua", hp + mp * 65536)
    elseif action_type == ITEM_ACTION_TYPE_CORDIAL then
        return use_up(player, "items/Cordial.lua", action_data[1])
    elseif action_type == ITEM_ACTION_TYPE_STATUS_REMOVAL then
        return use_up(player, "items/StatusRemoval.lua", action_data[1])
    elseif action_type == ITEM_ACTION_TYPE_STATUS_POTION then
        return use_up(player, "items/StatusPotion.lua", id)
    elseif action_type == ITEM_ACTION_TYPE_PHOENIX_DOWN then
        return use_up(player, "items/PhoenixDown.lua", 0)
    elseif action_type == ITEM_ACTION_TYPE_SEAL_VOUCHER then
        player:redeem_seal_voucher(id, action_data[1])
        return runAction("items/GenericNoEffect.lua", 0)
    elseif action_type == ITEM_ACTION_TYPE_FOOD or action_type == ITEM_ACTION_TYPE_FOOD_2
        or action_type == ITEM_ACTION_TYPE_FOOD_3 then
        -- Well Fed's param is the ItemFood row, plus 10000 for HQ food (retail's 10427, Bob's capture cc26e0ea.)
        local row = action_data[2] + (hq and FOOD_HQ_PARAM or 0)
        return use_up(player, "items/Food.lua", row + action_data[3] * 65536)
    elseif action_type == ITEM_ACTION_TYPE_GYSHAL_GREENS then
        return use_up(player, "items/GyshalGreens.lua", additional_data)
    elseif action_type == ITEM_ACTION_TYPE_TELEPORT_TICKET then
        return runAction("items/TeleportTicket.lua", id)
    elseif action_type == ITEM_ACTION_TYPE_MGP_VOUCHER then
        player:redeem_mgp_voucher(id, action_data[1])
        return runAction("items/GenericNoEffect.lua", 0)
    elseif action_type == ITEM_ACTION_TYPE_THAVNAIRIAN_ONION then
        player:feed_companion_onion(id)
        return runAction("items/GenericNoEffect.lua", 0)
    elseif FOR_SHOW[action_type] then
        if has_vfx then
            return use_up(player, "items/GenericVfx.lua", action_data[1])
        end
        return use_up(player, "items/GenericNoEffect.lua", 0)
    -- Otherwise, check if our item belongs to the Seasonal Miscellany or Miscellany item categories and has a vfx or not. Examples of ones that do play vfx: DAM, peach confetti. Examples of ones that don't play vfx: Realm Reborn Red, Heavenscracker.
    -- TODO: This may not be the best way but this seems to work for now
    elseif is_misc and has_vfx then
        return runAction("items/GenericVfx.lua", action_data[1])
    elseif is_misc and not has_vfx then
        return runAction("items/GenericNoEffect.lua", 0)
    else
        player:send_message("Unhandled item type: "..action_type.." (item id: "..id..")")
    end

    return nil
end

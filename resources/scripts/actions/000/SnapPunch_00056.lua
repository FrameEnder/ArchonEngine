-- Snap Punch (Lv. 6): changes to opo-opo form.
-- Coeurl's Fury (the gauge's "coeurl_fury") adds 150, the target's flank 60 (retail's bonus was 20
-- on 290 and 13 on 440).
-- NPCs use this ID too (quest battles): they keep NPC_POTENCY and nothing else, see isPlayerCaster.
-- Potencies: the game's own tooltips (7.x), by level.
local NPC_POTENCY = 230
local POTENCY = { { 84, 270 }, { 1, 230 } }
local FORM_DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if isPlayerCaster(player) then
        mnkBeastChakra(effects, player, 3)
    end
    mnkUsePerfectBalance(effects, player)
    if not isPlayerCaster(player) then
        effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, NPC_POTENCY))
        mnkShift(effects, player, STATUS_OPO_OPO_FORM)
        return effects
    end

    local potency = tierPotency(player, POTENCY)
    -- Coeurl's Fury: 150 more (Demolish gives two.)
    if mnkSpendFury(effects, player, "coeurl_fury") then
        potency = potency + 150
    end
    local bonus
    potency, bonus = sidedPotency(player, potency, potency, "flank", 60)
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, potency), bonus)
    mnkShift(effects, player, STATUS_OPO_OPO_FORM)

    return effects
end

-- Corps-a-corps, X'rhun's in The Crimson Duelist (quest battle 161, BNpcBase 6798): piercing, 209 to 226 to whom
-- he's fighting and those between (the sheet's line, 4 yalms wide), and he leaps to them (`npc_behavior::NPC_LEAPS`;
-- its timeline's `recorded_amounts` scale it; nine of nine, Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_PIERCING, physicalDamage(player, POTENCY))

    return effects
end

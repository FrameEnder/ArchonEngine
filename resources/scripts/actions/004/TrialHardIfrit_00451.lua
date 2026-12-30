-- Ifrit's auto-attack (the Bowl of Embers (Hard), BNpcBase 209): a cone of 8 yalms before him, 120 degrees
-- (`action_areas.json`): 513 to 631 on a tank, 1018 to 1092 on two who weren't (Bob's Chronofoil capture f7428381 of
-- 2026-12-30.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, POTENCY))

    return effects
end

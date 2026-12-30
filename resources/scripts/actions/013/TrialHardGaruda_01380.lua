-- Downburst (the Howling Eye (Hard), Garuda and her sisters): instant, a cone of 10 yalms before her, 120 degrees,
-- monoliths too: 1649 to 1873 to those who weren't tanks (Bob's Chronofoil capture f7428381 of 2026-12-30, 11 uses.)
-- The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, POTENCY))

    return effects
end

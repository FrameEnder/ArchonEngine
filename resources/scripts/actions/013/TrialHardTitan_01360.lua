-- Titan's Rock Buster (the Navel (Hard), BNpcBase 247): instant, a cone of 6 yalms before him, 120 degrees: 1368 to
-- 1456 on a tank (Bob's Chronofoil capture 4e6e5a6c of 2026-12-30, 5 uses.) The hit is scaled to the timeline's
-- recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, POTENCY))

    return effects
end

-- Titan's Mountain Buster (the Navel (Hard), BNpcBase 247): instant, a cone of 16 yalms before him, 120 degrees:
-- 3116 and 3148 on a tank, 6212 on a Sage (Bob's Chronofoil captures 4e6e5a6c and 1fe61bf6 of 2026-12-30.) The hit
-- is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, POTENCY))

    return effects
end

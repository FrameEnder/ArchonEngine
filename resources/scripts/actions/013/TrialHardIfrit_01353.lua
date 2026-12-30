-- Ifrit's Incinerate (the Bowl of Embers (Hard), BNpcBase 209): instant, a cone of 10 yalms before him, 120 degrees:
-- 1264 to 1346 on his tank, 2337 on a Viper it caught (Bob's Chronofoil capture f7428381 of 2026-12-30, 7 uses.) The
-- hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BREATH, magicalDamage(player, POTENCY))

    return effects
end

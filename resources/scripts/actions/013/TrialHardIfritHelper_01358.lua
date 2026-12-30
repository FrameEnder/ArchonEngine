-- Ifrit's helpers' Eruption (the Bowl of Embers (Hard), BNpcBase 434): a 2.7 s cast, 8 yalms round a spot: 1485 the
-- most to a White Mage (Bob's Chronofoil capture f7428381 of 2026-12-30, 14 uses.) The hit is scaled to the
-- timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): the auto-attack of the second wave's moogle from a
-- distance (BNpcBase 14623), every 3.0 s: 574 to 611 to a tank. From Bob's Chronofoil capture a6893e03 (2026-12-02,
-- visit 0.15: one run, eight players at level 50). The timeline's `recorded_amounts` scale it.

local POTENCY = 110

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

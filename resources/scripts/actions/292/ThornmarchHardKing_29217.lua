-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): the king's 29217 (BNpcBase 14627), a 5.7 s cast
-- begun 4.8 s after he comes: 1984 to 2204 to those who weren't tanks and 1261, 1262 to the tanks, all eight. From
-- Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run, eight players at level 50). The timeline's
-- `recorded_amounts` scale it.

local POTENCY = 500

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

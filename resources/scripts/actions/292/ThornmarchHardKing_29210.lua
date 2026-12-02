-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): the king's 29210 (BNpcBase 14627), a 4.7 s cast:
-- 984 to 1362 to those who weren't tanks and 465 to 762 to the tanks, all eight, twice. From Bob's Chronofoil
-- capture a6893e03 (2026-12-02, visit 0.15: one run, eight players at level 50). The timeline's `recorded_amounts`
-- scale it.

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

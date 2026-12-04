-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): the auto-attack of the second wave's other moogle
-- (BNpcBase 14623), a shot with a range of 25 by the Action sheet, though it walked up to its target in both runs
-- (1.0 to 5.1 yalms), every 3.0 s: 472 to 611 to a tank. From Bob's Chronofoil capture a6893e03 (2026-12-02,
-- visit 0.15: one run, eight players at level 50). The timeline's `recorded_amounts` scale it.

local POTENCY = 110

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    -- (A shot: its effects' type byte in both runs.)
    effects:damage(DAMAGE_TYPE_SHOT, magicalDamage(player, POTENCY))

    return effects
end

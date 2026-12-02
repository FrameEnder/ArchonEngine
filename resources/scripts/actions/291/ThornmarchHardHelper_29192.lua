-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): the helpers' 29192, a 5.7 s cast on each of the
-- party with Lockon 311 over them, 1.07 s after base 14623's 29191: 6 yalms round each as it lands (the Action
-- sheet's area), 1067 to 1558 to those who weren't tanks and 439 to 718 to the tanks, each of the sixteen on its own
-- one alone. From Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run, eight players at level 50).
-- `Helper_9020.json`'s `recorded_amounts` scale it.

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

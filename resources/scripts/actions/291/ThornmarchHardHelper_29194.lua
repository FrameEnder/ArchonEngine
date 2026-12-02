-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): a helper's 29194 from a tower 10 yalms north, east,
-- south or west of the middle, 8.05 s after the towers come: 164 to 294 to the one or two standing in it (5 yalms,
-- the Action sheet's area), and effect 16 with 1232 to one of them (not understood.) From Bob's Chronofoil capture
-- a6893e03 (2026-12-02, visit 0.15: one run, eight players at level 50). `Helper_9020.json`'s `recorded_amounts`
-- scale it.

local POTENCY = 80

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

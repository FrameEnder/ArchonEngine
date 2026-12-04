-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): base 14626's 29214, a 4.7 s cast on its target with
-- Lockon 218 over them (the timeline's): 2027 to a tank. From Bob's Chronofoil capture a6893e03 (2026-12-02, visit
-- 0.15: one run, eight players at level 50). The timeline's `recorded_amounts` scale it.

local POTENCY = 600

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    -- (Piercing: its effect's type byte.)
    effects:damage(DAMAGE_TYPE_PIERCING, magicalDamage(player, POTENCY))

    return effects
end

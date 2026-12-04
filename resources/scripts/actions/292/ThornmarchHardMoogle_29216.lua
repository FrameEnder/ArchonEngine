-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): base 14620's 29216, a 2.7 s cast, 6 yalms round it
-- (the Action sheet's area; Boss Mod's 6): it caught no one the once it was cast (the nearest stood 6.6 yalms off),
-- so its damage is a guess, as 29215's. From Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run,
-- eight players at level 50).

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    -- (Slashing, by the Action sheet's AttackType 1, as 29215.)
    effects:damage(DAMAGE_TYPE_SLASHING, magicalDamage(player, POTENCY))

    return effects
end

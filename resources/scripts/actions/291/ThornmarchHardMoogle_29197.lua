-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): bases 14620's and 14621's 29197, an 8.7 s cast, 20
-- yalms round each, 2.5 and 5.0 s after the king's 29196: 1193 to a tank and 3197 to a player who had status 1789
-- from the king's, each with 1789 for 60 s; the second caught no one. From Bob's Chronofoil capture a6893e03
-- (2026-12-02, visit 0.15: one run, eight players at level 50). The timeline's `recorded_amounts` scale it.

local POTENCY = 500

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    -- Status 1789 for 60 s on whoever it catches (count 1), every time.
    effects:gain_effect(1789, 1, 60.0)

    return effects
end

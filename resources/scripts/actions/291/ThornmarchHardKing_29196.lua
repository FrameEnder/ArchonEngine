-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): the king's 29196 (BNpcBase 14627), an 8.7 s cast,
-- 20 yalms round his middle (the Action sheet's CastType 2; the two it caught stood 16.5 and 19.1 yalms from him,
-- the six it didn't 20.3 to 23.5): 1721 to a Monk and 2365 to a Summoner who had one Vulnerability Up, each given
-- one more for 60 s. Two of the seven cast the same round themselves 2.5 and 5.0 s after him
-- (29197). From Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run, eight players at level 50). The
-- timeline's `recorded_amounts` scale it.

local POTENCY = 500

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    -- (Slashing: its effects' type byte in both runs.)
    effects:damage(DAMAGE_TYPE_SLASHING, magicalDamage(player, POTENCY))
    -- Vulnerability Up (1789) for 60 s on whoever it catches, one more each time (the server counts them:
    -- `modifiers::VULNERABILITY_UP`); retail's effect had 20 for its first byte.
    effects:gain_effect(1789, 1, 60.0, 20)

    return effects
end

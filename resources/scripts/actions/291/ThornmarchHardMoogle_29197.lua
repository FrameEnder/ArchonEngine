-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): bases 14620's and 14621's 29197, an 8.7 s cast, 20
-- yalms round each one's middle, 2.5 and 5.0 s after the king's 29196: 1193 to a tank and 3197 to a Summoner who had
-- two Vulnerability Up by then (1.4 times what they'd have taken), each given one more for 60 s; the second caught
-- no one. From Bob's Chronofoil capture a6893e03
-- (2026-12-02, visit 0.15: one run, eight players at level 50). The timeline's `recorded_amounts` scale it.

local POTENCY = 500

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    -- (Slashing: its effects' type byte.)
    effects:damage(DAMAGE_TYPE_SLASHING, magicalDamage(player, POTENCY))
    -- Vulnerability Up (1789) for 60 s on whoever it catches, one more each time (the server counts them:
    -- `modifiers::VULNERABILITY_UP`); retail's effect had 20 for its first byte.
    effects:gain_effect(1789, 1, 60.0, 20)

    return effects
end

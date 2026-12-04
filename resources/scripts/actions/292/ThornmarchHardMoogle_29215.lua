-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): base 14621's 29215, a 4.7 s cast, a quarter circle
-- 20 yalms long before it (Boss Mod's angle, `public_action_areas.json`): 1741 and status 1789 for 60 s to the one
-- it caught; its second caught no one. From Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run,
-- eight players at level 50). The timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    -- (Slashing: its effect's type byte.)
    effects:damage(DAMAGE_TYPE_SLASHING, magicalDamage(player, POTENCY))
    -- Vulnerability Up (1789) for 60 s on whoever it catches, one more each time (the server counts them:
    -- `modifiers::VULNERABILITY_UP`); retail's effect had 20 for its first byte.
    effects:gain_effect(1789, 1, 60.0, 20)

    return effects
end

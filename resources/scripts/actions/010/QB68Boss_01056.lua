-- Parley in the Sagolii's boss's 1056 (quest battle 68, BNpcBase 1663): a 3.7 s cast on himself that gave him statuses
-- 293 and 294 (Bob's Chronofoil capture da424662 of 2026-11-12, the ActionEffect, about 20 % health). Quest battle 89's
-- first (BNpcBase 3101) has it too, under a tenth of his health: both statuses for 60 s (the EffectResult; Bob's
-- capture 77411363 of 2026-12-15), and his next 1098 was a 1.16 s cast for its 2.2. What else they do isn't known.
local DURATION = 60.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(293, 0, DURATION)
    effects:gain_effect_self(294, 0, DURATION)

    return effects
end

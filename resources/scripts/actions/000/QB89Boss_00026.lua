-- Quest battle 89's first (BNpcBase 3101, Guardian of Eorzea) uses 26 on himself as he takes the fight up the second
-- time: status 381 with param 100 and no timer (the ActionEffect's entry and its EffectResult; Bob's Chronofoil
-- captures 440a1109, 7e2f73f6 and 77411363 of 2026-12-15, once each). Under it each swing of his that lands carries
-- a second damage entry and one naming action 193, 27 times of 27 (`action::sword_oath_swing`).
local STATUS = 381
local PARAM = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(STATUS, PARAM, 0.0)

    return effects
end

-- Quest battle 89's first (BNpcBase 3101, Guardian of Eorzea) uses 26 on himself as he takes the fight up the second
-- time: status 381 with param 100 and no timer (the ActionEffect's entry and its EffectResult; Bob's Chronofoil
-- capture 440a1109 of 2026-12-15, once). What the status does to his hits wasn't measured: one swing followed it.
local STATUS = 381
local PARAM = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(STATUS, PARAM, 0.0)

    return effects
end

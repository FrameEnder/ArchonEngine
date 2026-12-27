-- Vercure, X'rhun's in The Crimson Duelist (quest battle 161, BNpcBase 6798): a 3.7 s cast on the player or himself,
-- 1587 to 1703 back (2471 the once it was critical), and Dualcast on himself (1249) as from any cast; under one it's
-- at once and spends it (its timeline's `recorded_amounts` scale it; fourteen of fourteen, Bob's Chronofoil capture
-- 5f05f877 of 2026-12-27.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heal(healAmount(player, POTENCY))
    rdmDualcast(effects, player, false)

    return effects
end

-- Overheat, a magitek colossus's (The Reason Roaille, quest battle 101, BNpcBase 3510): no cast, on itself, Boost (203)
-- at 150 for 30 s, which its next special attack spends (`modifiers::boost`; Bob's Chronofoil captures 5458beb9,
-- 7c9fbc6d and 2541c877 of 2026-12-25, four times.)
local BOOST = 203
local PARAM = 150
local DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(BOOST, PARAM, DURATION)

    return effects
end

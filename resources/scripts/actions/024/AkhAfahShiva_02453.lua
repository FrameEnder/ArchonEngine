-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): she takes her staff (no cast): status 527 on herself, a
-- tenth more damage dealt (its first byte), till 3199 takes it away. From Bob's Chronofoil capture d47efb6a
-- (2026-12-24, one pull, a clear). Its area and cast are the Action sheet's.

local STATUS = 527
local STATUS_PERCENT = 10
local MODEL_STATE = 86

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, 0, 0.0, STATUS_PERCENT)
    effects:model_state(MODEL_STATE)

    return effects
end

-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): she takes her sword (no cast): status 526 on herself
-- (first bytes 44 and 246, a tenth off what she takes), which gives her health back, 287 to 314 every 3 s
-- (ActorControl 1540), till 2452 takes it away. From Bob's Chronofoil captures d47efb6a, 0053823a and 6064cd09
-- (2026-12-24, one pull each, all clears). Its area and cast are the Action sheet's.

local STATUS = 526
local STATUS_BYTES = { 44, 246 }
local TICK = 300
local MODEL_STATE = 84

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heal_over_time(STATUS, 0.0, TICK, STATUS_BYTES[1], STATUS_BYTES[2])
    effects:model_state(MODEL_STATE)

    return effects
end

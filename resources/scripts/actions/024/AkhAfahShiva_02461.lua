-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): 1.7 s, on herself: status 443, three hundredths more
-- damage dealt for each she has (its first byte; `modifiers::COUNTED`), one more every time and for good. From Bob's
-- Chronofoil captures d47efb6a, 0053823a and 6064cd09 (2026-12-24, one pull each, all clears). Its area and cast are
-- the Action sheet's.

local STATUS = 443
local STATUS_PERCENT = 3

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, 1, 0.0, STATUS_PERCENT)

    return effects
end

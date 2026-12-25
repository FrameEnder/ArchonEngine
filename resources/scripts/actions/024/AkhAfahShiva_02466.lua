-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): 8.7 s from the middle, everyone: status 487, which holds
-- them where they are (`modifiers::INCAPACITATED`) for 20 s or till her 2442, 41 to 76 every 3 s, no damage of its
-- own. From Bob's Chronofoil captures d47efb6a, 0053823a and 6064cd09 (2026-12-24, one pull each, all clears). Its
-- area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local STATUS = 487
local SECONDS = 20.0
local TICK = 69

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage_over_time(STATUS, SECONDS, TICK, 1, TICK)

    return effects
end

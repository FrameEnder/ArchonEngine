-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): 4.93 s after her 2466 landed, on everyone, no cast: 1570
-- to 1830 (974 to 1060 to the tanks), and their status 487 is gone. From Bob's Chronofoil captures d47efb6a, 0053823a
-- and 6064cd09 (2026-12-24, one pull each, all clears). Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 200
local FROZEN = 487

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:lose_effect(FROZEN, 1)

    return effects
end

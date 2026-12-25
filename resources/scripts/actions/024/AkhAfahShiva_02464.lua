-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): with her sword, everyone within 20 yalms, no cast: 207 to
-- 309 and the Knockback sheet's row 2 (72 to 176 to the tanks.) From Bob's Chronofoil captures d47efb6a, 0053823a and
-- 6064cd09 (2026-12-24, one pull each, all clears). Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 30
local KNOCKBACK = 2

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, player.parameters:calc_physical_damage(POTENCY))
    effects:knockback(KNOCKBACK)

    return effects
end

-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): her auto-attack with her sword (`autoattacks_with`,
-- status 526), slashing: 1204 and 845 to the tank unblocked (five.) From Bob's Chronofoil capture d47efb6a
-- (2026-12-24, one pull, a clear). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale
-- it.

local POTENCY = 110

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

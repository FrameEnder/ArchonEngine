-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): her auto-attack with her staff (`autoattacks_with`,
-- status 527), blunt: 1274 to 1858 to the tank unblocked (ten in all.) From Bob's Chronofoil captures d47efb6a,
-- 0053823a and 6064cd09 (2026-12-24, one pull each, all clears). Its area and cast are the Action sheet's; the
-- timeline's `recorded_amounts` scale it.

local POTENCY = 110

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

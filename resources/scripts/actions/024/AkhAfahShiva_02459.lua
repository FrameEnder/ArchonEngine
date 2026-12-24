-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): her auto-attack with her staff (`autoattacks_with`,
-- status 527), blunt: 1274 and 1286 to the tank, 2017 critical (four.) From Bob's Chronofoil capture d47efb6a
-- (2026-12-24, one pull, a clear). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale
-- it.

local POTENCY = 110

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

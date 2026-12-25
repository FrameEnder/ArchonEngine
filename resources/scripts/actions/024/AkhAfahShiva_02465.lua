-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): with her sword, a cone of 8 yalms, 2.7 s. She fell
-- casting it: what it does wasn't seen, and the damage is a guess. From Bob's Chronofoil captures d47efb6a, 0053823a
-- and 6064cd09 (2026-12-24, one pull each, all clears). Its area and cast are the Action sheet's.

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

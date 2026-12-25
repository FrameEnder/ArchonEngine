-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): a cone before her with her sword, 12 yalms, no cast:
-- 3366, 3610 and 3775 to the tank it's for, 6837 past a shield to a damage dealer in it, 9139 to a healer. From Bob's
-- Chronofoil captures d47efb6a, 0053823a and 6064cd09 (2026-12-24, one pull each, all clears). Its area and cast are
-- the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

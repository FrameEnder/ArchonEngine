-- The Akh Afah Amphitheatre (Hard): a helper's (BNpcBase 3106), 2.7 s, 6 yalms round one of the party: 1565 to 2024
-- to the damage dealers and healers, 794 to 1267 to a tank. From Bob's Chronofoil captures d47efb6a, 0053823a and
-- 6064cd09 (2026-12-24, one pull each, all clears). Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 200

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

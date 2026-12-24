-- The Akh Afah Amphitheatre (Hard): a helper's (BNpcBase 3106), 2.7 s, 6 yalms round one of the party: 1575 to 1651
-- to the damage dealers and healers, 1267 to a tank. From Bob's Chronofoil capture d47efb6a (2026-12-24, one pull, a
-- clear). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 200

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

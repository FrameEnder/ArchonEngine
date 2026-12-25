-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): with her staff, everyone round her, no cast, as 2464 is
-- with her sword but with no knockback: 960 to a healer and 774 to her tank, less to six whom shields covered (once,
-- in Bob's Chronofoil capture 6064cd09 of 2026-12-24.) Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

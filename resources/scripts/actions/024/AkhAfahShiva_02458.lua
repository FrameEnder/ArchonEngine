-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): her auto-attack with neither weapon
-- (`autoattack_action_id`), ice magic: 1243 to 1393 to the tank unblocked (twelve.) From Bob's Chronofoil capture
-- d47efb6a (2026-12-24, one pull, a clear). Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 110

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

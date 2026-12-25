-- The Reason Roaille's lancer on your side (quest battle 101, BNpcBase 3496): no cast, 514 to the one it fights (twice,
-- Bob's Chronofoil captures 5458beb9 and 7c9fbc6d of 2026-12-25; its timeline's `recorded_amounts`.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_PIERCING, physicalDamage(player, POTENCY))

    return effects
end

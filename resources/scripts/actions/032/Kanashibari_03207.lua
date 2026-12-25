-- Kanashibari, The Reason Roaille's first ninja's (quest battle 101, BNpcBase 3512): a 1.8 to 2.2 s cast on a spot on the
-- ground, everyone within 4 yalms of it (243 to 257; Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of
-- 2026-12-25, three times at the same spot; his timeline's `recorded_amounts`.) What it leaves there is the
-- director's.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

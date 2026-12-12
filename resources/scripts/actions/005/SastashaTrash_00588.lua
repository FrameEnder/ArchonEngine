-- Sastasha's BNpcBase 1038: a 2.2 s cast on itself that hits those around it, once a fight (36 uses in 49 lives; 66
-- to players, the median: Bob's and Connor's Chronofoil captures of Sastasha read on 2026-12-11). Its area is the
-- Action sheet's; its timeline's `recorded_amounts` scales this hit to retail's.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

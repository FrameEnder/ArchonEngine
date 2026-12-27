-- Jolt, X'rhun's in The Crimson Duelist (quest battle 161, BNpcBase 6798): a 1.7 s cast, magic, 209 to 232, and
-- Dualcast on himself (1249), so his next is at once (its timeline's `recorded_amounts` scale it; 18 of 18, Bob's
-- Chronofoil capture 5f05f877 of 2026-12-27.)
local POTENCY = 100
local DUALCAST = 1249
local DURATION = 15.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:gain_effect_self(DUALCAST, 0, DURATION)

    return effects
end

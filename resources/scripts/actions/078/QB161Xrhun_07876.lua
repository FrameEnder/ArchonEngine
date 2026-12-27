-- Verthunder, X'rhun's in The Crimson Duelist (quest battle 161, BNpcBase 6798): at once under his Dualcast, which
-- it spends; magic, 209 to 232 (its timeline's `recorded_amounts` scale it; Bob's Chronofoil capture 5f05f877 of
-- 2026-12-27.)
local POTENCY = 100
local DUALCAST = 1249

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:consume_effect(DUALCAST)

    return effects
end

-- Ruin, the bogies' in The Crimson Duelist (quest battle 161, BNpcBase 6797): a 0.7 s cast, magic, 161 to 177 to the
-- player (25 hits, one critical; its timeline's `recorded_amounts` scale it; Bob's Chronofoil capture 5f05f877 of
-- 2026-12-27.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- Death Ray, the ahrimans' in The Crimson Duelist (quest battle 161, BNpcBase 6779): no cast, magic, 140 to 148 to
-- the player (six hits; its timeline's `recorded_amounts` scale it; Bob's Chronofoil capture 5f05f877 of
-- 2026-12-27.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

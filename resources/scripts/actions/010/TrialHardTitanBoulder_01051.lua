-- A Bomb Boulder's Bury (the Navel (Hard), BNpcBase 1443): instant, 3 yalms round it as it lands, 337 to 385 (Bob's
-- Chronofoil capture 4e6e5a6c of 2026-12-30, 18 uses.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

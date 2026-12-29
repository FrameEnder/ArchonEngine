-- Spinning Scythe (Lv. 25): 140 to all enemies near; 10 Soul.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rprDamage(effects, player, tierPotency(player, { { 60, 140 }, { 1, 120 } }))
    rprSoul(effects, player, 10)

    return effects
end

-- Nightmare Scythe (Lv. 45): 120 to all enemies near, 180 after Spinning Scythe with 10 Soul.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        rprDamage(effects, player, tierPotency(player, { { 60, 180 }, { 1, 160 } }))
        rprSoul(effects, player, 10)
    else
        rprDamage(effects, player, tierPotency(player, { { 60, 120 }, { 1, 100 } }))
    end

    return effects
end

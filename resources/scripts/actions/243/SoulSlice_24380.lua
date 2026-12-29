-- Soul Slice (Lv. 60): 520; 50 Soul.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rprDamage(effects, player, tierPotency(player, { { 94, 520 }, { 1, 460 } }))
    rprSoul(effects, player, 50)

    return effects
end

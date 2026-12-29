-- Dyskrasia I I (Lv. 82): 170 to all enemies near.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    sgeMagic(effects, player, tierPotency(player, { { 85, 170 }, { 1, 130 } }))

    return effects
end

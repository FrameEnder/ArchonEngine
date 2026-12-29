-- Dosis I I I (Lv. 82): 380 (Kardion's 170 to the partner isn't done).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    sgeMagic(effects, player, tierPotency(player, { { 94, 380 }, { 1, 330 } }))

    return effects
end

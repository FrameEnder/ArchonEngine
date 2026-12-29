-- Dosis (Lv. 1): 300 (Kardion's 170 to the partner isn't done).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    sgeMagic(effects, player, tierPotency(player, { { 64, 300 }, { 54, 250 }, { 1, 180 } }))

    return effects
end

-- Contre Sixte (Lv. 56): 420 to the target and round it.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rdmMagic(effects, player, tierPotency(player, { { 94, 420 }, { 1, 380 } }))

    return effects
end

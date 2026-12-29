-- Gravity I I (Lv. 82): 140 to the target and round it.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    astMagic(effects, player, tierPotency(player, { { 94, 140 }, { 1, 130 } }))

    return effects
end

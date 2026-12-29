-- Fleche (Lv. 45): 480.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rdmMagic(effects, player, tierPotency(player, { { 94, 480 }, { 1, 460 } }))

    return effects
end

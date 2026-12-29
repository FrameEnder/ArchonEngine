-- Verthunder I I (Lv. 18): 140 to the target and round it; 7 Black Mana.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rdmMagic(effects, player, tierPotency(player, { { 84, 140 }, { 74, 120 }, { 1, 100 } }))
    rdmMana(effects, 0, 7)
    rdmDualcast(effects, player)

    return effects
end

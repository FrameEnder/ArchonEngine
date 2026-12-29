-- Veraero I I (Lv. 22): 140 to the target and round it; 7 White Mana.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rdmMagic(effects, player, tierPotency(player, { { 84, 140 }, { 74, 120 }, { 1, 100 } }))
    rdmMana(effects, 7, 0)
    rdmDualcast(effects, player)

    return effects
end

-- Pneuma (Lv. 90): 380 to the first enemy in a line, 40 % less to the rest; heals the Sage's party 600 (here the Sage).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    sgeMagic(effects, player, tierPotency(player, { { 94, 380 }, { 1, 330 } }), 40)
    effects:heal_self(healAmount(player, levelPotency(player, 600, LEVEL_MAIM_AND_MEND)))

    return effects
end

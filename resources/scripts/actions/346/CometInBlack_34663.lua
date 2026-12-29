-- Comet In Black (Lv. 90): 940 to the target, 65 % less round it; a White Paint (the Black one) and Monochrome Tones.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    pctMagic(effects, player, tierPotency(player, { { 94, 940 }, { 1, 830 } }), 65)
    effects:gauge_add("white_paint", -1)
    effects:consume_effect(PCT_EFFECT_MONOCHROME_TONES)
    pctHue(effects, player, nil, nil)

    return effects
end

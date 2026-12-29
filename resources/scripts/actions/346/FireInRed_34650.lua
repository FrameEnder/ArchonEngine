-- Fire In Red (Lv. 1): 490; Aetherhues (30 s).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    pctMagic(effects, player, tierPotency(player, { { 94, 490 }, { 84, 420 }, { 74, 380 }, { 54, 310 }, { 1, 250 } }))
    pctHue(effects, player, nil, PCT_EFFECT_AETHERHUES)

    return effects
end

-- Toxikon (Lv. 66): 300 to the first enemy, 50 % less round it; an Addersting.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    sgeMagic(effects, player, tierPotency(player, { { 72, 300 }, { 1, 240 } }), 50)
    effects:gauge_add("addersting", -1)

    return effects
end

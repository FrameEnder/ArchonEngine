-- Mog Of The Ages (Lv. 30): 1,000 to the first enemy in a line, 70 % less to the rest; the Moogle Portrait spent.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    pctMagic(effects, player, tierPotency(player, { { 84, 1000 }, { 54, 800 }, { 1, 500 } }), 70)
    effects:gauge_set("creature", player:gauge("creature") & 47)

    return effects
end

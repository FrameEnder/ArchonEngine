-- Summon Titan I I (Lv. 90): Topaz Titan's Earthen Fury, 800 (50 % less round it); four earth attunement.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(50)
    smnSummon(effects, player, 2, 2, 4, tierPotency(player, { { 94, 800 }, { 1, 750 } }))

    return effects
end

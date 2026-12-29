-- Summon Titan (Lv. 35): Titan-Egi's Earthen Fury, 600 (50 % less round it); four earth attunement.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(50)
    smnSummon(effects, player, 2, 2, 4, tierPotency(player, { { 50, 600 }, { 1, 500 } }))

    return effects
end

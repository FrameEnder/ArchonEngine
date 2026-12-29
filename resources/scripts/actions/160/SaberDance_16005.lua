-- Saber Dance (Lv. 76): 540 to the target, 60 % less round it; 50 Esprit.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(60)
    dncDamage(effects, player, tierPotency(player, { { 94, 540 }, { 1, 500 } }))
    effects:gauge_add("esprit", -50)

    return effects
end

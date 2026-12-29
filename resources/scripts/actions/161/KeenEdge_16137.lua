-- Keen Edge (Lv. 1): 300.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    gnbDamage(effects, player, tierPotency(player, { { 94, 300 }, { 84, 200 }, { 1, 150 } }))

    return effects
end

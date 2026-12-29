-- Air Anchor (Lv. 76): 660; 20 Battery.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    mchShot(effects, player, tierPotency(player, { { 94, 660 }, { 1, 620 } }))
    mchHeat(effects, player, 0, 20)

    return effects
end

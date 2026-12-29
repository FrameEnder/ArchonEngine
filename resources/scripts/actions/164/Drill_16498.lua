-- Drill (Lv. 58): 660.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    mchShot(effects, player, tierPotency(player, { { 94, 660 }, { 1, 620 } }))

    return effects
end

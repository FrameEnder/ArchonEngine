-- Benefic (Lv. 2): heals 500.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    astHeal(effects, player, tierPotency(player, { { 85, 500 }, { 1, 450 } }))

    return effects
end

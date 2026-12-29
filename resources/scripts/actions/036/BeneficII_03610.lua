-- Benefic I I (Lv. 26): heals 800.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    astHeal(effects, player, tierPotency(player, { { 85, 800 }, { 1, 700 } }))

    return effects
end

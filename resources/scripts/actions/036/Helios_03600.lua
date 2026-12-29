-- Helios (Lv. 10): heals the Astrologian and the party near 400.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    astHeal(effects, player, tierPotency(player, { { 85, 400 }, { 1, 330 } }))

    return effects
end

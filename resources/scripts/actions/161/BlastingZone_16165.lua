-- Blasting Zone (Lv. 80): 800.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    gnbDamage(effects, player, tierPotency(player, { { 94, 800 }, { 1, 720 } }))

    return effects
end

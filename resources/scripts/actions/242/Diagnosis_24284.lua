-- Diagnosis (Lv. 2): heals 450.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    sgeHeal(effects, player, tierPotency(player, { { 85, 450 }, { 1, 400 } }), true)

    return effects
end

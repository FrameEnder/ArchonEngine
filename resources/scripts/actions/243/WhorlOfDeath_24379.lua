-- Whorl Of Death (Lv. 35): 100 to all enemies near; Death's Design, 30 s.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rprDamage(effects, player, tierPotency(player, { { 60, 100 }, { 1, 80 } }))
    effects:gain_effect(RPR_EFFECT_DEATHS_DESIGN, 0, 30.0)

    return effects
end

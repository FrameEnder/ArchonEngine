-- Shadow Of Death (Lv. 10): 300; Death's Design (10 % more damage from the Reaper; here from anyone), 30 s.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rprDamage(effects, player, tierPotency(player, { { 60, 300 }, { 1, 240 } }))
    effects:gain_effect(RPR_EFFECT_DEATHS_DESIGN, 0, 30.0)

    return effects
end

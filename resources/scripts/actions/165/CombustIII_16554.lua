-- Combust I I I (Lv. 72): 70 over 30 s.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 70 }, { 1, 65 } })
    local tick = magicalDamage(player, levelPotency(player, potency, LEVEL_MAIM_AND_MEND))
    effects:damage_over_time(AST_EFFECT_COMBUST_III, 30.0, tick)

    return effects
end

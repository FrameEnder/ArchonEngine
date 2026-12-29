-- Aspected Helios (Lv. 40): heals the party near 250 and 150 over 15 s.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    astHeal(effects, player, tierPotency(player, { { 85, 250 }, { 1, 200 } }))
    local potency_2 = tierPotency(player, { { 85, 150 }, { 1, 100 } })
    local tick = healAmount(player, levelPotency(player, potency_2, LEVEL_MAIM_AND_MEND))
    effects:heal_over_time(AST_EFFECT_ASPECTED_HELIOS, 15.0, tick)

    return effects
end

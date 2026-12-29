-- Aspected Benefic (Lv. 34): heals 250 and 250 over 15 s.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local cure = tierPotency(player, { { 85, 250 }, { 1, 200 } })
    astHeal(effects, player, cure)
    local tick = healAmount(player, levelPotency(player, cure, LEVEL_MAIM_AND_MEND))
    effects:heal_over_time(AST_EFFECT_ASPECTED_BENEFIC, 15.0, tick)

    return effects
end

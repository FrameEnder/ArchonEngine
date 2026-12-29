-- Celestial Opposition (Lv. 60): heals the party near 200 and 100 over 15 s.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    astHeal(effects, player, 200)
    local tick = healAmount(player, levelPotency(player, 100, LEVEL_MAIM_AND_MEND))
    effects:heal_over_time(AST_EFFECT_OPPOSITION, 15.0, tick)

    return effects
end

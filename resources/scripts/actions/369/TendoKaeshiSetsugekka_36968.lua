-- Tendo Kaeshi Setsugekka (Lv. 100): a sure critical 1,100; Tsubame-gaeshi spent.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:guarantee_critical()
    samDamage(effects, player, 1100)
    samTsubameSpent(effects, player)

    return effects
end

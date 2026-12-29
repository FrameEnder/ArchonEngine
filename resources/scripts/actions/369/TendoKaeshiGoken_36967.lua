-- Tendo Kaeshi Goken (Lv. 100): 410 to all enemies near; Tsubame-gaeshi spent.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samDamage(effects, player, 410)
    samTsubameSpent(effects, player)

    return effects
end

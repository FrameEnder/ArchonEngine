-- Kaeshi Goken (Lv. 74): 300 to all enemies near; Tsubame-gaeshi spent.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samDamage(effects, player, 300)
    samTsubameSpent(effects, player)

    return effects
end

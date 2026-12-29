-- Kaeshi Setsugekka (Lv. 74): a sure critical 620, 680 from 94; Tsubame-gaeshi spent.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:guarantee_critical()
    samDamage(effects, player, tierPotency(player, { { 94, 680 }, { 1, 620 } }))
    samTsubameSpent(effects, player)

    return effects
end

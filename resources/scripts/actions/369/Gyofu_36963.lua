-- Gyofu (Lv. 92): 240; 5 Kenki.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samDamage(effects, player, 240)
    samKenki(effects, player, { { 62, 5 } })
    samWeaponskill(effects, player)

    return effects
end

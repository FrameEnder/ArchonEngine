-- Fuko (Lv. 86): 100 to all enemies near; 10 Kenki.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samDamage(effects, player, 100)
    samKenki(effects, player, { { 86, 10 } })
    samWeaponskill(effects, player)

    return effects
end

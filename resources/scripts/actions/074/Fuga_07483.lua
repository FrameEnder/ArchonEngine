-- Fuga (Lv. 26): 90 to the enemies in a cone; 5 Kenki from 62.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samDamage(effects, player, 90)
    samKenki(effects, player, { { 62, 5 } })
    samWeaponskill(effects, player)

    return effects
end

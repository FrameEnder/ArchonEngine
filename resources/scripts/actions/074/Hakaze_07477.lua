-- Hakaze (Lv. 1): 180, 200 from 66; 5 Kenki from 62.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samDamage(effects, player, tierPotency(player, { { 66, 200 }, { 1, 180 } }))
    samKenki(effects, player, { { 62, 5 } })
    samWeaponskill(effects, player)

    return effects
end

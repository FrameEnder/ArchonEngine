-- Hard Slash (Lv. 1): 300.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    drkDamage(effects, player, tierPotency(player, { { 94, 300 }, { 84, 180 }, { 1, 150 } }))
    drkWeaponskill(effects, player)

    return effects
end

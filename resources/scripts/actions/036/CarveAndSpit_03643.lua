-- Carve And Spit (Lv. 60): 540; heals 500 and 600 MP back.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    drkDamage(effects, player, tierPotency(player, { { 94, 540 }, { 1, 510 } }))
    effects:heal_self(healAmount(player, 500))
    effects:restore_mp(600)

    return effects
end

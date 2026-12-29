-- Fleeting Raiju (Lv. 90): 700; 5 Ninki; a Raiju Ready stack spent.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, tierPotency(player, { { 94, 700 }, { 1, 560 } })))
    effects:consume_effect_stack(NIN_EFFECT_RAIJU_READY)
    ninGainNinki(effects, player, 5)

    return effects
end

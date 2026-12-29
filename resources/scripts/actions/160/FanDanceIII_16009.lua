-- Fan Dance I I I (Lv. 66): 220 to the target, 60 % less round it; Threefold Fan Dance spent.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(60)
    dncDamage(effects, player, tierPotency(player, { { 94, 220 }, { 1, 200 } }))
    effects:consume_effect(DNC_EFFECT_THREEFOLD_FAN_DANCE)

    return effects
end

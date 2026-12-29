-- Fan Dance I V (Lv. 86): 460 to the first enemy in a cone, 60 % less to the rest; Fourfold Fan Dance spent.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(60)
    dncDamage(effects, player, tierPotency(player, { { 94, 460 }, { 1, 300 } }))
    effects:consume_effect(DNC_EFFECT_FOURFOLD_FAN_DANCE)

    return effects
end

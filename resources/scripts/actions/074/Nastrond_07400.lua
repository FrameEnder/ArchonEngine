-- Nastrond (Lv. 70): 720 to the first enemy in a line, 50 % less to the rest; only with Nastrond Ready.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(50)
    effects:damage(DAMAGE_TYPE_PIERCING, drgDamage(player, tierPotency(player, { { 90, 720 }, { 1, 600 } })))
    effects:consume_effect(DRG_EFFECT_NASTROND_READY)

    return effects
end

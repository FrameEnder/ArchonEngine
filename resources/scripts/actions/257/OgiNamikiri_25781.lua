-- Ogi Namikiri (Lv. 90): a sure critical 860 (1,000 from 94) to the first enemy in a cone, 40 % less to the rest; a
-- Meditation stack; Ogi Namikiri Ready spent, Kaeshi: Namikiri next.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(40)
    effects:guarantee_critical()
    samDamage(effects, player, tierPotency(player, { { 94, 1000 }, { 1, 860 } }))
    effects:gauge_add("meditation", 1)
    effects:consume_effect(SAM_EFFECT_OGI_NAMIKIRI_READY)
    effects:gauge_set("kaeshi", 4)

    return effects
end

-- Veraero I I I (Lv. 82): 440; 6 White Mana; Verstone Ready half the time from 30 (always with Acceleration, which it spends).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rdmMagic(effects, player, tierPotency(player, { { 94, 440 }, { 1, 380 } }))
    rdmMana(effects, 6, 0)
    local accelerated = player:get_effect(RDM_EFFECT_ACCELERATION) ~= nil
    if accelerated then
        effects:consume_effect(RDM_EFFECT_ACCELERATION)
    end
    if player.level >= 30 and (accelerated or math.random() < 0.5) then
        effects:gain_effect_self(RDM_EFFECT_VERSTONE_READY, 0, 30.0)
    end
    rdmDualcast(effects, player, accelerated)

    return effects
end

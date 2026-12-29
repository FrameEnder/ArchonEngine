-- Impact (Lv. 66): 210 to the target and round it (260 with Acceleration, which it spends); 3 White and 3 Black Mana.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local accelerated = player:get_effect(RDM_EFFECT_ACCELERATION) ~= nil
    if accelerated then
        effects:consume_effect(RDM_EFFECT_ACCELERATION)
    end
    -- (Acceleration's is 50 more.)
    rdmMagic(effects, player, tierPotency(player, { { 84, 210 }, { 1, 200 } }) + (accelerated and 50 or 0))
    rdmMana(effects, 3, 3)
    rdmDualcast(effects, player, accelerated)

    return effects
end

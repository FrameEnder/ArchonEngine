-- Harpe (Lv. 15): 300; Enhanced Harpe spent.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    rprDamage(effects, player, tierPotency(player, { { 60, 300 }, { 1, 200 } }), true)
    if player:get_effect(RPR_EFFECT_ENHANCED_HARPE) ~= nil then
        effects:consume_effect(RPR_EFFECT_ENHANCED_HARPE)
    end

    return effects
end

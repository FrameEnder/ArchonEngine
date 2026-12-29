-- Gallows (Lv. 70): 500 (400 below 94; 60 more with Enhanced Gallows); Enhanced Gibbet (60 s); 10 Shroud from 80.
-- Potencies: the official job guide (7.x), at level 100; 60 more from the target's rear.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 500 }, { 1, 400 } })
    rprReaver(effects, player, potency, nil, RPR_EFFECT_ENHANCED_GALLOWS, RPR_EFFECT_ENHANCED_GIBBET, "rear")

    return effects
end

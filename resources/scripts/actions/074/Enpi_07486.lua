-- Enpi (Lv. 15): 100, with Enhanced Enpi 260 (270 from 94); Kenki (5 from 52, 10 from 62).
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if player:get_effect(SAM_EFFECT_ENHANCED_ENPI) ~= nil then
        samDamage(effects, player, tierPotency(player, { { 94, 270 }, { 1, 260 } }))
        effects:consume_effect(SAM_EFFECT_ENHANCED_ENPI)
    else
        samDamage(effects, player, 100)
    end
    samKenki(effects, player, { { 62, 10 }, { 52, 5 } })
    samWeaponskill(effects, player)

    return effects
end

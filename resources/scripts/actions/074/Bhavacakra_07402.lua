-- Bhavacakra (Lv. 68): 400, 550 under Meisui; 50 Ninki.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 400 }, { 1, 350 } })
    if player:get_effect(NIN_EFFECT_MEISUI) ~= nil then
        potency = tierPotency(player, { { 94, 550 }, { 1, 500 } })
        effects:consume_effect(NIN_EFFECT_MEISUI)
    end
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, potency))
    effects:gauge_add("ninki", -50)

    return effects
end

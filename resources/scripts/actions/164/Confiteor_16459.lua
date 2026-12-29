-- Confiteor (Lv. 80): 500 on the target, 60 % less round it, 1,000 under Requiescat; only with Confiteor Ready; heals 400.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 500 }, { 1, 420 } })
    if player:get_effect(PLD_EFFECT_REQUIESCAT) ~= nil then
        potency = tierPotency(player, { { 94, 1000 }, { 1, 920 } })
        effects:consume_effect_stack(PLD_EFFECT_REQUIESCAT)
    end
    effects:aoe_falloff(60)
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, potency))
    effects:consume_effect(PLD_EFFECT_CONFITEOR_READY)
    pldSpellHeal(effects, player)

    return effects
end

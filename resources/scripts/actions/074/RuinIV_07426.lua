-- Ruin I V (Lv. 62): 520 to the target, 60 % less round it; only with Further Ruin.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(60)
    local potency = tierPotency(player, { { 94, 520 }, { 1, 430 } })
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, classPotency(player, potency, TRAITS_ACN_MAIM_AND_MEND)))
    effects:consume_effect(SMN_EFFECT_FURTHER_RUIN)

    return effects
end

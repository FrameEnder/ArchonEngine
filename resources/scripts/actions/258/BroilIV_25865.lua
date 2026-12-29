-- Broil I V (Lv. 82): 320.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 320 }, { 1, 295 } })
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, classPotency(player, potency, TRAITS_ACN_MAIM_AND_MEND)))

    return effects
end

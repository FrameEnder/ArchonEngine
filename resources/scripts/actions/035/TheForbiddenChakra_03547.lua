-- The Forbidden Chakra (Lv. 54): 400; spends the five chakra.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 84, 400 }, { 1, 310 } })
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, potency))
    effects:gauge_add("chakra", -5)

    return effects
end

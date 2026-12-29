-- Shield Charge (Lv. 24): a rush for 220, 300 from 38, to its target and those by it.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, tierPotency(player, { { 38, 300 }, { 1, 220 } })))

    return effects
end

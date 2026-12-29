-- Smash Axe (Lv. 1): an attack for 100, 160 from 38.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, tierPotency(player, { { 38, 160 }, { 1, 100 } })))

    return effects
end

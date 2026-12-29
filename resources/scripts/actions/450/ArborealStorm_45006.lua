-- Arboreal Storm, familiar 36's Tempered Release: 450; a 15-yalm knockback.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:throws(15)

    return effects
end

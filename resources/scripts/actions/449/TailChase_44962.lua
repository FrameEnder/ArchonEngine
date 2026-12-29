-- Tail Chase, familiar 14's Tempered Release: 750; a 15-yalm knockback.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, 750))
    effects:throws(15)

    return effects
end

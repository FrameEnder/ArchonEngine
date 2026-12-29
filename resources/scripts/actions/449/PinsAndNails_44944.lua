-- Pins and Nails, familiar 5's Tempered Release: 750; Paralysis.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 750))
    effects:gain_effect(17, 0, 45.0)

    return effects
end

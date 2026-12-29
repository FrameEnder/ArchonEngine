-- Eerie Soundwave, familiar 16's Tempered Release: 450; physical vulnerability up.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:gain_effect(5180, 0, 30.0)

    return effects
end

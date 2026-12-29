-- Bottomless Desert, familiar 28's Tempered Release: 800; Heavy.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 800))
    effects:gain_effect(14, 0, 30.0)

    return effects
end

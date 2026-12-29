-- Breath Wing, familiar 46's Tempered Release: 800; wind resistance down.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 800))
    effects:gain_effect(5022, 0, 60.0)

    return effects
end

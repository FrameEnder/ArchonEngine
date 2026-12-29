-- Foul Breath, familiar 34's Tempered Release: 1,000; fire resistance down.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 1000))
    effects:gain_effect(5023, 0, 60.0)

    return effects
end

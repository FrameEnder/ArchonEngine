-- Charged Whisker, familiar 33's Tempered Release: 450; Paralysis, lightning resistance down.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:gain_effect(17, 0, 30.0)
    effects:gain_effect(5024, 0, 60.0)

    return effects
end

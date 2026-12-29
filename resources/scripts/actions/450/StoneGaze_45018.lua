-- Stone Gaze, familiar 42's Tempered Release: 750; Petrification.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 750))
    effects:gain_effect(1, 0, 42.0)

    return effects
end

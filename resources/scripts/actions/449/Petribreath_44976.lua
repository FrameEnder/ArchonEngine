-- Petribreath, familiar 21's Tempered Release: 450; Petrification.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:gain_effect(1, 0, 21.0)

    return effects
end

-- Silkscreen, familiar 8's Tempered Release: 450; Bind+, a 15-yalm knockback.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:gain_effect(457, 0, 30.0)
    effects:throws(15)

    return effects
end

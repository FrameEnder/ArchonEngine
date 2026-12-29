-- Syrup, familiar 17's Tempered Release: 550; Bind+.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 550))
    effects:gain_effect(457, 0, 30.0)

    return effects
end

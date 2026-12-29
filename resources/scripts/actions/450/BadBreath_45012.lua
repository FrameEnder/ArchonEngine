-- Bad Breath, familiar 39's Tempered Release: 450; Slow, Blind, Paralysis.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:gain_effect(9, 0, 30.0, 15)
    effects:gain_effect(15, 0, 30.0)
    effects:gain_effect(17, 0, 30.0)

    return effects
end

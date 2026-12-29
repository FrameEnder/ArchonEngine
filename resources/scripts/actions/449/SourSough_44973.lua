-- Sour Sough, familiar 20's Trick: 500 at 100 Familiar TP to 1,250 at 250; Poison, a 15-yalm knockback.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, bstTrick(player, 500, 1250)))
    effects:damage_over_time(18, 30.0, physicalDamage(player, 75))
    effects:throws(15)

    return effects
end

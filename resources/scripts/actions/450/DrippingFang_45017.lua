-- Dripping Fang, familiar 42's Trick: 500 at 100 Familiar TP to 1,250 at 250; Poison.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_PIERCING, physicalDamage(player, bstTrick(player, 500, 1250)))
    effects:damage_over_time(18, 30.0, physicalDamage(player, 75))

    return effects
end

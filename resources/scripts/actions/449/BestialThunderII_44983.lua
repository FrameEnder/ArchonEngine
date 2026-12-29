-- Bestial Thunder II, familiar 25's Trick: 450 at 100 Familiar TP to 1,500 at 250.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, bstTrick(player, 450, 1500)))

    return effects
end

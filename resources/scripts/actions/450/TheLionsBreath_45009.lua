-- the Lion's Breath, familiar 38's Trick: 450 at 100 Familiar TP to 1,500 at 250; 1,000 more on one with Deep Freeze.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, bstTrick(player, 450, 1500)))
    effects:more_on(487, physicalDamage(player, 1000))

    return effects
end

-- Blood Drain, familiar 19's Trick: 500 at 100 Familiar TP to 1,250 at 250; some of it back as its master's HP.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, bstTrick(player, 500, 1250)))
    effects:master_absorbs(BST_ABSORBED)

    return effects
end

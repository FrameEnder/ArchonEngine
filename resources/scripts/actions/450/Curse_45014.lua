-- Curse, familiar 40's Tempered Release: 300; sometimes Doom, 1,500 more on one with Disease.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 300))
    effects:doom(BST_DOOM_CHANCE)
    effects:more_on(181, physicalDamage(player, 1500))

    return effects
end

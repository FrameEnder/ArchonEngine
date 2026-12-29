-- Blighted Bouquet, familiar 49's Tempered Release: 800; sometimes Doom.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 800))
    effects:doom(BST_DOOM_CHANCE)

    return effects
end

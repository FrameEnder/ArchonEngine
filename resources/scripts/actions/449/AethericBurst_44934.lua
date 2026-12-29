-- Aetheric Burst: Parting Blow's 1,000 to its target and those by it, 1,500 under Lingering Vantage.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, bstBurst(player)))

    return effects
end

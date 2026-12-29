-- Gas Shell, familiar 27's Tempered Release: 300; Poison.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 300))
    effects:damage_over_time(18, 30.0, physicalDamage(player, 150))

    return effects
end

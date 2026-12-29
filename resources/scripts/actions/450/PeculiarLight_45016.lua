-- Peculiar Light, familiar 41's Tempered Release: 450; magic vulnerability up.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:gain_effect(5181, 0, 30.0)

    return effects
end

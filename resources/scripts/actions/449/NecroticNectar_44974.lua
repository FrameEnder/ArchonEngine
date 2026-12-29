-- Necrotic Nectar, familiar 20's Tempered Release: 550; magic vulnerability up.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 550))
    effects:gain_effect(5181, 0, 30.0)

    return effects
end

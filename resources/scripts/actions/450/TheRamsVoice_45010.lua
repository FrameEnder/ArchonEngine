-- the Ram's Voice, familiar 38's Tempered Release: 450; Deep Freeze, ice resistance down.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:gain_effect(487, 0, 20.0)
    effects:gain_effect(5026, 0, 60.0)

    return effects
end

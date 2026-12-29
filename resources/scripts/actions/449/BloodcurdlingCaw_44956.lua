-- Bloodcurdling Caw, familiar 11's Tempered Release: 450; a beneficial status off each for 100 Familiar TP.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 450))
    effects:strips("familiar_tp", 100)

    return effects
end

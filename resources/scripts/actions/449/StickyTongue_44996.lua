-- Sticky Tongue, familiar 31's Tempered Release: 750; its targets drawn in, accuracy down.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, 750))
    effects:throws(-1)
    effects:gain_effect(28, 0, 21.0)

    return effects
end

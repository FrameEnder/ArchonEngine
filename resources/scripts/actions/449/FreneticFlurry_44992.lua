-- Frenetic Flurry, familiar 29's Tempered Release: 7 hits of 125.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    for _ = 1, 7 do
        effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, 125))
    end

    return effects
end

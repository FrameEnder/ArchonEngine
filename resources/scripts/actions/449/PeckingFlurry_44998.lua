-- Pecking Flurry, familiar 32's Tempered Release: 5 hits of 200.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    for _ = 1, 5 do
        effects:damage(DAMAGE_TYPE_PIERCING, physicalDamage(player, 200))
    end

    return effects
end

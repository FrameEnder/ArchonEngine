-- Relentless Rake, familiar 1's Tempered Release: 6 hits of 150.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    for _ = 1, 6 do
        effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, 150))
    end

    return effects
end

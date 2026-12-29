-- Frozen Heart, familiar 47's Tempered Release: 25 % more magic damage from the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:party_effect(5020, 15.0, 25)

    return effects
end

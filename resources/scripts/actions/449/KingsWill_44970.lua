-- King's Will, familiar 18's Tempered Release: 10 % more physical damage from the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:party_effect(5019, 30.0, 10)

    return effects
end

-- Vulcanize, familiar 7's Tempered Release: 20 % less physical damage to the party, poison resistance for the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:party_effect(4963, 48.0, -20)
    effects:party_effect(4961, 30.0)

    return effects
end

-- Strut, familiar 6's Tempered Release: 15 % less earth damage to the party, blind resistance for the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:party_effect(5001, 60.0)
    effects:party_effect(4960, 90.0)

    return effects
end

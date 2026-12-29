-- Scamper, familiar 2's Tempered Release: 15 % haste for the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:party_effect(4962, 30.0, -15)

    return effects
end

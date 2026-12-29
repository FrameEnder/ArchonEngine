-- Odium, familiar 13's Tempered Release: Life Siphon for the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:party_effect(4123, 21.0)

    return effects
end

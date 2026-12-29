-- Hypodermic Hustle, familiar 22's Tempered Release: Keen Edge for the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:party_effect(4848, 21.0, 20)

    return effects
end

-- Water Wall, familiar 4's Tempered Release: 20 % less magic damage to the party, paralysis resistance for the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:party_effect(4964, 48.0, -20)
    effects:party_effect(4958, 90.0)

    return effects
end

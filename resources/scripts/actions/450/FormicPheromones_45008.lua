-- Formic Pheromones, familiar 37's Tempered Release: Slow, 15 % less water, earth, ice damage to the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:on_enemies()
    effects:gain_effect(9, 0, 30.0, 15)
    effects:party_effect(4998, 60.0)
    effects:party_effect(5001, 60.0)
    effects:party_effect(5002, 60.0)

    return effects
end

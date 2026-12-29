-- Lullaby, familiar 3's Tempered Release: Sleep, sleep resistance for the party.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:on_enemies()
    effects:gain_effect(3, 0, 30.0)
    effects:party_effect(4957, 90.0)

    return effects
end

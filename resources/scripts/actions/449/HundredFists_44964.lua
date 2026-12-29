-- Hundred Fists, familiar 15's Tempered Release: its auto-attacks four times as often for 6 s.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(1594, 0, 6.0, -75)

    return effects
end

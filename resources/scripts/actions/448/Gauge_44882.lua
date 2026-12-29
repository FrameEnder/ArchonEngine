-- Gauge (Lv. 1): how likely a pact is with its target.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:unknown_effect(62, 356, 0x80)
    effects:gauge_beast()

    return effects
end

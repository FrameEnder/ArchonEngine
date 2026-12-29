-- Threaten: its target turns on the familiar. Nothing is known to call for it; its name is all there is.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:provoke()

    return effects
end

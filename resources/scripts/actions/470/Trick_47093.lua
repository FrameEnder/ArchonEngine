-- Trick (Lv. 8): the familiar's instinctual skill, for all its TP (100 at least).
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:familiar("trick")

    return effects
end

-- Scaleskin (Lv. 22): a barrier of 8 % of maximum HP against magic for 15 s; 85 TP once it is used up.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(4623, 0, 15.0)
    effects:barrier_percent_self(4623, 8)

    return effects
end

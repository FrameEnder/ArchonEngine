-- Vileskin (Lv. 22): every attack is blocked for 15 s, for 12 TP each.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(4620, 0, 15.0)

    return effects
end

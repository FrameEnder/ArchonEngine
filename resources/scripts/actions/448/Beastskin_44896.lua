-- Beastskin (Lv. 22): 25 % less physical damage and 5 % more critical hits for 30 s.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(4621, 0, 30.0)

    return effects
end

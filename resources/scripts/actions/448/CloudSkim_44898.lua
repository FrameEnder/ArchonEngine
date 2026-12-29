-- Cloud Skim (Lv. 22): a dash (the client moves its player), and 5 % evasion for 60 s.
-- Its numbers are its text's (7.56), by level.
-- Its status is a guess: of the Evasion Ups in the Status sheet, one with no place in a group.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(2402, 0, 60.0, 5)

    return effects
end

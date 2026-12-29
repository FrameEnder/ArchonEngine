-- Scouring Ash (Lv. 22): one detrimental status off, and for it a tenth of maximum HP and 100 TP.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:cleanse()
    effects:on_cleanse("tp", 100, 10)

    return effects
end

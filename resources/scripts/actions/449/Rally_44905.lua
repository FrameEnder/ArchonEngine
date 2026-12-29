-- Rally (Lv. 28): 40 TP, and 70 for each Mastered Instinct, all spent.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gauge_add("tp", 40 + 70 * player:gauge("mastered_instinct"))
    effects:gauge_set("mastered_instinct", 0)

    return effects
end

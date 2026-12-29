-- Rallying Cheer (Lv. 40): 30 Familiar TP, and 70 for each Natural Instinct, all spent.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gauge_add("familiar_tp", 30 + 70 * player:gauge("natural_instinct"))
    effects:gauge_set("natural_instinct", 0)

    return effects
end

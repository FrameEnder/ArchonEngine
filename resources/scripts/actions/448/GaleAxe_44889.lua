-- Gale Axe (Lv. 16): 400 at 100 TP to 1,000 at 250, all of it spent; Volant.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    bstAxe(player, effects, BST_VOLANT)

    return effects
end

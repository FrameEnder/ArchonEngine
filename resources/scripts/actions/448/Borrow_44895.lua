-- Borrow (Lv. 22): the familiar's kinship, for One with Nature; Lingering Vantage from 46.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:borrow()
    effects:consume_effect(BST_EFFECT_ONE_WITH_NATURE)
    if player.level >= 46 then
        effects:gain_effect_self(BST_EFFECT_LINGERING_VANTAGE, 0, 60.0)
    end

    return effects
end

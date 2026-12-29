-- Tempered Release (Lv. 18): the familiar's Tempered Release, for One with Nature; Lingering Vantage from 44.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:familiar("release")
    effects:consume_effect(BST_EFFECT_ONE_WITH_NATURE)
    if player.level >= 44 then
        effects:gain_effect_self(BST_EFFECT_LINGERING_VANTAGE, 0, 60.0)
    end

    return effects
end

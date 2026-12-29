-- Third Eye (Lv. 6): 10 % less damage from the next hit, 4 s, and 10 Kenki for it from 52 (the server's
-- `modifiers::SPENT_ON_A_HIT`).
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(SAM_EFFECT_THIRD_EYE, 10, 4.0, -10)

    return effects
end

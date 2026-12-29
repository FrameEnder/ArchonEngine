-- Tengentsu (Lv. 82): 10 % less damage from the next hit, 4 s, and for it 10 Kenki and Tengentsu's Foresight (9 s: 10 %
-- less damage and 200 over time; the server's `modifiers::SPENT_ON_A_HIT`).
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(SAM_EFFECT_TENGENTSU, 10, 4.0, -10)

    return effects
end

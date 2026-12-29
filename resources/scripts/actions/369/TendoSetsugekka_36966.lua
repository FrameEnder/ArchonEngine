-- Tendo Setsugekka (Lv. 100): a sure critical 1,100; three Sen and Tendo; a Meditation stack; Tsubame-gaeshi.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:guarantee_critical()
    samDamage(effects, player, 1100)
    effects:consume_effect(SAM_EFFECT_TENDO)
    samIaijutsu(effects, player, 3, SAM_EFFECT_TSUBAME_TENDO_SETSUGEKKA)

    return effects
end

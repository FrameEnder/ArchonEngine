-- Tendo Goken (Lv. 100): 410 to all enemies near; two Sen and Tendo; a Meditation stack; Tsubame-gaeshi.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samDamage(effects, player, 410)
    effects:consume_effect(SAM_EFFECT_TENDO)
    samIaijutsu(effects, player, 2, SAM_EFFECT_TSUBAME_TENDO_GOKEN)

    return effects
end

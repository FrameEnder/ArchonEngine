-- Midare Setsugekka (Lv. 50): a sure critical 620, 680 from 94; three Sen; a Meditation stack from 80; Tsubame-gaeshi
-- from 74.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:guarantee_critical()
    samDamage(effects, player, tierPotency(player, { { 94, 680 }, { 1, 620 } }))
    samIaijutsu(effects, player, 3, SAM_EFFECT_TSUBAME_SETSUGEKKA)
    -- (Master Musosai's quest battle counts the kinds it has seen, `onPlayerAction`.)
    effects:heard()

    return effects
end

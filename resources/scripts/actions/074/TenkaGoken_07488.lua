-- Tenka Goken (Lv. 40): 300 to all enemies near; two Sen; a Meditation stack from 80; Tsubame-gaeshi from 74.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samDamage(effects, player, 300)
    samIaijutsu(effects, player, 2, SAM_EFFECT_TSUBAME_GOKEN)
    -- (Master Musosai's quest battle counts the kinds it has seen, `onPlayerAction`.)
    effects:heard()

    return effects
end

-- Mangetsu (Lv. 35): 100 to all enemies near, 120 after Fuga / Fuko with Fugetsu, Getsu and Kenki (5 from 52, 10
-- from 62).
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samStep(effects, player, in_combo, {
        base = { { 1, 100 } },
        combo = { { 1, 120 } },
        sen = 2,
        kenki = { { 62, 10 }, { 52, 5 } },
        buff = SAM_EFFECT_FUGETSU,
    })

    return effects
end

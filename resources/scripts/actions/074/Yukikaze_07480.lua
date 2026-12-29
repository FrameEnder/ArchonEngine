-- Yukikaze (Lv. 50): 100, 280 after Hakaze / Gyofu with Setsu and Kenki (10 from 52, 15 from 62); 110 / 290 from 84,
-- 160 / 340 from 94.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samStep(effects, player, in_combo, {
        base = { { 94, 160 }, { 84, 110 }, { 1, 100 } },
        combo = { { 94, 340 }, { 84, 290 }, { 1, 280 } },
        sen = 1,
        kenki = { { 62, 15 }, { 52, 10 } },
    })

    return effects
end

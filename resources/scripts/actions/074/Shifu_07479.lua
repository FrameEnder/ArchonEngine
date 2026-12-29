-- Shifu (Lv. 18): 100, 260 after Hakaze / Gyofu with Fuka (10 % quicker, 13 % from 78; 40 s) and 5 Kenki from 62;
-- 120 / 280 from 66, 140 / 300 from 94.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samStep(effects, player, in_combo, {
        base = { { 94, 140 }, { 66, 120 }, { 1, 100 } },
        combo = { { 94, 300 }, { 66, 280 }, { 1, 260 } },
        kenki = { { 62, 5 } },
        buff = SAM_EFFECT_FUKA,
    })

    return effects
end

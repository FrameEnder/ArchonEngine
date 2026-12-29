-- Kasha (Lv. 40): 100, 310 after Shifu (or under Meikyo Shisui, with Fuka) with Ka and Kenki (5 from 52, 10 from 62),
-- 50 more from the target's flank; 110 / 320 from 84, 160 / 370 from 94.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samStep(effects, player, in_combo, {
        base = { { 94, 160 }, { 84, 110 }, { 1, 100 } },
        combo = { { 94, 370 }, { 84, 320 }, { 1, 310 } },
        side = "flank",
        sen = 4,
        kenki = { { 62, 10 }, { 52, 5 } },
        meikyo_buff = SAM_EFFECT_FUKA,
    })

    return effects
end

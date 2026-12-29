-- Gekko (Lv. 30): 100, 310 after Jinpu (or under Meikyo Shisui, with Fugetsu) with Getsu and Kenki (5 from 52, 10
-- from 62), 50 more from the target's rear; 110 / 320 from 84, 160 / 370 from 94.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samStep(effects, player, in_combo, {
        base = { { 94, 160 }, { 84, 110 }, { 1, 100 } },
        combo = { { 94, 370 }, { 84, 320 }, { 1, 310 } },
        side = "rear",
        sen = 2,
        kenki = { { 62, 10 }, { 52, 5 } },
        meikyo_buff = SAM_EFFECT_FUGETSU,
    })

    return effects
end

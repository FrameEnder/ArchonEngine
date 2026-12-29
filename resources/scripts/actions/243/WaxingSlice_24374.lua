-- Waxing Slice (Lv. 5): 260, 500 after Slice with 10 Soul.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        rprDamage(effects, player, tierPotency(player, { { 94, 500 }, { 84, 400 }, { 60, 380 }, { 1, 340 } }))
        rprSoul(effects, player, 10)
    else
        rprDamage(effects, player, tierPotency(player, { { 94, 260 }, { 84, 160 }, { 60, 140 }, { 1, 100 } }))
    end

    return effects
end

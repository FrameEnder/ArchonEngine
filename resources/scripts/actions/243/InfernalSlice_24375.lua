-- Infernal Slice (Lv. 30): 280, 600 after Waxing Slice with 10 Soul.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        rprDamage(effects, player, tierPotency(player, { { 94, 600 }, { 84, 500 }, { 60, 460 }, { 1, 420 } }))
        rprSoul(effects, player, 10)
    else
        rprDamage(effects, player, tierPotency(player, { { 94, 280 }, { 84, 180 }, { 60, 140 }, { 1, 100 } }))
    end

    return effects
end

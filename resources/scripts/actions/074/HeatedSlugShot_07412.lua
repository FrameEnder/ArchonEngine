-- Heated Slug Shot (Lv. 60): 140, 320 after Heated Split Shot with 5 Heat.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        mchShot(effects, player, tierPotency(player, { { 94, 320 }, { 84, 300 }, { 1, 280 } }))
        mchHeat(effects, player, 5)
    else
        mchShot(effects, player, tierPotency(player, { { 94, 140 }, { 84, 120 }, { 1, 100 } }))
    end

    return effects
end

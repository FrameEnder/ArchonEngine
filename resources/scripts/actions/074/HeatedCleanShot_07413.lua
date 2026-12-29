-- Heated Clean Shot (Lv. 64): 160, 420 after Heated Slug Shot with 5 Heat and 10 Battery.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        mchShot(effects, player, tierPotency(player, { { 94, 420 }, { 84, 380 }, { 1, 360 } }))
        mchHeat(effects, player, 5, 10)
    else
        mchShot(effects, player, tierPotency(player, { { 94, 160 }, { 84, 120 }, { 1, 100 } }))
    end

    return effects
end

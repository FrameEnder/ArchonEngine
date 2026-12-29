-- Heated Split Shot (Lv. 54): 220; 5 Heat.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    mchShot(effects, player, tierPotency(player, { { 94, 220 }, { 84, 200 }, { 1, 180 } }))
    mchHeat(effects, player, 5)

    return effects
end

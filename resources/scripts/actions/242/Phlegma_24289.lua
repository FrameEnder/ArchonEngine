-- Phlegma (Lv. 26): 400 to the first enemy, 30 % less round it.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    sgeMagic(effects, player, tierPotency(player, { { 64, 400 }, { 54, 330 }, { 1, 230 } }), 30)

    return effects
end

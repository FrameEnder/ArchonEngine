-- Earths Reply (Lv. 64): heals the Monk and the party near 300 (500 under Earth's Resolve, Riddle of Earth's 10 s);
-- only with Earth's Rumination.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local resolve = player:get_effect(MNK_EFFECT_RIDDLE_OF_EARTH) ~= nil
    effects:heal(healAmount(player, resolve and 500 or 300))
    effects:consume_effect(MNK_EFFECT_EARTHS_RUMINATION)

    return effects
end

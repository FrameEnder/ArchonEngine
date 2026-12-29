-- Shake It Off (Lv. 68): a barrier of 15 % of max HP for the party near (30 s), 100 over 15 s, and a heal of 300 from 76.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(1457, 0, 30.0)
    effects:barrier_percent(1457, 15)
    effects:heal_over_time(2108, 15.0, healAmount(player, 100))
    if player.level >= 76 then
        effects:heal(healAmount(player, 300))
    end

    return effects
end

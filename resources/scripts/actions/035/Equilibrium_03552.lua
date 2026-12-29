-- Equilibrium (Lv. 58): heals the Warrior 1,200, and 200 over 15 s from 84.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heal_self(healAmount(player, 1200))
    if player.level >= 84 then
        effects:heal_over_time_self(2681, 15.0, healAmount(player, 200))
    end

    return effects
end

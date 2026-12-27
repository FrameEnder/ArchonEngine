-- Sanguine Bite, the imps' in The Crimson Duelist (quest battle 161, BNpcBase 6785): a 2.2 s cast down a line (the
-- sheet's 3 yalms by 2), slashing, 422 to 527 to the player and 436 to 554 to X'rhun, and 1.13 times as much back to
-- the imp (retail's effect 4 on itself, eleven of eleven; its timeline's `recorded_amounts` scale it; Bob's
-- Chronofoil capture 5f05f877 of 2026-12-27.) Against a player a drain gives back what the hit took (action.rs.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local damage = physicalDamage(player, POTENCY)
    effects:damage(DAMAGE_TYPE_SLASHING, damage)
    effects:heal_self(math.floor(damage * 1.13))

    return effects
end

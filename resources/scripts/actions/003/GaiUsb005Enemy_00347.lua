-- Nix That's (812) enemy (BNpcBase 1887, layout 4292674): a hit on its target, about 6 s after it came out, seen in
-- one run of two: 17 to the player (Bob's Chronofoil capture c9145fdc, 2026-11-03, `questkit chronofoil --battle
-- 0.10`). Its timeline's `recorded_amounts` scales it. The Keeper of the Lake's toad (BNpcBase 3683) has it too, on its
-- target as it's pulled: 323, and the Attract sheet's row 28 with it, which draws them in (capture a65853e2,
-- 2026-12-31.)
local POTENCY = 100
local ATTRACT = 28

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))
    effects:attract(ATTRACT)

    return effects
end

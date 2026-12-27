-- Fast Blade again, what Beroald's 9503 leaves (BNpcBase 7855) down the same line 1.07 s after it: slashing, 1 to
-- the second Musosai; it missed the player three times, so what it does to them is a guess (its timeline's
-- `recorded_amounts` scale it; Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, POTENCY))

    return effects
end

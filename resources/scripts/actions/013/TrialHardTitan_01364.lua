-- Titan's Landslide (the Navel (Hard), BNpcBase 247): a 1.9 s cast, a line of 35 yalms and 6 wide before him: 2660
-- to 2935, and the Knockback sheet's row 37, 15 yalms, after it (Bob's Chronofoil capture 4e6e5a6c of 2026-12-30, 5
-- uses.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100
local KNOCKBACK = 37

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, POTENCY))
    effects:knockback(KNOCKBACK)

    return effects
end

-- Crimson Cyclone (the Bowl of Embers (Hard), one of Ifrit's three doubles, BNpcBase 209): a 2.7 s cast, a line of
-- 38 yalms and 12 wide across the arena: 2380 to 2613 (Bob's Chronofoil capture f7428381 of 2026-12-30, 3 uses.) The
-- hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

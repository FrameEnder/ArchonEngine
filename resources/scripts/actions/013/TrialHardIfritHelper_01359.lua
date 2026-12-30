-- Ifrit's helpers' Radiant Plume (the Bowl of Embers (Hard), BNpcBase 434): a 2.7 s cast, 8 yalms round a spot: 1949
-- to a Sage, 898 to someone who guarded (Bob's Chronofoil captures 1fe61bf6 and f7428381 of 2026-12-30, 24 uses.)
-- The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- A razor plume's Featherlance (the Howling Eye (Hard), BNpcBase 241): instant, 8 yalms round it, monoliths too
-- (2320), if it isn't killed in time: 243 to 257 to a Sage, 141 to 176 to a Paladin (Bob's Chronofoil capture
-- 1fe61bf6 of 2026-12-30, 20 uses.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

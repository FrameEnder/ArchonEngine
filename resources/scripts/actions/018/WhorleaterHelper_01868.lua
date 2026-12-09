-- Leviathan's helpers' hit from the barge's north or south end (0, 19 either way) as his 1867 goes off: 705, the tanks
-- 452, up to all eight (40 hits). Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs
-- of The Whorleater (Hard)); its timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

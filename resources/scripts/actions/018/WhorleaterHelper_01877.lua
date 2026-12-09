-- Leviathan's helper's hit where the director put it, on the head's target as his 1876 goes off: 2052 to the tanks,
-- 3267 to others in it (28 hits). Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs
-- of The Whorleater (Hard)); its timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

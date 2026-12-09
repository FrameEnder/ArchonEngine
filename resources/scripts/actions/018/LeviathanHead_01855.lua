-- Leviathan's head's hit round about, no cast (the Action sheet's area): 346 to the damage dealers and healers, 208 to
-- the tanks, up to six at once (59 hits). Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09
-- (three runs of The Whorleater (Hard)); its timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

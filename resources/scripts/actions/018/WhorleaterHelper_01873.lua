-- Leviathan's helper's 2.7 s cast across the barge as he dives over it (the director puts it, facing north; the sheet's
-- area): 1335 to the damage dealers and healers, 833 to the tanks, and Heavy (status 14) for 30 s, its parameter 25
-- (retail's `0E 0E 00 00 19 ...`). Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs
-- of The Whorleater (Hard)); its timeline's `recorded_amounts` scale it.
local POTENCY = 100
local STATUS = 14
local PARAM = 25
local DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:gain_effect(STATUS, PARAM, DURATION)

    return effects
end

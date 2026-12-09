-- The wavetooth Sahagin's (BNpcBase 2691) 1.0 s cast (0.7 shown), a cone of 6 yalms at its target: 587 to a tank (2
-- hits). Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The Whorleater (Hard));
-- its timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

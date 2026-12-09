-- The Wavetooth Sahagin's 0.7 s cast on its target, every 3.1 s: 235 to a tank, 376 to another (14 hits).
-- Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The Whorleater (Hard));
-- its timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

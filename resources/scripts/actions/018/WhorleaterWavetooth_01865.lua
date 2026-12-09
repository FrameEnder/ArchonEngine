-- The wavetooth Sahagin's 3.0 s cast on a spot one of the party stood on (6 yalms round it), which leaves a puddle that
-- gives Hysteria (status 296) to whoever steps in (the director's: content/cfc_72.lua). Never seen in the three runs
-- (it fell first each time): the Action sheet's, and the guides' "if left alive". Its amount isn't known. Bob's
-- Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The Whorleater (Hard)).
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- The wavespine Sahagin's cast where one of the party stood (2.5 s by the sheet, 2.2 shown; 5 yalms round it): 1553 (5
-- hits; only where they were left standing). It leaves a puddle there (event object 2003504, the director's:
-- content/cfc_72.lua). Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The
-- Whorleater (Hard)); its timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

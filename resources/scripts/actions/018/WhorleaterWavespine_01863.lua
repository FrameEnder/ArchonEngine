-- The wavespine Sahagin's cleave (BNpcBase 2692; the sheet's cone, 8 yalms): 928 to the damage dealers and healers, 492
-- to the tanks (71 hits). Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The
-- Whorleater (Hard)); its timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

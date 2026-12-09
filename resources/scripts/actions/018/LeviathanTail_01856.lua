-- Leviathan's tail's cleave, no cast (the sheet's area): blunt, 282 to the damage dealers and healers, 154 to the
-- tanks, up to six at once (28 hits). Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three
-- runs of The Whorleater (Hard)); its timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

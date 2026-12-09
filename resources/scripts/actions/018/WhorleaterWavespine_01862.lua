-- The wavespine Sahagin's hit that paralyses (BNpcBase 2692): blunt, 618, and Paralysis (status 17) for 30 s, 7 of 9
-- times (retail's `0E 11 5A ...`: its first byte 90). Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of
-- 2026-12-09 (three runs of The Whorleater (Hard)); its timeline's `recorded_amounts` scale it.
local POTENCY = 100
local STATUS = 17
local DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))
    effects:gain_effect(STATUS, 0, DURATION, 90)

    return effects
end

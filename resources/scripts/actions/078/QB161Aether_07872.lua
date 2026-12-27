-- Mini, what the hound spat in The Crimson Duelist (quest battle 161, BNpcBase 6784), as it bursts: round itself
-- (the sheet's 8 yalms), magic, 893 and 941 to the player and 1175 and 1229 to X'rhun, and Minimum (438, its
-- parameter 25, 10 s; `modifiers`: a tenth of their damage, half as much again taken; retail's `0E A6 32 19 ...`;
-- its timeline's `recorded_amounts` scale it; Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
local POTENCY = 100
local STATUS = 438
local PARAM = 25
local DURATION = 10.0
local DEALT = 166
local TAKEN = 50

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:gain_effect(STATUS, PARAM, DURATION, DEALT, TAKEN)

    return effects
end

-- Sastasha's BNpcBase 1036 on itself, once a fight: status 125 for 20 s and nothing else (its ActionEffect's one
-- entry, and the EffectResult after it: 8 uses in 31 lives, Bob's and Connor's Chronofoil captures of Sastasha read on
-- 2026-12-11.) No cast, a 0.6 s lock.
local STATUS = 125
local DURATION = 20.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, 0, DURATION)

    return effects
end

-- A satin plume's Thermal Tumult (the Howling Eye (Hard), BNpcBase 1535): instant, 6 yalms round it, if it isn't
-- killed in time: Sleep for 9 s and no damage (Bob's Chronofoil capture 1fe61bf6 of 2026-12-30, once, on both.)
local STATUS = 3
local PARAM = 0
local DURATION = 9.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, PARAM, DURATION)

    return effects
end

-- Death Grip, The Reason Roaille's grappling machines' (quest battle 101, BNpcBase 3509): no cast, from up to 25 yalms.
-- Its target is Seized (609: no timer, 475 to 525 a tick, the Status sheet's 500, and nothing done till the machine
-- falls), the machine rushes to it by the Attract sheet's row 51 (`server/rush.rs`) and Channeling row 55's line ties
-- them (Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of 2026-12-25, six of six.)
local STATUS = 609
local TICK = 500
local ATTRACT = 51
local CHANNELING = 55
local DURATION = 0.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage_over_time(STATUS, DURATION, TICK)
    effects:rush_to_target(ATTRACT)
    effects:channel(CHANNELING)

    return effects
end

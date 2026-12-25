-- Ilsabardian Regen, The Reason Roaille's healer's (quest battle 101, BNpcBase 3511): a 1.7 s cast on its colossus,
-- Rehabilitation (279) with no timer, 955 to 1049 a tick till the healer falls (`modifiers::ENDS_WITH_ITS_SOURCE`;
-- Bob's Chronofoil captures 5458beb9 and 7c9fbc6d of 2026-12-25, two of two.)
local STATUS = 279
local TICK = 1000
local DURATION = 0.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heal_over_time(STATUS, DURATION, TICK)

    return effects
end

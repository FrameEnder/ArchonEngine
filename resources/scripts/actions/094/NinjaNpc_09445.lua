-- Huton, The Reason Roaille's ninjas' (quest battle 101, BNpcBases 3512 and 3513), after their three mudras: status 500
-- on themselves for 70 s, its effect's byte 241, -15 as a signed one: 15 % off what they wait between swings (one
-- every 2.6 s with it; Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of 2026-12-25, nine of nine; their
-- timelines' clock has it.)
local STATUS = 500
local PARAM = 241
local DURATION = 70.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(STATUS, PARAM, DURATION)

    return effects
end

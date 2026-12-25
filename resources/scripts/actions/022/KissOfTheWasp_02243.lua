-- Kiss of the Wasp, on oneself: status 489 (physical damage up, its effect's byte 5; no timer.) The Reason Roaille's
-- ninjas (quest battle 101, BNpcBases 3512 and 3513) use it 4.7 to 4.9 s after they come out, nine of nine (Bob's
-- Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of 2026-12-25; their recorded amounts have it in them.)
local STATUS = 489
local PARAM = 5
local DURATION = 0.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(STATUS, PARAM, DURATION)

    return effects
end

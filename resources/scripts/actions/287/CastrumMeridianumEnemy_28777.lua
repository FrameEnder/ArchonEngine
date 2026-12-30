-- Castrum Meridianum's first boss's soldiers' 28777 (BNpcBase 14539, 14540): a 5.7 s cast on itself: status 290
-- (param 44) on it (Connor's Chronofoil capture af05916c of 2026-11-09 and Bob's 9ba7d981 and 50e72631 of 2026-11-17,
-- three runs.) The status has no timer (Kawari Witness and Bob's capture 6320ae56 of 2026-11-18); it's
-- Damage Up: they hit four times as hard with it (`modifiers::DAMAGE_UP`, worked out 2026-12-30.)

local STATUS = 290
local STATUS_PARAM = 44
local DURATION = 0.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, STATUS_PARAM, DURATION)

    return effects
end

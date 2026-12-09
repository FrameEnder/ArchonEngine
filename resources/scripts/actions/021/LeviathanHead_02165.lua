-- Leviathan's his head: it turns back physical attacks from out of melee (`server/reflect.rs`): status 478 on itself,
-- parameter 100, with no end (retail's `0E DE 1E 06 64 ...`: its first two bytes 30 and 6), as it comes up (7 times).
-- Bob's Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The Whorleater (Hard)).
local STATUS = 478
local PARAM = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, PARAM, 0.0, 30, 6)

    return effects
end

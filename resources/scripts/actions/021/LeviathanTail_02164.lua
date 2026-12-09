-- Leviathan's his tail: it turns back magic (`server/reflect.rs`): status 477 on itself, parameter 100, with no end
-- (retail's `0E DD 28 07 64 ...`: its first two bytes 40 and 7), as it comes up (7 times). Bob's Chronofoil captures
-- 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The Whorleater (Hard)).
local STATUS = 477
local PARAM = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, PARAM, 0.0, 40, 7)

    return effects
end

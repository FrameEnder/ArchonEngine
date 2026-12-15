-- Ramuh's Terror on one of the party, a 3.0 s cast (2.7 shown) with Lockon 1 over them from its start: status 66 for
-- 40 s and nothing else (its ActionEffect's one entry, and the EffectResult 0.8 s after it: 11 of 11). The status
-- ended early whenever his 2274 or his helpers' 2277 or 2278 landed on them (seven times; the director,
-- content/cfc_77.lua.) Bob's Chronofoil capture a36714ff of 2026-12-15 (The Striking Tree (Hard), two pulls;
-- 13db7328's and c121cda7's one each agree).
local STATUS_TERROR = 66
local DURATION = 40.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS_TERROR, 0, DURATION)

    return effects
end

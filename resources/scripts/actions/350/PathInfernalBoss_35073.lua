-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): the enemy's 35073 (no
-- cast): status 2056 on itself (param 635, as its end named it) and effect 73 with 31, as retail sent it (what 73
-- does isn't known).
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(2056, 635, 0.0)
    effects:unknown_effect(73, 31, 128)
    return effects
end

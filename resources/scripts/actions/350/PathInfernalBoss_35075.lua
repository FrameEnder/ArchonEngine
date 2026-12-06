-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): the enemy's 35075 (no
-- cast): effect 73 with 32, as retail sent it (what 73 does isn't known).
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:unknown_effect(73, 32, 128)
    return effects
end

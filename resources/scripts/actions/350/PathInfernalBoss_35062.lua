-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): the enemy's 35062
-- (2.7 s, on its ally): status 3755 on him for 26 s (retail's effect also showed his 1963 as kind 16, which Kawari
-- has no name for.)
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(3755, 0, 26.0)
    return effects
end

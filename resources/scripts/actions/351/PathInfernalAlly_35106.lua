-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): the ally's 35106:
-- 3902 of his own health back (twice in the clear, after 35903 and after 35082.)
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heal_self(3902)
    return effects
end

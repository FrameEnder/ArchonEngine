-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): a helper's 36118 (1.1
-- s, on the player): the Attract sheet's row 62, which draws them to it.
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:attract(62)
    return effects
end

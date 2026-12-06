-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): the enemy's 35046
-- (2.7 s): status 3771 on itself (param 0), there 30 and 56 s in the clear, until the quick time event after it was
-- over; the director takes it off.
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(3771, 0, 0.0)
    return effects
end

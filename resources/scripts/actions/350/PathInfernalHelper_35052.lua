-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): a helper's 35052 (2.4
-- s), over the same area as 35051 and 36051: status 3787 for 2.0 s on whoever is in it, after which the director
-- gives them 3711 (the moment to dodge) until the attack lands.
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(3787, 0, 2.0)
    effects:heard()
    return effects
end

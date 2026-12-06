-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): the player's first
-- duty action (33997, aimed at the ground: a step that way): status 3709 on them for 2.0 s, in which the enemy's
-- attacks do nothing to them (`effects:evaded_with`), and 3711 (the moment to dodge) gone.
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(3709, 0, 2.0)
    effects:consume_effect(3711)
    return effects
end

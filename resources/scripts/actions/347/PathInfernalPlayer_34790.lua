-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): the player's second
-- duty action (34790): 9883 on the enemy, eleven times of eleven whatever their class's stats (retail's effect 60
-- `[1, 2]` with it isn't sent: Kawari has no name for it.)
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_UNIQUE, 9883)
    return effects
end

-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): a helper's 35060 (9.4
-- s): one of 35056's four charges, a lane 20 wide across the arena (`director:aim_action`). 1558 on the player
-- (three hits); status 783 with it (1.2 to 1.6 s on the player, seven times.)
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, magicalDamage(player, POTENCY))
    -- Whoever is dodging (status 3709, the player's 33997) takes nothing of it, and the director hears.
    effects:evaded_with(3709)
    effects:gain_effect(783, 0, 1.5)
    return effects
end

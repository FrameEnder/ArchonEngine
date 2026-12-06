-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): the ally's 36255 (4.7
-- s): 21001 on each of the four that stand while the enemy is away, 25 s after they could be targeted.
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

local POTENCY = 1000

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_UNIQUE, magicalDamage(player, POTENCY))
    return effects
end

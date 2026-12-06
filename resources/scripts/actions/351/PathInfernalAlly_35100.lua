-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): the ally's 35100: 320
-- on the enemy (the median of the clear's.)
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, magicalDamage(player, POTENCY))
    return effects
end

-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): a helper's 35903 (9.3
-- s): the third of 35056's charges as it catches the enemy's ally, 3902 on him with status 1963 (both runs that got
-- there.)
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_UNIQUE, magicalDamage(player, POTENCY))
    effects:gain_effect(1963, 0, 0.0)
    return effects
end

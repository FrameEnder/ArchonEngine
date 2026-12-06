-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): a helper's 36130 (0.5
-- s): everyone within 40 yalms, 225 on the player with status 783 and 433 on the ally (who has 1963 by then.)
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_UNIQUE, magicalDamage(player, POTENCY))
    effects:gain_effect(783, 0, 1.5)
    return effects
end

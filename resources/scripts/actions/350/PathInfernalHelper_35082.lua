-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): a helper's 35082 (no
-- cast, 0.6 s after the enemy's 35080): everyone, 2703 on the player and 4944 on the ally in the clear (the four had
-- fallen 35 s into their 80.)
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_UNIQUE, magicalDamage(player, POTENCY))
    return effects
end

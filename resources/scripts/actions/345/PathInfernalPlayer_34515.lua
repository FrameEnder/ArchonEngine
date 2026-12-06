-- The Path Infernal's duty (InstanceContent 5066, ContentFinderCondition 959, territory 1166): what the player's
-- first duty action is for 5 s after a dodge (status 3710, which it takes off): 3294 on the enemy, thirteen times of
-- thirteen (retail's effect 60 `[1, 1]` with it isn't sent.)
-- Bob's Chronofoil capture d9454551 of 2026-12-06 (five runs, one the clear); content/questbattle/5066.lua.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_UNIQUE, 3294)
    effects:consume_effect(3710)
    -- (The director's hint to use it ends with its first use.)
    effects:heard()
    return effects
end

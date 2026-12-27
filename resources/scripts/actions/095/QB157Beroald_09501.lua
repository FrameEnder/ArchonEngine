-- Bloodstain, Beroald's in Master Musosai's quest battle (157, BNpcBase 7852): a 2.7 s cast round himself (the
-- sheet's 5 yalms), magic, 1013 to 1064 to the player (three hits, two misses; its timeline's `recorded_amounts`
-- scale it; Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

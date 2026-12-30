-- Friction (the Howling Eye (Hard), Garuda and her sisters, BNpcBases 242, 1566 and 1567): instant, 5 yalms round
-- one of the party at random, monoliths too (3102 to 3103): 1053 to 1166 (Bob's Chronofoil capture f7428381 of
-- 2026-12-30, 11 uses.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- Wicked Wheel (the Howling Eye (Hard), Garuda and her sisters): instant, 7 yalms round her, monoliths too: 873 and
-- 936 (Bob's Chronofoil capture f7428381 of 2026-12-30, 5 uses.) The hit is scaled to the timeline's recorded
-- amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, POTENCY))

    return effects
end

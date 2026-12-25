-- Death Blossom, The Reason Roaille's ninjas' (quest battle 101, BNpcBases 3512 and 3513): a 1.8 s cast, everyone within
-- 5 yalms of them (499 to 585; Bob's Chronofoil captures 5458beb9, 7c9fbc6d and 2541c877 of 2026-12-25, six times;
-- their timelines' `recorded_amounts`.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, POTENCY))

    return effects
end

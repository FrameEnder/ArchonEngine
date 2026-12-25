-- Suiyaku, The Reason Roaille's first ninja's heal (quest battle 101, BNpcBase 3512): a 1.7 s cast (1.4 under his
-- Huton) on a hurt ally, 505 to 507 (Bob's Chronofoil captures 5458beb9 and 7c9fbc6d of 2026-12-25, three times; his
-- timeline's `recorded_amounts`.)
local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heal(healAmount(player, POTENCY))

    return effects
end

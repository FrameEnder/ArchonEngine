-- Physick (Lv. 4), Scholar.
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 85, 450 }, { 1, 400 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heal(healAmount(player, classPotency(player, tierPotency(player, POTENCY), TRAITS_ACN_MAIM_AND_MEND)))

    return effects
end

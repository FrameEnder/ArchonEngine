-- Throwing Dagger (Lv. 15): ranged.
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 84, 200 }, { 1, 120 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, tierPotency(player, POTENCY)))

    return effects
end

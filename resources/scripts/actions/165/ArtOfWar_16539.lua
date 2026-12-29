-- Art of War (Lv. 46): all nearby enemies.
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 54, 165 }, { 1, 150 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, POTENCY)
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, classPotency(player, potency, TRAITS_ACN_MAIM_AND_MEND)))

    return effects
end

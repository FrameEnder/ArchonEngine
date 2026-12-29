-- Ruin II (Lv. 38), Scholar: instant.
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 82, 220 }, { 72, 200 }, { 64, 180 }, { 54, 160 }, { 1, 140 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, POTENCY)
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, classPotency(player, potency, TRAITS_ACN_MAIM_AND_MEND)))

    return effects
end

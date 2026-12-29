-- Spinning Edge (Lv. 1).
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 300 }, { 84, 220 }, { 1, 180 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, tierPotency(player, POTENCY)))
    ninGainNinki(effects, player, 5)
    ninBunshin(effects, player, false)

    return effects
end

-- Gust Slash (Lv. 4), after Spinning Edge.
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 240 }, { 84, 160 }, { 74, 120 }, { 1, 100 } }
local COMBO_POTENCY = { { 94, 400 }, { 84, 320 }, { 74, 280 }, { 1, 260 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, POTENCY)
    if in_combo then
        potency = tierPotency(player, COMBO_POTENCY)
    end
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency))
    if in_combo then
        ninGainNinki(effects, player, 5)
    end
    ninBunshin(effects, player, false)

    return effects
end

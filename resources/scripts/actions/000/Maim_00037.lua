-- Maim (Lv. 4), after Heavy Swing.
-- Combo bonus: Beast Gauge +10 (Global.lua's warGainBeast).
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 190 }, { 84, 150 }, { 1, 100 } }
local COMBO_POTENCY = { { 94, 340 }, { 84, 300 }, { 1, 250 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if isPlayerCaster(player) then
        warBerserk(effects, player)
    end
    local potency = tierPotency(player, POTENCY)
    if in_combo then
        potency = tierPotency(player, COMBO_POTENCY)
    end
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency))
    if in_combo then
        warGainBeast(effects, player, 10)
    end

    return effects
end

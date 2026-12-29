-- Storm's Path (Lv. 26), after Maim. Combo bonus: restores own HP.
-- Combo bonus: Beast Gauge +20 (Global.lua's warGainBeast).
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 220 }, { 84, 160 }, { 1, 100 } }
local COMBO_POTENCY = { { 94, 500 }, { 84, 440 }, { 1, 380 } }
local HEAL_POTENCY = 250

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
        effects:heal_self(healAmount(player, HEAL_POTENCY))
        warGainBeast(effects, player, 20)
    end

    return effects
end

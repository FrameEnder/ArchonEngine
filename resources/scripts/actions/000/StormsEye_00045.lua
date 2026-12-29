-- Storm's Eye (Lv. 50), after Maim. Combo bonus: Surging Tempest (+10% damage, 30 s).
-- Combo bonus: Beast Gauge +10 (Global.lua's warGainBeast).
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 220 }, { 84, 160 }, { 1, 100 } }
local COMBO_POTENCY = { { 94, 500 }, { 84, 440 }, { 1, 380 } }
local EFFECT_SURGING_TEMPEST = 2677
local DURATION = 30.0
local MAX_DURATION = 60.0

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
        -- A refresh adds to the time left, up to 60 s (retail, Bob's Chronofoil captures.)
        local left = player:effect_time_left(EFFECT_SURGING_TEMPEST) or 0
        effects:gain_effect_self(EFFECT_SURGING_TEMPEST, 0, math.min(left + DURATION, MAX_DURATION))
        warGainBeast(effects, player, 10)
    end

    return effects
end

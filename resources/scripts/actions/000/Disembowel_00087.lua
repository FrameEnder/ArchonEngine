-- Disembowel (Lv. 18), after True Thrust. Combo bonus: Power Surge (+10% damage, 30 s).
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 76, 140 }, { 1, 100 } }
local COMBO_POTENCY = { { 76, 250 }, { 1, 210 } }
local EFFECT_POWER_SURGE = 2720
local DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    drgWeaponskill(effects, player)
    local potency = tierPotency(player, POTENCY)
    if in_combo then
        potency = tierPotency(player, COMBO_POTENCY)
    end
    effects:damage(DAMAGE_TYPE_PIERCING, drgDamage(player, potency))
    if in_combo then
        effects:gain_effect_self(EFFECT_POWER_SURGE, 0, DURATION)
    end

    return effects
end

-- Piercing Talon (Lv. 15): ranged; stronger with Enhanced Piercing Talon (from Elusive Jump), which it uses up.
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 76, 200 }, { 1, 150 } }
local ENHANCED_POTENCY = { { 76, 350 }, { 1, 250 } }
local EFFECT_ENHANCED_PIERCING_TALON = 1870

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    drgWeaponskill(effects, player)
    local potency = tierPotency(player, POTENCY)
    if player:get_effect(EFFECT_ENHANCED_PIERCING_TALON) ~= nil then
        potency = tierPotency(player, ENHANCED_POTENCY)
        effects:consume_effect(EFFECT_ENHANCED_PIERCING_TALON)
    end
    effects:damage(DAMAGE_TYPE_PIERCING, drgDamage(player, potency))

    return effects
end

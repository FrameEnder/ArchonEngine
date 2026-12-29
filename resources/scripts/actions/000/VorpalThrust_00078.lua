-- Vorpal Thrust (Lv. 4), after True Thrust.
-- Also used by Miraudont in a quest battle (recorded_amounts there); NPCs never have a combo, so they keep NPC_POTENCY.
-- Potencies: the game's own tooltips (7.x), by level.
local NPC_POTENCY = 140
local POTENCY = { { 76, 130 }, { 1, 100 } }
local COMBO_POTENCY = { { 76, 280 }, { 1, 250 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if not isPlayerCaster(player) then
        effects:damage(DAMAGE_TYPE_PIERCING, physicalDamage(player, NPC_POTENCY))
        return effects
    end
    drgWeaponskill(effects, player)

    local potency = tierPotency(player, POTENCY)
    if in_combo then
        potency = tierPotency(player, COMBO_POTENCY)
    end
    effects:damage(DAMAGE_TYPE_PIERCING, drgDamage(player, potency))

    return effects
end

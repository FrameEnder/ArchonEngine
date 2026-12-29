-- True Thrust (Lv. 1).
-- NPCs use this ID too (quest battles): they keep NPC_POTENCY and nothing else, see isPlayerCaster.
-- Potencies: the game's own tooltips (7.x), by level.
local NPC_POTENCY = 170
local POTENCY = { { 76, 230 }, { 1, 170 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if not isPlayerCaster(player) then
        effects:damage(DAMAGE_TYPE_PIERCING, physicalDamage(player, NPC_POTENCY))
        return effects
    end
    drgWeaponskill(effects, player)

    effects:damage(DAMAGE_TYPE_PIERCING, drgDamage(player, tierPotency(player, POTENCY)))

    return effects
end

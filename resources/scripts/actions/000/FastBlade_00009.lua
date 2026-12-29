-- Fast Blade (Lv. 1)
-- NPCs use this ID too (quest battles): they keep NPC_POTENCY and nothing else, see isPlayerCaster.
-- Potencies: the game's own tooltips (7.x), by level.
local NPC_POTENCY = 150
local POTENCY = { { 94, 220 }, { 84, 200 }, { 1, 150 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if not isPlayerCaster(player) then
        effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, NPC_POTENCY))
        return effects
    end

    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, tierPotency(player, POTENCY)))

    return effects
end

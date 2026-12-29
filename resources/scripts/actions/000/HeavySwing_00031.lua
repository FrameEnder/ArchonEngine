-- Heavy Swing (Lv. 1).
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 240 }, { 84, 200 }, { 1, 150 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if isPlayerCaster(player) then
        warBerserk(effects, player)
    end
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, tierPotency(player, POTENCY)))

    return effects
end

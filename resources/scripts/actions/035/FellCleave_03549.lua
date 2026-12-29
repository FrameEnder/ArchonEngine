-- Fell Cleave (Lv. 54): 580; 50 Beast Gauge, nothing under Inner Release, where it is surely a critical direct hit.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if isPlayerCaster(player) then
        warBerserk(effects, player)
    end
    if not warReleaseHit(effects, player) then
        warSpendBeast(effects, player)
    end
    local potency = tierPotency(player, { { 94, 580 }, { 1, 520 } })
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency))

    return effects
end

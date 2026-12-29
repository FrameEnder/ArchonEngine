-- Empyreal Arrow (Lv. 54): 260; a Repertoire of the song being sung.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 260 }, { 1, 240 } })
    local amount = physicalDamage(player, classPotency(player, potency, TRAITS_ARC_ACTION_DAMAGE))
    effects:damage(DAMAGE_TYPE_PIERCING, amount)
    if isPlayerCaster(player) then
        brdRepertoire(effects, player, 1.0)
    end

    return effects
end

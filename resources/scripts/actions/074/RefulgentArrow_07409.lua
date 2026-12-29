-- Refulgent Arrow (Lv. 70): 280; only with Hawk's Eye or Barrage (it uses them up).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 280 }, { 1, 260 } })
    local amount = physicalDamage(player, classPotency(player, potency, TRAITS_ARC_ACTION_DAMAGE))
    effects:damage(DAMAGE_TYPE_PIERCING, amount)
    brdUseHawksEye(effects, player)
    brdRepertoire(effects, player)

    return effects
end

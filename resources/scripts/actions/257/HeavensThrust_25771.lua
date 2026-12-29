-- Heavens Thrust (Lv. 86): 160, 460 after Lance Barrage.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    drgWeaponskill(effects, player)
    local potency = tierPotency(player, { { 94, 160 }, { 1, 100 } })
    if in_combo then
        potency = tierPotency(player, { { 94, 460 }, { 1, 400 } })
    end
    effects:damage(DAMAGE_TYPE_PIERCING, drgDamage(player, potency))

    return effects
end

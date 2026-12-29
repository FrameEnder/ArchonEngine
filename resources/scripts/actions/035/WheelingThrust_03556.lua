-- Wheeling Thrust (Lv. 58): 140, 300 after Chaotic Spring 40 more from the rear; 40 less below 94.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    drgWeaponskill(effects, player)
    local base = tierPotency(player, { { 94, 140 }, { 1, 100 } })
    local potency = in_combo and base + 160 or base
    local bonus
    potency, bonus = sidedPotency(player, base, potency, "rear", 40)
    effects:damage(DAMAGE_TYPE_PIERCING, drgDamage(player, potency), bonus)

    return effects
end

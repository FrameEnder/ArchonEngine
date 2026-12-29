-- Armor Crush (Lv. 54): 240, 440 after Gust Slash: two Kazematoi and Ninki (15 from
-- 84); 60 more from the flank; less below 94 and 74.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local base = tierPotency(player, { { 94, 240 }, { 74, 140 }, { 1, 100 } })
    local potency = base
    if in_combo then
        potency = base + 200
        effects:gauge_add("kazematoi", 2)
        ninGainNinki(effects, player, tierPotency(player, NIN_FINISHER_NINKI))
    end
    local bonus
    potency, bonus = sidedPotency(player, base, potency, "flank", 60)
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency), bonus)

    return effects
end

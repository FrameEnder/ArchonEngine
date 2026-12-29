-- Aeolian Edge (Lv. 26), after Gust Slash.
-- 60 more from the target's rear.
-- Potencies: the game's own tooltips (7.x), by level.
local POTENCY = { { 94, 220 }, { 74, 140 }, { 1, 100 } }

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local base = tierPotency(player, POTENCY)
    local potency = base
    if in_combo then
        potency = base + 180
        ninGainNinki(effects, player, tierPotency(player, NIN_FINISHER_NINKI))
    end
    -- Each Kazematoi (Armor Crush's) adds 100 and is spent.
    if player:gauge("kazematoi") > 0 then
        base = base + 100
        potency = potency + 100
        effects:gauge_add("kazematoi", -1)
    end
    local bonus
    potency, bonus = sidedPotency(player, base, potency, "rear", 60)
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency), bonus)
    ninBunshin(effects, player, false)

    return effects
end

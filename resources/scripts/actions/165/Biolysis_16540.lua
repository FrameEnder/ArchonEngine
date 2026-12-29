-- Biolysis (Lv. 72): 85 over 30 s.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 85 }, { 1, 70 } })
    local tick = magicalDamage(player, classPotency(player, potency, TRAITS_ACN_MAIM_AND_MEND))
    effects:damage_over_time(SCH_EFFECT_BIOLYSIS, 30.0, tick)

    return effects
end

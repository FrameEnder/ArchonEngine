-- Higanbana (Lv. 30): 200 and 45 over 60 s (50 from 94); one Sen; a Meditation stack from 80.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    samDamage(effects, player, 200)
    local potency = tierPotency(player, { { 94, 50 }, { 1, 45 } })
    effects:damage_over_time(SAM_EFFECT_HIGANBANA, 60.0, physicalDamage(player, potency))
    samIaijutsu(effects, player)
    -- (Master Musosai's quest battle counts the kinds it has seen, `onPlayerAction`.)
    effects:heard()

    return effects
end

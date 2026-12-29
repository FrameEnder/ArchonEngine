-- Fountain (Lv. 2): 120, 280 after Cascade with Silken Flow half the time (30 s); 5 Esprit from 76.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        dncDamage(effects, player, tierPotency(player, { { 94, 280 }, { 1, 260 } }))
        dncChance(effects, DNC_EFFECT_SILKEN_FLOW, 0.5)
    else
        dncDamage(effects, player, tierPotency(player, { { 94, 120 }, { 1, 100 } }))
    end
    dncEsprit(effects, player)

    return effects
end

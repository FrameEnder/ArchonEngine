-- Reaving Fangs (Lv. 10): 200, 300 with Honed Reavers; Honed Steel (60 s).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 74, 200 }, { 1, 180 } })
    vprDamage(effects, player, potency + vprBonus(effects, player, VPR_EFFECT_HONED_REAVERS, 100))
    effects:gain_effect_self(VPR_EFFECT_HONED_STEEL, 0, 60.0)

    return effects
end

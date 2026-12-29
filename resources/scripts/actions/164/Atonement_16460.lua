-- Atonement (Lv. 76): 460, only with Atonement Ready; gives Supplication Ready (30 s) and MP.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = tierPotency(player, { { 94, 460 }, { 84, 400 }, { 1, 360 } })
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency))
    effects:consume_effect(PLD_EFFECT_ATONEMENT_READY)
    effects:gain_effect_self(PLD_EFFECT_SUPPLICATION_READY, 0, 30.0)
    effects:restore_mp(400)

    return effects
end

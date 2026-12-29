-- Auto Crossbow (Lv. 52): 180 to the enemies in a cone; an Overheated stack.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    mchShot(effects, player, tierPotency(player, { { 94, 180 }, { 1, 140 } }), true)
    effects:consume_effect_stack(MCH_EFFECT_OVERHEATED)

    return effects
end

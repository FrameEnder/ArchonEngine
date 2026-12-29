-- Blazing Shot (Lv. 68): 240; an Overheated stack (the 15 s off Double Check and Checkmate isn't done).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    mchShot(effects, player, tierPotency(player, { { 94, 240 }, { 1, 220 } }))
    effects:consume_effect_stack(MCH_EFFECT_OVERHEATED)

    return effects
end

-- Macrocosmos (Lv. 90): 270 to the first enemy near, 40 % less to the rest; Macrocosmos (15 s) for the party.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    astMagic(effects, player, tierPotency(player, { { 94, 270 }, { 1, 250 } }), 40)
    effects:gain_effect(AST_EFFECT_MACROCOSMOS, 0, 15.0)

    return effects
end

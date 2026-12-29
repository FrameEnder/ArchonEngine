-- Acorn Bomb, familiar 36's Trick: 500 at 100 Familiar TP to 1,250 at 250; Nightmare.
-- A Beastmaster's familiar (`server/familiar.rs`), whose damage is worked out with its master's stats.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, bstTrick(player, 500, 1250)))
    effects:gain_effect(423, 0, 30.0)

    return effects
end

-- Hawkish Talons (Lv. 50): 1,200 for all 250 TP to everyone it catches; Moonstalker.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, 1200))
    effects:gauge_set("tp", 0)
    effects:instinct(BST_MOONSTALKER, 1200)

    return effects
end

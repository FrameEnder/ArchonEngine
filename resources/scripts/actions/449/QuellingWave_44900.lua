-- Quelling Wave (Lv. 22): water damage for 350, and 10 TP; 50 more for a beneficial status it takes off.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, physicalDamage(player, 350))
    effects:gauge_add("tp", 10)
    effects:strips("tp", 50)

    return effects
end

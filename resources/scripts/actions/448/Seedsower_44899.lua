-- Seedsower (Lv. 22): Seeds Sown on those around: 10 % less damage from them, and 25 a tick, for 60 s.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:on_enemies()
    effects:damage_over_time(4622, 60.0, physicalDamage(player, 25))

    return effects
end

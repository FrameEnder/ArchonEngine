-- Axeblade Bite (Lv. 2): 260, 500 after Smash Axe, with 13 TP for it from 4.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = 260
    if in_combo then
        potency = 500
        if player.level >= 4 then
            effects:gauge_add("tp", 13)
        end
    end
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency), in_combo and bonusPercent(260, 500) or 0)

    return effects
end

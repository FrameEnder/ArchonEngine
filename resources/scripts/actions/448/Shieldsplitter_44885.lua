-- Shieldsplitter (Lv. 12): 280, 600 after Axeblade Bite, with 15 TP for it.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = 280
    if in_combo then
        potency = 600
        effects:gauge_add("tp", 15)
    end
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency), in_combo and bonusPercent(280, 600) or 0)

    return effects
end

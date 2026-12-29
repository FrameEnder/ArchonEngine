-- Soul Crush (Lv. 22): 300, or 1,000 and 100 TP if it cuts a cast short.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency = 300
    if player.target_casting then
        potency = 1000
        effects:gauge_add("tp", 100)
    end
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency))
    effects:interrupt()

    return effects
end

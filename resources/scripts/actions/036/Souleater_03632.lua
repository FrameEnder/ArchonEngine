-- Souleater (Lv. 26): 260, 480 after Syphon Strike with 300 healed and 20 Blood (62).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        drkDamage(effects, player, tierPotency(player, { { 94, 480 }, { 84, 360 }, { 1, 320 } }))
        effects:heal_self(healAmount(player, 300))
        if player.level >= 62 then
            effects:gauge_add("blood", 20)
        end
    else
        drkDamage(effects, player, tierPotency(player, { { 94, 260 }, { 84, 140 }, { 1, 100 } }))
    end
    drkWeaponskill(effects, player)

    return effects
end

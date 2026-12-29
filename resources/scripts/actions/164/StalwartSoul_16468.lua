-- Stalwart Soul (Lv. 40): 120 to all enemies near, 160 after Unleash with 600 MP back and 20 Blood (62).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        drkDamage(effects, player, tierPotency(player, { { 94, 160 }, { 1, 140 } }), DAMAGE_TYPE_MAGIC)
        effects:restore_mp(600)
        if player.level >= 62 then
            effects:gauge_add("blood", 20)
        end
    else
        drkDamage(effects, player, tierPotency(player, { { 94, 120 }, { 1, 100 } }), DAMAGE_TYPE_MAGIC)
    end
    drkWeaponskill(effects, player)

    return effects
end

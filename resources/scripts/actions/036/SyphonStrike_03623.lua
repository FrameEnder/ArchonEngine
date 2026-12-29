-- Syphon Strike (Lv. 2): 240, 380 after Hard Slash with 600 MP back.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        drkDamage(effects, player, tierPotency(player, { { 94, 380 }, { 84, 260 }, { 1, 240 } }))
        effects:restore_mp(600)
    else
        drkDamage(effects, player, tierPotency(player, { { 94, 240 }, { 84, 120 }, { 1, 100 } }))
    end
    drkWeaponskill(effects, player)

    return effects
end

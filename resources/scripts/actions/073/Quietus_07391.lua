-- Quietus (Lv. 64): 240 to all enemies near; 50 Blood (none under Delirium before 96).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    drkDamage(effects, player, tierPotency(player, { { 94, 240 }, { 1, 200 } }))
    if player.level < 96 and player:get_effect(DRK_EFFECT_DELIRIUM) ~= nil then
        effects:consume_effect_stack(DRK_EFFECT_DELIRIUM)
    else
        effects:gauge_add("blood", -50)
    end
    drkWeaponskill(effects, player)

    return effects
end

-- Gnashing Fang (Lv. 60): 440; a Cartridge; Ready to Rip (10 s) from 70.
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    gnbDamage(effects, player, tierPotency(player, { { 94, 440 }, { 1, 330 } }))
    effects:gauge_add("cartridges", -1)
    if player.level >= 70 then
        effects:gain_effect_self(GNB_EFFECT_READY_TO_RIP, 0, 10.0)
    end

    return effects
end

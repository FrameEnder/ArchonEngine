-- Solid Barrel (Lv. 26): 240, 460 after Brutal Shell with a Cartridge (30).
-- Potencies: the game's own tooltips (7.x), by level; those above are level 100's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if in_combo then
        gnbDamage(effects, player, tierPotency(player, { { 94, 460 }, { 84, 360 }, { 1, 320 } }))
        if player.level >= 30 then
            gnbAddCartridges(effects, player, 1)
        end
    else
        gnbDamage(effects, player, tierPotency(player, { { 94, 240 }, { 84, 140 }, { 1, 100 } }))
    end

    return effects
end

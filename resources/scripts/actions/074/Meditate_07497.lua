-- Meditate (Lv. 60): in battle, 50 Kenki and from 80 three Meditation stacks over 15 s held. No capture has one: here
-- they come at once (known-issues.md).
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    if player.in_combat then
        samKenki(effects, player, { { 60, 50 } })
        if player.level >= 80 then
            effects:gauge_add("meditation", 3)
        end
    end

    return effects
end

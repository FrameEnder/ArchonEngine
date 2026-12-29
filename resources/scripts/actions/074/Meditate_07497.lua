-- Meditate (Lv. 60): 15 s held; in battle every 3 s of it gives 10 Kenki, and from 80 a stack of Meditation (up to
-- three). Moving, turning or acting ends it (server/channel.rs.)
-- Potencies: none. No capture has a Meditate: the 50 Kenki of a whole one over the server's 3 s ticks, and a stack with
-- each, are a guess from its tooltip (7.x: "gradually increases your Kenki Gauge").

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect_self(SAM_EFFECT_MEDITATE, 0, 15.0)
    effects:gauge_over_time(SAM_EFFECT_MEDITATE, "kenki", 10)
    if player.level >= 80 then
        effects:gauge_over_time(SAM_EFFECT_MEDITATE, "meditation", 1)
    end

    return effects
end

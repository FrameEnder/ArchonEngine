-- Parting Blow (Lv. 6): the familiar's Aetheric Burst, and it leaves; 24 Familiar TP from 8.
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:familiar("parting_blow")
    if player.level >= 8 then
        effects:gauge_add("familiar_tp", 24)
    end

    return effects
end

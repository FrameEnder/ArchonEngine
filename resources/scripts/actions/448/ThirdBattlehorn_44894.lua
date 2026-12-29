-- Third Battlehorn (Lv. 20): calls the beast on it (`server/familiar.rs`, `summon`).
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:unknown_effect(62, 357, 0x80)
    effects:battlehorn(3)

    return effects
end

-- Capture (Lv. 1): an attack for 100 that leaves its target 1 HP and marks it for two minutes: the pact is decided as
-- it falls (`server/familiar.rs`, `chance`).
-- Its numbers are its text's (7.56), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, 100))
    effects:unknown_effect(62, 355, 0x80)
    effects:capture()

    return effects
end

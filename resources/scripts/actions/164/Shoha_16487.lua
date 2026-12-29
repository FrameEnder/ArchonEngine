-- Shoha (Lv. 80): 560 (640 from 94) to the first enemy in a line, 40 % less to the rest; three Meditation stacks.
-- Potencies: the game's own tooltips (7.x), by level.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:aoe_falloff(40)
    samDamage(effects, player, tierPotency(player, { { 94, 640 }, { 1, 560 } }))
    effects:gauge_set("meditation", 0)

    return effects
end

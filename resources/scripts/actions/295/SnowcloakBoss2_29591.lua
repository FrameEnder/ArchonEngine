-- Frozen Circle: Snowcloak's second boss's helper's (BNpcBase 9020) 4.7 s ring round him, 3.0 s after his 29586: 2284
-- to the player. From Bob's Chronofoil capture 44b21690 (2026-12-23, visit 0.4: Snowcloak, territory 1062, one run
-- with Duty Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

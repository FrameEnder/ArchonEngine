-- Lunar Cry: Snowcloak's last boss's (BNpcBase 14713) 7.7 s cast on whoever isn't behind a shard
-- (`action_areas.json`'s `sheltered_by`): 4736 and 4932 to the player. From Bob's Chronofoil capture 44b21690
-- (2026-12-21, visit 0.4: Snowcloak, territory 1062, one run with Duty Support). Its area and cast are the Action
-- sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 700
-- Deep Freeze for 10 s, its bearer held where they are; 333 to 362 every 3 s (nine ticks on the player.)
local DEEP_FREEZE = 3479
local FREEZE_SECONDS = 10.0
local FREEZE_TICK = 345

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))
    effects:damage_over_time(DEEP_FREEZE, FREEZE_SECONDS, FREEZE_TICK, 1, 94)

    return effects
end

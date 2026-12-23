-- A shard of Snowcloak's last boss's (BNpcBase 14714) falling, 2.2 s, 4 yalms round it: 1022 to the player. From Bob's
-- Chronofoil capture 44b21690 (2026-12-23, visit 0.4: Snowcloak, territory 1062, one run with Duty Support). Its area
-- and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_PIERCING, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

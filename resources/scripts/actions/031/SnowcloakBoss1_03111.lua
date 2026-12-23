-- Cold Wave: Snowcloak's first boss's helpers' (BNpcBase 3374) 3.7 s cast, 8 yalms round where someone stood: 508
-- to the player, who was Frozen (3286) 0.6 s later (content/cfc_27.lua.)
-- From Bob's Chronofoil capture 44b21690 (2026-12-21, visit 0.4: Snowcloak, territory 1062, one run with Duty
-- Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

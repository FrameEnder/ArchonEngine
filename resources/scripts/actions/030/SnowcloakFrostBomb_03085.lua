-- Hypothermal Combustion: Snowcloak's first boss's frost bomb's (BNpcBase 3337) 3 s cast on everyone, if it's
-- still there. Not seen in the run (broken in 4 s); the cast's length is Boss Mod's.
-- From Bob's Chronofoil capture 44b21690 (2026-12-23, visit 0.4: Snowcloak, territory 1062, one run with Duty
-- Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 800

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

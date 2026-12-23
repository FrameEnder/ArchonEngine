-- Snowcloak's small sprites' (BNpcBase 3385) 3.7 s cast round themselves, which takes them with it; each died before
-- it was done in the run.
-- From Bob's Chronofoil capture 44b21690 (2026-12-21, visit 0.4: Snowcloak, territory 1062, one run with Duty
-- Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 250

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))
    effects:heard()

    return effects
end

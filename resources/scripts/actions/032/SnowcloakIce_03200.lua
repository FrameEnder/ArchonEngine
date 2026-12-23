-- The fallen ice of Snowcloak (BNpcBase 3397) bursting, 2.7 s, 2.0 s after 3160: 134 to the player.
-- From Bob's Chronofoil capture 44b21690 (2026-12-23, visit 0.4: Snowcloak, territory 1062, one run with Duty
-- Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 50

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_PIERCING, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

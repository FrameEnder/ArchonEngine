-- Mark XLI Quick-firing Cannon: Einhander's (BNpcBase 14631) 4.7 s line across his room: 728 to the Marauder.
-- Vulnerability Up (1789) for 60 s with it, one more each time (the server counts them.) (Duty Support's didn't get it:
-- effect 20.) From Bob's Chronofoil capture a65853e2 (2026-12-31, visit 0.2: the Keeper of the Lake, territory 1063,
-- one run with Duty Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_PIERCING, player.parameters:calc_physical_damage(POTENCY))
    effects:gain_effect(1789, 1, 60.0, 20)

    return effects
end

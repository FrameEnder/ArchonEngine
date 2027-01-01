-- Drill Cannons: BNpcBase 3689's 2.2 s line: 2156 to the Thaumaturge. From Bob's Chronofoil capture a65853e2
-- (2026-12-31, visit 0.2: the Keeper of the Lake, territory 1063, one run with Duty Support). Its area and cast are the
-- Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_PIERCING, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

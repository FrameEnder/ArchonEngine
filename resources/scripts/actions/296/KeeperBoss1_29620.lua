-- Heavy Swing: Einhander's (BNpcBase 14631) 4.7 s cast on his target: 1684 to the Marauder, 3235 to the second run's
-- tank (e5086d50), both blocked in part. From Bob's Chronofoil capture a65853e2 (2026-12-31, visit 0.2: the Keeper of
-- the Lake, territory 1063, one run with Duty Support). Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

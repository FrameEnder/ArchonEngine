-- Drench: BNpcBase 3685's cone, instant: 1579 to the player, 608 to 1521 to the others. From Bob's Chronofoil capture
-- a65853e2 (2026-12-31, visit 0.2: the Keeper of the Lake, territory 1063, one run with Duty Support). Its area and
-- cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

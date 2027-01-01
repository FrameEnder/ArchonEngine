-- BNpcBase 3682's 2.2 s circle at a spot, under its target: 541 to the player, a tank. From Bob's Chronofoil capture
-- e5086d50 (2026-12-31, visit 0.2: the Keeper of the Lake, territory 1063, a second run with Duty Support). Its area
-- and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

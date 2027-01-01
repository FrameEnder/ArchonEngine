-- Garlean Fire: the Magitek Gunship's helper's (BNpcBase 3707) circle, instant, under him as he flies over: 1247 to
-- 1352 to the player (four of sixteen.) From Bob's Chronofoil capture a65853e2 (2026-12-31, visit 0.2: the Keeper of
-- the Lake, territory 1063, one run with Duty Support). Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

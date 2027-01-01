-- Flame Thrower: the Magitek Gunship's helper's (BNpcBase 3707) cone, instant, five of them a second apart after his
-- 3389: 705 to 755 to the second run's tank (e5086d50.) From Bob's Chronofoil capture a65853e2 (2026-12-31, visit 0.2:
-- the Keeper of the Lake, territory 1063, one run with Duty Support). Its area and cast are the Action sheet's; the
-- timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

-- Mark XLIII Mini Cannon: Einhander's (BNpcBase 14631) 4.7 s circle on his room's middle, weaker further out: 3408 at
-- 7.2 yalms, 917 to 1941 at 14 to 15, 912 to a tank at 18.3 (e5086d50.) From Bob's Chronofoil capture a65853e2
-- (2026-12-31, visit 0.2: the Keeper of the Lake, territory 1063, one run with Duty Support). Its area and cast are the
-- Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

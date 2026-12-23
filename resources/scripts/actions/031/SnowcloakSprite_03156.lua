-- Snowcloak's small sprites' (BNpcBase 3385) 3.7 s cast round themselves, itself too (352 to 376 of its 3047); it falls
-- 2.05 s after (content/cfc_27.lua.) 820 to 868 to a Paladin, 113 to Duty Support's Marauder, 231 to 290 to the others.
-- From Bob's Chronofoil capture 44b21690 (2026-12-23, visit 0.4: Snowcloak, territory 1062, one run with Duty
-- Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 250

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))
    effects:heard()

    return effects
end

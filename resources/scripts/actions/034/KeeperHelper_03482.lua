-- Carpet Bomb: the helper's (BNpcBase 3707) of the gunship over the stern: 2.7 s circle under someone of the party: 485
-- to 1199 to the others of the party, and 1458 to 1600 to every enemy it came down on (18): it takes both sides, and
-- what stands for a barrier too. From Bob's Chronofoil capture a65853e2 (2026-12-31, visit 0.2: the Keeper of the Lake,
-- territory 1063, one run with Duty Support). Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:on_both_sides()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

-- Shatter: the slugs' (BNpcBase 3684) 2.2 s cast round themselves: 733 to 782 to the Marauder, 1633 to the Lancer. From
-- Bob's Chronofoil capture a65853e2 (2026-12-31, visit 0.2: the Keeper of the Lake, territory 1063, one run with Duty
-- Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

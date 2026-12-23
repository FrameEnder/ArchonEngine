-- Frozen Spike: Snowcloak's second boss's helper's (BNpcBase 9020) 4.7 s cast on one of the party (Lockon 67), round
-- them: 1802 to the player, 738 to the tank. From Bob's Chronofoil capture 44b21690 (2026-12-21, visit 0.4: Snowcloak,
-- territory 1062, one run with Duty Support). Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))

    return effects
end

-- Ecliptic Bite: Snowcloak's last boss's (BNpcBase 14713) 4.7 s cast on the tank (Lockon 218): 1991. From Bob's
-- Chronofoil capture 44b21690 (2026-12-23, visit 0.4: Snowcloak, territory 1062, one run with Duty Support). Its area
-- and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

-- Snowcloak's hrimthurs' (BNpcBase 3359) 2.2 s cast in front of them; 1126 to a Paladin, 1559 to the Lancer and 1854 to the Conjurer.
-- From Bob's Chronofoil capture 44b21690 (2026-12-23, visit 0.4: Snowcloak, territory 1062, one run with Duty
-- Support). Its area and cast are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 250

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

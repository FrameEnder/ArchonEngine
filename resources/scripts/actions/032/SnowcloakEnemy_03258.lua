-- Snowcloak's hrimthurs' (BNpcBase 3359) 2.2 s cast behind them (`action_areas.json`'s `behind`): once, on no one, in
-- Bob's Chronofoil capture 7cf9b2be (2026-12-23, visit 1.1: Snowcloak, territory 1062, with Duty Support). Its area and
-- cast are the Action sheet's; its damage is a guess, 3259's.

local POTENCY = 250

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

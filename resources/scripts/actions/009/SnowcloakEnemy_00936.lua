-- Snowcloak's alligator's (BNpcBase 3376) instant hit on its target: 389 to Duty Support's Marauder, once,
-- in Bob's Chronofoil capture 7cf9b2be (2026-12-23, visit 1.1: Snowcloak, territory 1062). Its timeline's
-- `recorded_amounts` scales it.

local POTENCY = 120

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

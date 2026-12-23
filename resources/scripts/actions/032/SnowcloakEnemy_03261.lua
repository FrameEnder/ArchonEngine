-- Snowcloak's cyclops' (BNpcBase 3356) 3.2 s cast: begun once and stunned away in Bob's Chronofoil capture ae9f13ce
-- (2026-12-23, visit 0.1: Snowcloak, territory 1062, with Duty Support). Its area and cast are the Action sheet's; its
-- damage is a guess, a third over 3260's.

local POTENCY = 330

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

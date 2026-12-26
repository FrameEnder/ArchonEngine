-- A boar's (BNpcBase 15) 2.2 s cast on itself, an area round it: A Porcine Plight's (quest 722) second one, once, 2.4 s
-- after its first attack (Bob's Chronofoil capture c55dbc93, 2026-12-26.) It hit nobody, so what it does is a guess:
-- as hard as its auto-attack. Its area and cast are the Action sheet's.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_PHYSICAL, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

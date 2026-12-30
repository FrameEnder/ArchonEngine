-- One of FATE 487's enemies' (BNpcBase 721) 2.2 s cast on its target: 371 to the FATE's guards. From Bob's Chronofoil
-- capture d38c4cc8 (2026-12-30). The timeline's `recorded_amounts` scale it.
local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

-- FATE 227's enemy's (BNpcBase 338) blow, no cast: 4 to the FATE's guards, 2 to players at level 2. From Bob's
-- Chronofoil capture e0ec7ded (2026-12-27) and four others of the FATE. The timeline's `recorded_amounts` scale it.
local POTENCY = 120

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

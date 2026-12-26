-- A djigga's (BNpcBase 2187) and a doe's (BNpcBase 3) instant hit on whom it fights (Bob's Chronofoil capture
-- 7f31fa4c, 2026-12-26): once each, 24 at level 23 and 38 at level 28, where the doe's auto-attacks took 30, so a
-- quarter more than those: the potency is a guess from that.
local POTENCY = 125

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_PHYSICAL, player.parameters:calc_physical_damage(POTENCY))

    return effects
end

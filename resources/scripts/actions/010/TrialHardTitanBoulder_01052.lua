-- A Bomb Boulder's Burst (the Navel (Hard), BNpcBase 1443): a 4.7 s cast, 5 yalms round it; it's gone after: 3149 to
-- 3335 to a Sage, 2187 and 2256 to a Paladin (Bob's Chronofoil capture 1fe61bf6 of 2026-12-30, 45 boulders.) The hit
-- is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

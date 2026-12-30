-- Titan's helpers' Weight of the Land (the Navel (Hard), BNpcBase 434): a 2.2 s cast, 6 yalms round a spot: 2134 to
-- 2342 to healers (Bob's Chronofoil capture 4e6e5a6c of 2026-12-30, 24 uses.) The hit is scaled to the timeline's
-- recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

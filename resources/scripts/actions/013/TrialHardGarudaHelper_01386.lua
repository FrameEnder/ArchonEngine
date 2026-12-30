-- Great Whirlwind (the Howling Eye (Hard), Garuda's unseen helpers, BNpcBase 1571): a 2.7 s cast, 8 yalms round a
-- spot: 2111 to 2393, and the Knockback sheet's row 40, 15 yalms, after it (Bob's Chronofoil captures f7428381,
-- c7913fc7 and 1fe61bf6 of 2026-12-30.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100
local KNOCKBACK = 40

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:knockback(KNOCKBACK)

    return effects
end

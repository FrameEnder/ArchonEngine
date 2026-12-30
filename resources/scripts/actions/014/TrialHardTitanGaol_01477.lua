-- A Granite Gaol's Granite Sepulchre (the Navel (Hard), BNpcBase 1505): a 14.7 s cast, once nobody's left outside a
-- gaol, on whoever it holds: 12536 to 13772 (Bob's Chronofoil capture 1fe61bf6 of 2026-12-30, three.) The hit is
-- scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

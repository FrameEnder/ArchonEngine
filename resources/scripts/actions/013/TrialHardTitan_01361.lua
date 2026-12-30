-- Titan's Tumult (the Navel (Hard), BNpcBase 247): instant, on everyone, once each time he stamps: 649 to 756 (Bob's
-- Chronofoil capture 4e6e5a6c of 2026-12-30, 11 uses.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

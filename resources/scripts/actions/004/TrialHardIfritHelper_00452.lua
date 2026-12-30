-- Sear (the Bowl of Embers (Hard), Ifrit's unseen helper, BNpcBase 434): instant, 8 yalms round him: 226 to 240 on
-- those who weren't tanks, 112 to 137 on his tank (Bob's Chronofoil capture f7428381 of 2026-12-30, 20 uses.) The
-- hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

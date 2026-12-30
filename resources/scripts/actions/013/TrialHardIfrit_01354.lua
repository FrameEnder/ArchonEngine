-- Ifrit's Vulcan Burst (the Bowl of Embers (Hard), BNpcBase 209): instant, 16 yalms round him: 611 to 703, and the
-- Knockback sheet's row 1 after the damage, on all but his tank, who was guarding (Bob's Chronofoil capture f7428381
-- of 2026-12-30, 5 uses.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100
local KNOCKBACK = 1

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:knockback(KNOCKBACK)

    return effects
end

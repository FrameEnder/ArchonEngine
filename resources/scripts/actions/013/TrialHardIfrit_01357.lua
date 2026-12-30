-- Ifrit's Hellfire (the Bowl of Embers (Hard), BNpcBase 209): a 1.7 s cast from the arena's middle, on everyone: 901
-- and 908 to a Black Mage and a White Mage with all four nails down (Bob's Chronofoil capture f7428381 of
-- 2026-12-30), 11036 to a Sage with three standing (1fe61bf6: the director's, `scale_action`.) The hit is scaled to
-- the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

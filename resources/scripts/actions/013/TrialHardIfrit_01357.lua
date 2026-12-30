-- Ifrit's Hellfire (the Bowl of Embers (Hard), BNpcBase 209): a 1.7 s cast from the arena's middle, on everyone:
-- 1897 to 2125 to six who aren't tanks with all four nails down (Bob's Chronofoil capture c7913fc7 of 2026-12-30),
-- 10191 to a Paladin through his block with three standing (1fe61bf6: the director's, `scale_action`.) The hit is
-- scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

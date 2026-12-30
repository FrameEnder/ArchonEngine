-- Titan's Earthen Fury (the Navel (Hard), BNpcBase 247): instant, from the arena's middle on everyone: 2476 to 2654
-- (Bob's Chronofoil capture 4e6e5a6c of 2026-12-30, once, his Heart broken.) With the Heart standing the director
-- makes it the end. The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

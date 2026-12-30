-- Titan's Geocrush (the Navel (Hard), BNpcBase 247): a 2.7 s cast from the arena's middle on everyone, weaker
-- further out: 2721 at 9.5 yalms, 1241 at 21.7 (Bob's Chronofoil capture 4e6e5a6c of 2026-12-30, 3 uses;
-- `by_distance`.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- Aerial Blast (the Howling Eye (Hard), Garuda, BNpcBase 242): a 3.7 s cast from the middle on everyone: 1700 to
-- 1741 with all four monoliths standing (Bob's Chronofoil capture f7428381 of 2026-12-30, once); harder without (the
-- director's.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): a helper's 29619, a 5.0 s cast from the middle, the
-- ring from 20 to 30 yalms (the sheet's CastType 10 and its omen's hole; the arena is 21 across the middle to its
-- wall): the third of 14622's three. Never seen in Bob's Chronofoil capture a6893e03 or Connor's af05916c (the king
-- fell before it both times): what it is, its cast and its area are Boss Mod's module's (T14ThornmarchH) and the
-- Action sheet's, when it comes The Scrub's guide's (youtube.com/watch?v=3GX13CrTEHg) at guessed times
-- (content/cfc_66.lua), and its amount a guess (29207's: `Helper_9020.json`'s `recorded_amounts`).

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

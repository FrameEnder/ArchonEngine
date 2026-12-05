-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): a helper's 29199, a 3.0 s cast where one of the party
-- stood as it began, 6 yalms round it (the sheet's CastType 2), three times after the king's 29198. Never seen in
-- Bob's Chronofoil capture a6893e03 or Connor's af05916c (the king fell before it both times): what it is, its cast
-- and its area are Boss Mod's module's (T14ThornmarchH) and the Action sheet's, when it comes The Scrub's guide's
-- (youtube.com/watch?v=3GX13CrTEHg) at guessed times (content/cfc_66.lua), and its amount a guess (the spread's,
-- 29192: `Helper_9020.json`'s `recorded_amounts`).

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

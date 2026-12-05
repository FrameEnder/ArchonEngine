-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): the king's 29209 (BNpcBase 14627), a 5.0 s cast on
-- his target (the sheet's range 5, AttackType 3: blunt). Never seen in Bob's Chronofoil capture a6893e03 or Connor's
-- af05916c (the king fell before it both times): what it is, its cast and its area are Boss Mod's module's
-- (T14ThornmarchH) and the Action sheet's, when it comes The Scrub's guide's (youtube.com/watch?v=3GX13CrTEHg) at
-- guessed times (content/cfc_66.lua), and its amount a guess (29214's, the one such hit that was seen: the timeline's
-- `recorded_amounts`).

local POTENCY = 600

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, magicalDamage(player, POTENCY))

    return effects
end

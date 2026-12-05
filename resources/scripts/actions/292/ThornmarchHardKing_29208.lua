-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): the king's 29208 (BNpcBase 14627), a 3.0 s cast at
-- one of the party, 50 yalms long and 10 wide before him (the sheet's CastType 12). Never seen in Bob's Chronofoil
-- capture a6893e03 or Connor's af05916c (the king fell before it both times): what it is, its cast and its area are
-- Boss Mod's module's (T14ThornmarchH) and the Action sheet's, when it comes The Scrub's guide's
-- (youtube.com/watch?v=3GX13CrTEHg) at guessed times (content/cfc_66.lua), and its amount a guess (29215's, the
-- timeline's `recorded_amounts`).

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): a helper's 29206, a 4.7 s cast on the second the
-- king hates (the other tank in both runs, not the one he was hitting) with Lockon 259 over them, begun with the
-- king's 29205: 6 yalms round them as it lands (the Action sheet's area), 2673 and 2021 to the two tanks standing
-- there in Bob's run, 1984 to a tank and 4104 to a Viper in Connor's: 4100 to one who isn't a tank. From Bob's
-- Chronofoil capture a6893e03 (visit 0.15) and Connor's af05916c (visit 0.46): two runs of eight players at level
-- 50. `Helper_9020.json`'s `recorded_amounts` scale it.
local POTENCY = 600

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

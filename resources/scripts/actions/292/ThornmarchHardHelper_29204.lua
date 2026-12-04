-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): a helper's 29204, a 5.7 s cast on one of the party
-- (a healer, the once) with Lockon 93 over them, 1.17 s after the king's 29203: 6 yalms round them as it lands (the
-- Action sheet's area), 2055 to 2139 to five of the seven it caught and 1295, 1351 to the two tanks. Shared among
-- those in it (`shared_by` 7): Connor's eight took 1437 to 1708, 0.72 of Bob's seven's where the spread before it
-- was 0.83 of Bob's, the rest of the difference eight for seven. From Bob's Chronofoil capture a6893e03 (visit 0.15)
-- and Connor's af05916c (visit 0.46): two runs of eight players at level 50. `Helper_9020.json`'s
-- `recorded_amounts` scale it.
local POTENCY = 500

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

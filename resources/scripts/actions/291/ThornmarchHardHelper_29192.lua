-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): the helpers' 29192, a 5.7 s cast on each of the
-- party with Lockon 311 over them, 1.07 s after base 14623's 29191 lands: 6 yalms round each as it lands (the Action
-- sheet's area), 1231 to 1331 to the casters and healers and 672 to 718 to the tanks in Bob's Chronofoil capture
-- a6893e03 (visit 0.15; each of the sixteen on its own one alone), 1021 to 1180 and 476 to 645 in Connor's af05916c
-- (visit 0.46, where two circles caught a second player): 1180 here, between the two runs.
-- `Helper_9020.json`'s `recorded_amounts` scale it.

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    -- (Piercing: its effects' type byte in both runs.)
    effects:damage(DAMAGE_TYPE_PIERCING, magicalDamage(player, POTENCY))

    return effects
end

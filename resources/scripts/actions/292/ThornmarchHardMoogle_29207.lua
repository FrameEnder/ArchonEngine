-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): base 14626's 29207 with its king, a 4.7 s cast from
-- the middle, 8 yalms round it (the one it caught stood 7.3 yalms away, the others 8.7 and more): 1141 and
-- Vulnerability Up for 60 s; Connor's caught no one. 0.8 s after it lands event object 2002791 is there for 18.1 s
-- (the director's): a player 4.0 yalms from its middle for 2 s in Bob's run and one 4.2 for 1 s in Connor's got
-- nothing from it. From Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run, eight players at
-- level 50). The timeline's `recorded_amounts` scale it.

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    -- Vulnerability Up (1789) for 60 s on whoever it catches, one more each time (the server counts them:
    -- `modifiers::VULNERABILITY_UP`); retail's effect had 20 for its first byte.
    effects:gain_effect(1789, 1, 60.0, 20)

    return effects
end

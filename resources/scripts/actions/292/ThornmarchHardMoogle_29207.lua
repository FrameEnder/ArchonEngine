-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): base 14626's 29207 with its king, a 4.7 s cast from
-- the middle, 8 yalms round it (the one it caught stood 7.3 yalms away, the others 8.7 and more): 1141 and status
-- 1789 for 60 s. 0.8 s after it lands event object 2002791 is there for 18.1 s (the director's); what standing in
-- that does wasn't seen. From Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run, eight players at
-- level 50). The timeline's `recorded_amounts` scale it.

local POTENCY = 300

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    -- Status 1789 for 60 s on whoever it catches (count 1), every time.
    effects:gain_effect(1789, 1, 60.0)

    return effects
end

-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): base 14624's 29193, a 2.7 s cast on itself; 1.1 s
-- after it lands the four towers come (map effects 8 to 11), and 8.05 s after that a helper's 29194 on whoever
-- stands in each. From Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run, eight players at level
-- 50). It does nothing itself: the director's (content/cfc_66.lua).

function doAction(player, in_combo)
    return EffectsBuilder()
end

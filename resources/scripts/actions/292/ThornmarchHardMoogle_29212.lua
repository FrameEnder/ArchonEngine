-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): base 14622's 29212, a 2.7 s cast with its line 13786
-- on one of its wave under a fifth of its health, which gives them 3369 back (effect 4 on the target): itself in
-- Connor's Chronofoil capture af05916c (visit 0.46: once; Bob's a6893e03 had none, its moogle falling from 20.05 % in
-- 2.4 s), 14625 in the run Boss Mod's module was made from. The director has it cast (content/cfc_66.lua).

local HEAL = 3369

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heal(HEAL)

    return effects
end

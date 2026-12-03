-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): base 14622's 29212, a 2.7 s cast on itself with its
-- line 13786, which gave it 3369 back (effect 4) when its health had fallen under a fifth. From Connor's Chronofoil
-- capture af05916c (visit 0.46: once; Bob's a6893e03 had none, its moogle falling from 20.05 % in 2.4 s.) The
-- director has it cast (content/cfc_66.lua).

local HEAL = 3369

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:heal_self(HEAL)

    return effects
end

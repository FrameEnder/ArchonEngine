-- Cordials (ItemAction 1055): Data[0] is the GP they give back, DataHQ[0] a high-quality one's (300 and 350 for the
-- Cordial.) `arg` is that. Retail's ActionEffect for a high-quality Cordial had kind 13 with 350 in it, and an
-- EffectResult 0.62 s after with the GP it left, 413 (Bob's Chronofoil capture 63fcdf06.)
function doAction(player, arg)
    local effects = EffectsBuilder()
    effects:restore_gp(arg)
    return effects
end

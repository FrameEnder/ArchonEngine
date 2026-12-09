-- The Gyre Spume's draw on the elemental converter (BNpcBase 2948), every 6 s: 7 off its power (the director's,
-- DirectorVars 0). Retail's effect on the converter: kind 61 with nothing. Bob's Chronofoil captures 1890bb0c, 2f153964
-- and a992d4c2 of 2026-12-09 (three runs of The Whorleater (Hard)).
function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:item_work()

    return effects
end

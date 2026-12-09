-- The Gift of Eternity's sahagin (BNpcBase 2894): a 1.2 s cast on itself, giving status 209 for 30 s and doing no
-- damage (Bob's Chronofoil capture b38956c9 of 2026-12-09: four uses, `questkit chronofoil --statuses --npcs`.)
STATUS = 209
DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, 0, DURATION)

    return effects
end

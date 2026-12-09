-- A Performance for the Ages' enemy (BNpcBase 2448): a 1.2 s cast on itself, giving status 206 for 30 s and doing no
-- damage (Bob's Chronofoil capture b38956c9 of 2026-12-09: one use, `questkit chronofoil --statuses --npcs`.)
STATUS = 206
DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, 0, DURATION)

    return effects
end

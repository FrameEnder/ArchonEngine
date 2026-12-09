-- Quest battle 6's enemies (Violators Will Be Shot; BNpcBases 1426 and 1427): a 2.2 s cast on one of their own kind,
-- giving status 8 for 30 s and doing no damage (Bob's Chronofoil capture 18cc0a29 of 2026-12-09; five uses in his
-- captures, each 30 s: the facts table of statuses.)
STATUS = 8
DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:gain_effect(STATUS, 0, DURATION)

    return effects
end

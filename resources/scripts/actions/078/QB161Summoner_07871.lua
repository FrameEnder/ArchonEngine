-- Void Call, the summoner's in The Crimson Duelist (quest battle 161, BNpcBase 6782): a 14.7 s cast on himself, kind
-- 61 with nothing (retail's `3D 00 ...`), and he dies of it (his timeline's `ends_with`; Bob's Chronofoil capture
-- 5f05f877 of 2026-12-27.)

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:item_work()

    return effects
end

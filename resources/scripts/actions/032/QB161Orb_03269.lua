-- What the last of the aether does by the summoner in The Crimson Duelist (quest battle 161, BNpcBase 6783), just
-- before the hound comes: on itself, kind 61 with nothing (retail's `3D 00 ...`; Bob's Chronofoil capture 5f05f877
-- of 2026-12-27.)

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:item_work()

    return effects
end

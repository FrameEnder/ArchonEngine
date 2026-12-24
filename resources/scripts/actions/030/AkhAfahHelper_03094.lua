-- The Akh Afah Amphitheatre (Hard): a helper's (BNpcBase 3106), 8.7 s with her 2466 from the same spot: effect 61 on
-- everyone, which only shows. From Bob's Chronofoil capture d47efb6a (2026-12-24, one pull, a clear). Its area and
-- cast are the Action sheet's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:item_work()

    return effects
end

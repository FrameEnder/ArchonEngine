-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): with her staff, a 2.7 s cast on herself, nothing of its
-- own; the harm is her helpers' 2456. From Bob's Chronofoil captures d47efb6a, 0053823a and 6064cd09 (2026-12-24, one
-- pull each, all clears). Its area and cast are the Action sheet's.

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:item_work()

    return effects
end

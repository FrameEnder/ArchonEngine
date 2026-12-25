-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): her staff melts (no cast). Status 527 goes 1.02 s after
-- (the director's, content/cfc_79.lua.) From Bob's Chronofoil captures d47efb6a, 0053823a and 6064cd09 (2026-12-24,
-- one pull each, all clears). Its area and cast are the Action sheet's.

local MODEL_STATE = 87

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:item_work()
    effects:model_state(MODEL_STATE)

    return effects
end

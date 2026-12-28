-- Phoenix Down (ItemAction 43336): offers someone fallen a revive, as Raise does. Retail's use wasn't recorded: that
-- it's Raise's own status and share of HP is a guess.
function doAction(player, arg)
    local effects = EffectsBuilder()
    effects:offer_revive()

    return effects
end

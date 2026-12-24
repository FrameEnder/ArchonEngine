-- The Akh Afah Amphitheatre (Hard)'s Shiva (BNpcBase 3100): 60 yalms round her, the end of a party that leaves one of
-- her soldiers standing. Not in a capture: The Scrub's guide of the trial has her "enrage" and wipe the party; that
-- it's this action (the one of hers on everyone that nothing else explains), and 9999999, are guesses. Its area and
-- cast are the Action sheet's.

local DAMAGE = 9999999

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, DAMAGE)

    return effects
end

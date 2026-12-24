-- The Akh Afah Amphitheatre (Hard): a helper's (BNpcBase 3105), 4.7 s, 10 yalms round it: 1893 to 2168 to the damage
-- dealers and healers, 1152 to a tank, and status 202 for 60 s, a fifth more damage taken for each (its first byte;
-- `modifiers::COUNTED`). From Bob's Chronofoil capture d47efb6a (2026-12-24, one pull, a clear). Its area and cast
-- are the Action sheet's; the timeline's `recorded_amounts` scale it.

local POTENCY = 250
local STATUS = 202
local STATUS_PERCENT = 20
local SECONDS = 60.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:gain_effect(STATUS, 1, SECONDS, STATUS_PERCENT)

    return effects
end

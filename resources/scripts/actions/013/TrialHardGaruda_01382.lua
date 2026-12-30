-- Slipstream (the Howling Eye (Hard), Garuda and her sisters): a 2.2 s cast, a cone of 10 yalms before her, 90
-- degrees, with no marker, and a Stun of 3 s: 3370 and 3348 with her Damage Up's third of it, her sisters' 1967 and
-- 1989 (Bob's Chronofoil captures c7913fc7 and 1fe61bf6 of 2026-12-30.) The hit is scaled to the timeline's recorded
-- amount.
local POTENCY = 100
local STATUS = 2
local PARAM = 0
local DURATION = 3.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:gain_effect(STATUS, PARAM, DURATION)

    return effects
end

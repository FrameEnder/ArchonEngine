-- Antipathy: Midgardsormr's helper's (BNpcBase 9020) 3.7 s ring round the first, the second of three: 1307 to the
-- second run's tank (e5086d50), blocked, with two Vulnerability Ups. Vulnerability Up (1789) for 60 s with it, one more
-- each time (the server counts them.) From Bob's Chronofoil capture a65853e2 (2026-12-31, visit 0.2: the Keeper of the
-- Lake, territory 1063, one run with Duty Support). Its area and cast are the Action sheet's; the timeline's
-- `recorded_amounts` scale it.

local POTENCY = 400

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, player.parameters:calc_magical_damage(POTENCY))
    effects:gain_effect(1789, 1, 60.0, 20)

    return effects
end

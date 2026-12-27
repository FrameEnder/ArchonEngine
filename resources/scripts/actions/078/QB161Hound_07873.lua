-- Slabber, the hound's in The Crimson Duelist (quest battle 161, BNpcBase 6778): a 2.7 s cast where the player stood
-- as it began (the sheet's 8 yalms round it), magic, 1241 to the player and 1517 and 1626 to X'rhun, with Heavy (14,
-- its parameter 50, 30 s; on X'rhun retail's effect 55, that it did nothing; its timeline's `recorded_amounts` scale
-- it; Bob's Chronofoil capture 5f05f877 of 2026-12-27.) What it leaves there is the director's.
local POTENCY = 100
local STATUS = 14
local PARAM = 50
local DURATION = 30.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:gain_effect(STATUS, PARAM, DURATION)

    return effects
end

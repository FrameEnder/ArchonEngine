-- Hex Eye, the ahrimans' in The Crimson Duelist (quest battle 161, BNpcBase 6779): a 2.2 s cast round itself (the
-- sheet's 3 yalms and its own size), magic, 237 to the player and 348, a critical one, with Paralysis (17, 30 s,
-- retail's `0E 32 ...`: its first byte 50) the first time and nothing more the second, the first's still on (its
-- timeline's `recorded_amounts` scale it; Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
local POTENCY = 100
local STATUS = 17
local DURATION = 30.0
local CHANCE = 50

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:gain_effect(STATUS, 0, DURATION, CHANCE)

    return effects
end

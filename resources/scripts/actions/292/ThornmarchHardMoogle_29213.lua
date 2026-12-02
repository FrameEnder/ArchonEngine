-- Thornmarch (Hard) (ContentFinderCondition 66, territory 1067): base 14625's 29213, a 4.7 s cast, a third of a
-- circle 30 yalms long before it (Boss Mod's angle, `public_action_areas.json`): no damage, status 3080 for 12 s
-- (its parameter 4297), which took 415 to 441 from a level 50 Summoner every 3 s (ActorControl 1541.) Three casts,
-- two of them catching one player. From Bob's Chronofoil capture a6893e03 (2026-12-02, visit 0.15: one run, eight
-- players at level 50).

local STATUS = 3080
local DURATION = 12.0
-- What each of its ticks took on retail (415, 430, 431, 441.)
local TICK = 428

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage_over_time(STATUS, DURATION, TICK)

    return effects
end

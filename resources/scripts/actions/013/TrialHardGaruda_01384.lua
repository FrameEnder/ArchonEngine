-- Mistral Shriek (the Howling Eye (Hard), Garuda, and her sisters if they aren't beaten in time): a 2.7 s cast, 23
-- yalms round her but behind the monoliths, monoliths too (2360): Garuda's 3419 to a Sage and 2165 to a Paladin, her
-- sisters' 2585 and 2760 to the first (Bob's Chronofoil capture 1fe61bf6 of 2026-12-30.) The hit is scaled to the
-- timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

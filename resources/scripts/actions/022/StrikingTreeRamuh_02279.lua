-- Ramuh's judgment on everyone (the Action sheet's circle of 50 yalms round him), a 3.0 s cast (2.7 shown) once his
-- arbiters have fallen: 1518 to 1719 to the damage dealers and healers and 976 and 1043 to the two tanks in the pull
-- whose arbiters fell before he was at half his health; 31449 to 33573 and 17385 and 21046 in the pull where he had
-- reached it first and stood invulnerable (status 775) till they fell: the director's `scale_action`
-- (content/cfc_77.lua). Bob's Chronofoil capture a36714ff of 2026-12-15 (The Striking Tree (Hard), two pulls); its
-- timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

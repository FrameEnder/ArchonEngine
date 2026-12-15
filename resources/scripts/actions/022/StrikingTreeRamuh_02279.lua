-- Ramuh's judgment on everyone (the Action sheet's circle of 50 yalms round him), a 3.0 s cast (2.7 shown) once his
-- arbiters have fallen. To the damage dealers and healers and to the two tanks, by how many times his helper's 2614
-- had come (with the ninth 2283 landed on him and the thirteenth): none, 926 to 1054 and 509 to 602 (two pulls); one,
-- 1518 to 1719 and 976 and 1043; two, 31449 to 33573 and 17385 and 21046: the director's `scale_action`
-- (content/cfc_77.lua, `judgmentScale`). Bob's Chronofoil captures a36714ff, 13db7328 and c121cda7 of 2026-12-15 (The
-- Striking Tree (Hard), four pulls); its timeline's `recorded_amounts` scale it (997, with none).
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- Ramuh's helper's circle on one of the party (5 yalms round them, the Action sheet's), a 4.0 s cast (3.7 shown) with
-- Lockon 21 over them from its start: 978 to a damage dealer or healer, 595 to a tank, to everyone within it (76 hits
-- in 57 uses). Bob's Chronofoil capture a36714ff of 2026-12-15 (The Striking Tree (Hard), two pulls; 13db7328's and
-- c121cda7's one each agree); its timeline's `recorded_amounts` scale it. Landing on someone with Terror (66) it ends
-- it (the director, content/cfc_77.lua.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

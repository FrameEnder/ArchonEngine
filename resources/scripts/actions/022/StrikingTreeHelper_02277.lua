-- Ramuh's helper's circle on the ground (5 yalms, the Action sheet's; omen 50), a 4.0 s cast (3.7 shown) from where
-- the helper stands, placed at one of the arena's spots: 975 to whoever stood in it (seven hits in 37 uses, 460
-- blocked by a tank). An orb is left where it landed (the director, content/cfc_77.lua). Bob's Chronofoil capture
-- a36714ff of 2026-12-15 (The Striking Tree (Hard), two pulls; 13db7328's and c121cda7's one each agree); its
-- timeline's `recorded_amounts` scale it. Landing on someone with Terror (66) it ends it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

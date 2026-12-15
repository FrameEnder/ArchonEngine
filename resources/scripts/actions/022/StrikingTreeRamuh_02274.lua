-- Ramuh's hit on his target and whoever stands within 5 yalms of them, no cast (the Action sheet's circle): 2148 to
-- the tanks (1683 blocked), 3650 to others in it, one to four at once (34 hits in 24 uses). Bob's Chronofoil capture
-- a36714ff of 2026-12-15 (The Striking Tree (Hard), two pulls; 13db7328's and c121cda7's one each agree); its
-- timeline's `recorded_amounts` scale it. Landing on someone with Terror (66) it ends it (the director,
-- content/cfc_77.lua.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

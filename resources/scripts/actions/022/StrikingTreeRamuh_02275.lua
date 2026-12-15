-- Ramuh's hit on whoever stands within 3 yalms of him (the Action sheet's circle round the caster), a 3.0 s cast (2.7
-- shown): 2059 to a damage dealer or healer, 1338 to a tank; on no one in six of ten uses. Bob's Chronofoil capture
-- a36714ff of 2026-12-15 (The Striking Tree (Hard), two pulls; 13db7328's and c121cda7's one each agree); its
-- timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

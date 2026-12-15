-- The Grey Arbiter's line the way it faces (48 yalms by 4, the Action sheet's; omen 55), a 3.0 s cast (2.7 shown):
-- 741 to a damage dealer or healer, 444 to a tank, to up to four at once (52 hits in 29 uses). Bob's Chronofoil
-- capture a36714ff of 2026-12-15 (The Striking Tree (Hard), two pulls; 13db7328's and c121cda7's one each agree); its
-- timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

-- Ramuh's auto-attack: his target and whoever stands within 5 yalms of them (the Action sheet's circle): 961 to the
-- tanks (773 blocked), 1599 to others in it (120 hits in 102 swings). Bob's Chronofoil capture a36714ff of 2026-12-15
-- (The Striking Tree (Hard), two pulls; 13db7328's and c121cda7's one each agree); its timeline's `recorded_amounts`
-- scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

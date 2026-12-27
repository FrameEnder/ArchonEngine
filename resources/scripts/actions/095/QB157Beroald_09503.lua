-- Fast Blade, Beroald's in Master Musosai's quest battle (157, BNpcBase 7852): a 2.7 s cast down a line (the sheet's
-- 40 yalms by 6), blunt by the sheet. It missed all four times, so what it does is a guess (its timeline's
-- `recorded_amounts` scale it; Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, POTENCY))

    return effects
end

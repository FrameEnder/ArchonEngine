-- Sanguine Blade, Beroald's in Master Musosai's quest battle (157, BNpcBase 7852): a 6.7 s cast over half the arena
-- (the sheet's half-circle, 40 yalms, before him), slashing: 2332 to the player, parried, and their end; the other
-- run's missed (its timeline's `recorded_amounts` scale it; Bob's Chronofoil capture 5f05f877 of 2026-12-27.)
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, POTENCY))

    return effects
end

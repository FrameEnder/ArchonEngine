-- Shield Bash, Beroald's in Master Musosai's quest battle (157, BNpcBase 7852): no cast, blunt, 146 to 158, and the
-- Knockback sheet's row 3 (20 yalms: retail's `1F 00 00 00 00 00 03 00`), which held one whose Arm's Length had it
-- do nothing else (four hits; its timeline's `recorded_amounts` scale it; Bob's Chronofoil capture 5f05f877 of
-- 2026-12-27.)
local POTENCY = 100
local KNOCKBACK = 3

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, physicalDamage(player, POTENCY))
    effects:knockback(KNOCKBACK)

    return effects
end

-- Rebuke, Musosai's at the end of Master Musosai's quest battle (157, BNpcBase 8002): round himself, 3145 to
-- Beroald, his end, and the Knockback sheet's row 1 (10 yalms: retail's `1F 00 00 00 00 00 01 00`; Bob's Chronofoil
-- capture 5f05f877 of 2026-12-27.) Retail's hit named no kind of damage (its third byte 0.)
local POTENCY = 100
local KNOCKBACK = 1

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_UNIQUE, physicalDamage(player, POTENCY))
    effects:knockback(KNOCKBACK)

    return effects
end

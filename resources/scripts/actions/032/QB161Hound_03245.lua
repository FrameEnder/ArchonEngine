-- Predator Claws (not on the player, 53 to 61 degrees off: 90 wide, as any cone with no omen), the hound's in The
-- Crimson Duelist (quest battle 161, BNpcBase 6778): no cast, before it (the sheet's cone, 9 yalms), slashing, 366 to
-- 375 to X'rhun with nothing on him, and one more Slashing Resistance Down (572, 7.2 s, `modifiers::COUNTED`:
-- retail's `0E F4 00 01 ...`, 12 % each; its timeline's `recorded_amounts` scale it; Bob's Chronofoil capture
-- 5f05f877 of 2026-12-27, ten of ten.)
local POTENCY = 100
local STATUS = 572
local DURATION = 7.2
local PERCENT = 244

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, POTENCY))
    effects:gain_effect(STATUS, 1, DURATION, PERCENT)

    return effects
end

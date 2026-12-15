-- 1098, a paladin NPC's short line before him (the Action sheet's CastType 4, 3 yalms by 3; a 2.2 s cast): damage to
-- whoever is in it, and status 158 on himself for 20 s when it lands on someone (the ActionEffect's entry for its
-- user beside the damage, and his EffectResult.) Quest battle 89's first (BNpcBase 3101): 217 and 218 on a Paladin,
-- 340 and 359 on a White Mage at 1.9 and 3.0 yalms, no one twice with the player 4.7 yalms off or out of it (Bob's
-- Chronofoil captures 440a1109, 7e2f73f6 and 77411363 of 2026-12-15; his timeline's `recorded_amounts` scale it.)
-- Parley in the Sagolii's boss (quest battle 68, BNpcBase 1663) cast it once on no one (da424662, 2026-11-12: a 2.7 s
-- cast.) What status 158 does isn't known.
local POTENCY = 100
local STATUS = 158
local DURATION = 20.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, POTENCY))
    effects:gain_effect_self(STATUS, 0, DURATION)

    return effects
end

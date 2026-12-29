-- Trick Attack (Lv. 18): the target takes 10% more damage from you for 15 s. Needs Hidden, which it uses up.
-- 100 more from the target's rear.
-- Potencies: 7.x tooltip (max level); check the in-game tooltip at your level.
local POTENCY = 300
local EFFECT_TRICK_ATTACK = 3254
local DURATION = 15.0

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    local potency, bonus = sidedPotency(player, POTENCY, POTENCY, "rear", 100)
    effects:damage(DAMAGE_TYPE_SLASHING, physicalDamage(player, potency), bonus)
    effects:gain_effect(EFFECT_TRICK_ATTACK, 0, DURATION)
    ninLeaveHiding(effects, player)

    return effects
end

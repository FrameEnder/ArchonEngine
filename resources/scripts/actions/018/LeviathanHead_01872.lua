-- Tidal Wave: on all eight as he comes up from his dive. 10320 to the damage dealers and healers without the
-- converter's barrier (it fells them); under it, 425 to 1632 (the director's `scale_action`, content/cfc_72.lua). Bob's
-- Chronofoil captures 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The Whorleater (Hard)); its
-- timeline's `recorded_amounts` scale it.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

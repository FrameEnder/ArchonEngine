-- A helper's hit along Leviathan's dive across the barge (the sheet's line, 46 yalms by 16, from where base 2695 came
-- up), 0.76 s after that one's 1869: blunt, 1669 and 877, and the Knockback sheet's row 58 (10 yalms straight away:
-- retail's `1F 3A ...` on both), once in the three runs (pull 2.1c; content/cfc_72.lua). Bob's Chronofoil captures
-- 1890bb0c, 2f153964 and a992d4c2 of 2026-12-09 (three runs of The Whorleater (Hard)); its timeline's
-- `recorded_amounts` scale it.
local POTENCY = 100
local KNOCKBACK = 58

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_BLUNT, player.parameters:calc_physical_damage(POTENCY))
    effects:knockback(KNOCKBACK)

    return effects
end

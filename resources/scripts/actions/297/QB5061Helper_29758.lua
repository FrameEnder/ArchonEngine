-- The Ultimate Weapon's last battle's helper's 29758: a 4.7 s cast from the boss's spot with his 29757: 192 to 248 to
-- the player (Connor's Chronofoil capture af05916c of 2026-11-09 and Bob's 9ba7d981 of 2026-11-17, two runs.) Its
-- area is the Action sheet's; the timeline's `recorded_amounts` scale it.
local POTENCY = 100
local KNOCKBACK = 106

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    -- Retail's second effect on the player, both times in each run: `1F 00 00 00 00 00 6A 00`, the Knockback sheet's
    -- row 106 (Bob's Chronofoil captures 9ba7d981, 6320ae56 and 50e72631.) Kawari's left them where they stood (his
    -- mark of 2026-11-29: "Check if lababrea's attacks have all the expected effects or if any might be missing".)
    effects:knockback(KNOCKBACK)

    return effects
end

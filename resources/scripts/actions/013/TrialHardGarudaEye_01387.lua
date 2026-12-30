-- Eye of the Storm (the Howling Eye (Hard), Garuda's unseen helper in the middle, BNpcBase 1572): a 2.7 s cast, a
-- ring of 12 to 25 yalms (`action_areas.json`): 2282 and 2327 to a Sage, and the Attract sheet's row 33 after it:
-- whoever it hits is drawn in (Bob's Chronofoil capture 1fe61bf6 of 2026-12-30, 14 uses.) The hit is scaled to the
-- timeline's recorded amount.
local POTENCY = 100
local ATTRACT = 33

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))
    effects:attract(ATTRACT)

    return effects
end

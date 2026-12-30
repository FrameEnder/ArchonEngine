-- Mistral Song (the Howling Eye (Hard), Garuda, BNpcBase 242): a 2.7 s cast from the north on everyone but those
-- behind a monolith (`action_areas.json`'s `sheltered_by`), monoliths too (2360): 3235 to 3347 to a healer and two
-- more, 2045 to a tank (Bob's Chronofoil captures c7913fc7 and 1fe61bf6 of 2026-12-30; f7428381's 2302 to 2332 were
-- through barriers.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end

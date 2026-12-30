-- Mistral Song (the Howling Eye (Hard), Garuda, BNpcBase 242): a 2.7 s cast from the north on everyone but those behind
-- a monolith (`action_areas.json`'s `sheltered_by`), monoliths too (2360): 2330 to a White Mage and 1340 to a tank
-- (Bob's Chronofoil capture f7428381 of 2026-12-30, once.) The hit is scaled to the timeline's recorded amount.
local POTENCY = 100

function doAction(player, in_combo)
    local effects = EffectsBuilder()
    effects:damage(DAMAGE_TYPE_MAGIC, magicalDamage(player, POTENCY))

    return effects
end
